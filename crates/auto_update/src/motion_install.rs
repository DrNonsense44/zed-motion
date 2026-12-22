use std::{
    env, fs, io,
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

pub fn root() -> io::Result<PathBuf> {
    let exe = env::current_exe()?;
    let dir = exe
        .parent()
        .ok_or_else(|| io::Error::other("Missing editor directory"))?;
    if dir.parent().and_then(Path::file_name) == Some("versions".as_ref())
        && dir
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.parse::<u64>().is_ok())
        && let Some(base) = dir.parent().and_then(Path::parent)
        && base.join("version.txt").is_file()
    {
        return Ok(base.to_owned());
    }
    Ok(dir.to_owned())
}

fn number(path: &Path) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn folder(root: &Path, build: u64) -> PathBuf {
    root.join("versions").join(build.to_string())
}

fn lock(root: &Path) -> io::Result<fs::File> {
    fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .share_mode(0)
        .open(root.join("update.lock"))
}

fn write(root: &Path, file: &str, build: u64) -> io::Result<()> {
    let tmp = root.join("pointer.tmp");
    fs::write(&tmp, build.to_string())?;
    fs::rename(tmp, root.join(file))
}

fn active(root: &Path) -> (u64, PathBuf) {
    let base = number(&root.join("version.txt")).unwrap_or_default();
    if let Some(build) = number(&root.join("current.txt"))
        && build > base
    {
        let dir = folder(root, build);
        if dir.join("zed.exe").is_file() && number(&dir.join("version.txt")) == Some(build) {
            return (build, dir);
        }
    }
    (base, root.to_owned())
}

pub fn accepts(root: &Path, build: u64) -> bool {
    build > active(root).0
        && number(&root.join("pending.txt")).is_none_or(|pending| pending < build)
        && number(&root.join("failed.txt")) != Some(build)
        && !root.join("pause-updates").exists()
}

pub fn stage(root: &Path, build: u64, extracted: &Path) -> io::Result<()> {
    let _guard = lock(root)?;
    if !accepts(root, build) {
        return Err(io::Error::other(
            "Build already staged, superseded or rolled back",
        ));
    }
    let destination = folder(root, build);
    if destination.exists() && number(&destination.join("version.txt")) == Some(build) {
        // A previous process may have exited between the two renames.
        fs::remove_dir_all(&destination)?;
    }
    fs::rename(extracted, destination)?;
    write(root, "pending.txt", build)
}

pub fn select(root: &Path, probe: impl FnOnce(&Path) -> io::Result<bool>) -> io::Result<PathBuf> {
    let _guard = lock(root)?;
    let (previous, current) = active(root);
    let pending = root.join("pending.txt");
    let Some(build) = number(&pending) else {
        return Ok(current);
    };
    let next = folder(root, build);
    if build <= previous || root.join("pause-updates").exists() {
        fs::remove_file(pending)?;
        return Ok(current);
    }
    if number(&next.join("version.txt")) != Some(build)
        || !next.join("zed.exe").is_file()
        || !probe(&next)?
    {
        fs::rename(pending, root.join("failed.txt"))?;
        return Ok(current);
    }
    write(root, "current.txt.previous", previous)?;
    fs::rename(pending, root.join("current.txt"))?;
    for entry in fs::read_dir(root.join("versions"))? {
        let entry = entry?;
        if let Ok(old) = entry.file_name().to_string_lossy().parse::<u64>()
            && old < build
            && old != previous
            && entry.file_type()?.is_dir()
            && number(&entry.path().join("version.txt")) == Some(old)
            && let Err(error) = fs::remove_dir_all(entry.path())
        {
            eprintln!("Could not remove Motion build {old}: {error}");
        }
    }
    Ok(next)
}

pub fn ready() -> io::Result<()> {
    let exe = env::current_exe()?;
    if let Some(dir) = exe.parent()
        && dir.join("trial").exists()
    {
        fs::rename(dir.join("trial"), dir.join("ready"))?;
    }
    Ok(())
}

#[allow(
    clippy::disallowed_methods,
    reason = "The bootstrap runs before Zed initializes"
)]
pub fn start() -> io::Result<Option<String>> {
    let profile = PathBuf::from(
        env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("Missing LOCALAPPDATA"))?,
    )
    .join("ZedMotion");
    let root = root()?;
    let exe = env::current_exe()?;
    if exe.parent() == Some(root.as_path()) && root.join("version.txt").is_file() {
        let launch = |dir: &Path| {
            Command::new(dir.join("zed.exe"))
                .args(env::args_os().skip(1))
                .spawn()
        };
        let mut started = false;
        let selected = select(&root, |dir| {
            if dir.join("ready").exists() {
                fs::remove_file(dir.join("ready"))?;
            }
            fs::write(dir.join("trial"), "")?;
            let mut child = match launch(dir) {
                Ok(child) => child,
                Err(error) => {
                    eprintln!("Motion trial failed: {error}");
                    return Ok(false);
                }
            };
            started = true;
            loop {
                if dir.join("ready").exists() {
                    return Ok(true);
                }
                if let Some(status) = child.try_wait()? {
                    // A clean exit can mean the request went to a running instance.
                    if status.success() {
                        return Err(io::Error::other("Trial exited before opening a window"));
                    }
                    started = false;
                    return Ok(false);
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        });
        if started {
            if let Err(error) = selected {
                eprintln!("Motion activation postponed: {error}");
            }
            return Ok(None);
        }
        let destination = selected.unwrap_or_else(|error| {
            eprintln!("Motion activation skipped: {error}");
            active(&root).1
        });
        if destination != root {
            match launch(&destination) {
                Ok(_) => return Ok(None),
                Err(error) => eprintln!("Could not launch active Motion build: {error}"),
            }
        }
    }
    Ok(Some(profile.to_string_lossy().into_owned()))
}
