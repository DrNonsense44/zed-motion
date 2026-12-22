#[path = "../crates/auto_update/src/motion_package.rs"]
mod package;

#[test]
fn verified_zip_must_contain_the_announced_build() -> anyhow::Result<()> {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use std::{fs, process::Command};
    let root = std::env::temp_dir().join(format!("Motion zip {}", std::process::id()));
    let source = root.join("source");
    let stage = root.join("stage");
    fs::create_dir_all(source.join("bin"))?;
    fs::create_dir_all(source.join("x64"))?;
    fs::create_dir_all(&stage)?;
    for name in [
        "zed.exe",
        "bin/zed.exe",
        "conpty.dll",
        "x64/OpenConsole.exe",
    ] {
        fs::write(source.join(name), "fixture")?;
    }
    fs::write(source.join("version.txt"), "42\r\n")?;
    let path = root.join("Motion.zip");
    assert!(
        Command::new("tar.exe")
            .arg("-caf")
            .arg(&path)
            .arg("-C")
            .arg(&source)
            .arg(".")
            .status()?
            .success()
    );
    let key = Ed25519KeyPair::from_seed_unchecked(&[3; 32]).expect("test key");
    let hash = hex::encode(ring::digest::digest(
        &ring::digest::SHA256,
        &fs::read(&path)?,
    ));
    for build in [41, 42] {
        let data = serde_json::to_vec(&serde_json::json!({
            "build": build, "motion": "0.1.0", "zed": "1.34.0", "sha256": hash
        }))?;
        let mut signed = key.sign(&data).as_ref().to_vec();
        signed.extend(data);
        let release = package::verify(&signed, key.public_key().as_ref())?;
        let result = release.extract(&path, &stage);
        if build == 41 {
            assert!(result.is_err());
        } else {
            result?;
        }
    }
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn reject_forged_manifest_and_incomplete_download() -> anyhow::Result<()> {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let key = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).expect("test key");
    let data = br#"{"build":17,"motion":"0.2.0","zed":"1.33.0","sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}"#;
    let mut signed = key.sign(data).as_ref().to_vec();
    signed.extend_from_slice(data);
    let public = key.public_key().as_ref();
    let release = package::verify(&signed, public)?;
    assert_eq!(release.build, 17);
    assert!(release.check(b"abc".as_slice()).is_ok());
    assert!(release.check(b"ab".as_slice()).is_err());
    signed[0] ^= 1;
    assert!(package::verify(&signed, public).is_err());
    assert!(package::verify(&[], public).is_err());
    Ok(())
}
