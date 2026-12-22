#[path = "../crates/auto_update/src/motion_install.rs"]
mod install;

use std::{fs, io};

#[test]
fn trial_editor() -> io::Result<()> {
    if std::env::var_os("MOTION_TEST_TRIAL").is_none() {
        return Ok(());
    }
    if install::start()?.is_some() {
        let exe = std::env::current_exe()?;
        let dir = exe.parent().expect("test editor folder");
        if dir.join("simulate-crash").exists() {
            std::process::exit(42);
        }
        fs::write(dir.join("opened"), "workspace")?;
        install::ready()?;
    }
    Ok(())
}

#[test]
fn launcher_rolls_back_a_crash_and_promotes_only_after_workspace_opens() -> io::Result<()> {
    let root = std::env::temp_dir().join(format!("Motion launch {}", std::process::id()));
    let launcher = root.join("zed.exe");
    fs::create_dir(&root)?;
    fs::copy(std::env::current_exe()?, &launcher)?;
    fs::write(root.join("version.txt"), "1")?;
    for build in [2, 3] {
        let stage = root.join("versions/stage");
        fs::create_dir_all(&stage)?;
        fs::copy(&launcher, stage.join("zed.exe"))?;
        fs::write(stage.join("version.txt"), build.to_string())?;
        if build == 2 {
            fs::write(stage.join("simulate-crash"), "")?;
        }
        install::stage(&root, build, &stage)?;
        let output = std::process::Command::new(&launcher)
            .env("MOTION_TEST_TRIAL", "1")
            .args(["--exact", "trial_editor"])
            .output()?;
        assert!(output.status.success(), "{output:?}");
        if build == 2 {
            assert!(root.join("opened").exists());
            assert_eq!(fs::read_to_string(root.join("failed.txt"))?, "2");
            fs::remove_file(root.join("opened"))?;
        } else {
            assert!(!root.join("opened").exists());
            assert!(root.join("versions/3/opened").exists());
            assert_eq!(fs::read_to_string(root.join("current.txt"))?, "3");
        }
    }
    fs::remove_dir_all(root)
}

#[test]
fn failed_upgrade_retains_last_working_editor() -> io::Result<()> {
    let root = std::env::temp_dir().join(format!("motion-test-{}", std::process::id()));
    fs::create_dir(&root)?;
    fs::write(root.join("version.txt"), "10")?;
    for build in [11, 12, 13] {
        let version = root.join("versions").join(build.to_string());
        let extracted = root.join("versions/stage");
        fs::create_dir_all(&extracted)?;
        fs::write(extracted.join("zed.exe"), "fixture")?;
        fs::write(extracted.join("version.txt"), build.to_string())?;
        install::stage(&root, build, &extracted)?;
        let selected = install::select(&root, |candidate| {
            assert_eq!(candidate, version);
            Ok(build != 12)
        })?;
        if build == 12 {
            assert_eq!(selected, root.join("versions/11"));
            assert!(!install::accepts(&root, 12));
        } else {
            assert_eq!(selected, version);
        }
    }
    assert!(!install::accepts(&root, 11));
    assert!(!root.join("versions/12").exists());
    assert!(root.join("versions/11").exists());
    fs::write(root.join("current.txt"), "../other")?;
    assert_eq!(install::select(&root, |_| unreachable!())?, root);
    fs::remove_dir_all(root)
}
