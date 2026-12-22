use anyhow::{Context as _, Result, ensure};
use ring::{digest, signature};
use std::{
    fs,
    io::Read,
    os::windows::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
};

pub const RELEASES: &str = "https://github.com/DrNonsense44/zed-motion/releases";
pub const PUBLIC_KEY: &str = "d710b6eae259b9bdb5ed9d4d98f0d7163bfdcdf234eb752c300fbde3fcb7804d";

#[derive(serde::Deserialize)]
pub struct Package {
    pub build: u64,
    pub motion: String,
    pub zed: String,
    sha256: String,
}

pub fn verify(bytes: &[u8], public: &[u8]) -> Result<Package> {
    let (signature_bytes, data) = bytes
        .split_at_checked(64)
        .context("Incomplete Motion manifest")?;
    signature::UnparsedPublicKey::new(&signature::ED25519, public)
        .verify(data, signature_bytes)
        .map_err(|_| anyhow::anyhow!("Invalid Motion update signature"))?;
    let package: Package = serde_json::from_slice(data)?;
    semver::Version::parse(&package.motion)?;
    semver::Version::parse(&package.zed)?;
    Ok(package)
}

impl Package {
    #[allow(
        clippy::disallowed_methods,
        reason = "Use the system archiver with an absolute path and no console"
    )]
    pub fn extract(&self, archive: &Path, stage: &Path) -> Result<()> {
        // Deny writes and replacement between verification and extraction.
        let file = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(archive)?;
        self.check(&file)?;
        let tar =
            PathBuf::from(std::env::var_os("SystemRoot").context("Missing Windows directory")?)
                .join("System32/tar.exe");
        let result = std::process::Command::new(tar)
            .creation_flags(0x08000000)
            .arg("-xf")
            .arg(archive)
            .arg("-C")
            .arg(stage)
            .output()?;
        ensure!(result.status.success(), "Motion archive extraction failed");
        ensure!(
            fs::read_to_string(stage.join("version.txt"))?.trim() == self.build.to_string()
                && [
                    "zed.exe",
                    "bin/zed.exe",
                    "conpty.dll",
                    "x64/OpenConsole.exe"
                ]
                .iter()
                .all(|name| stage.join(name).is_file()),
            "Incomplete Motion package"
        );
        Ok(())
    }

    pub fn check(&self, mut reader: impl Read) -> Result<()> {
        let mut hash = digest::Context::new(&digest::SHA256);
        let mut buffer = [0; 65536];
        loop {
            let count = reader.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            hash.update(&buffer[..count]);
        }
        ensure!(
            hex::encode(hash.finish()) == self.sha256,
            "Corrupt Motion download"
        );
        Ok(())
    }
}
