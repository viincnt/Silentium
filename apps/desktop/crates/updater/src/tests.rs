use crate::{
    download::checksum_for,
    install::bundle_of,
    release::{self, asset_name},
    signature,
    version::{Version, is_newer},
};
use std::path::Path;

#[test]
fn versions_are_read_and_ordered_like_semver() {
    assert!(is_newer("0.11.0", "1.0.0"));
    assert!(is_newer("1.0.0", "v1.0.1"));
    assert!(is_newer("1.9.0", "1.10.0"));
    assert!(!is_newer("1.0.0", "1.0.0"));
    assert!(!is_newer("1.0.1", "1.0.0"));
    // A pre-release comes before its release.
    assert!(is_newer("1.0.0-rc.1", "1.0.0"));
    assert!(!is_newer("1.0.0", "1.0.0-rc.1"));
    // Nonsense is never an update.
    assert!(!is_newer("1.0.0", "latest"));
    assert!(!is_newer("1.0", "1.0.1"));
    assert!(!is_newer("1.0.0", "1.0.0.1"));
    assert_eq!(Version::parse("v1.2.3+abc").unwrap().to_string(), "1.2.3");
}

fn api(tag: &str, extra: &str, assets: &[&str]) -> String {
    let assets: Vec<String> = assets
        .iter()
        .map(|n| {
            format!(
                r#"{{"name":"{n}","browser_download_url":"https://example.com/{n}","size":42}}"#
            )
        })
        .collect();
    format!(
        r#"{{"tag_name":"{tag}","body":"Notes","html_url":"https://example.com/r"{extra},"assets":[{}]}}"#,
        assets.join(",")
    )
}

#[test]
fn a_newer_release_names_the_file_for_this_system_and_its_checksums() {
    let v = Version::parse("1.0.0").unwrap();
    let mine = asset_name(&v, "macos", "aarch64");
    assert_eq!(mine, "Silentium-1.0.0-macos-aarch64.zip");
    let json = api(
        "v1.0.0",
        "",
        &[
            &mine,
            "Silentium-1.0.0-windows-x86_64.zip",
            release::CHECKSUMS,
            signature::SIGNATURE,
        ],
    );
    let found = release::parse(&json, "0.11.0", "macos", "aarch64")
        .unwrap()
        .expect("a newer release");
    assert_eq!(found.version, v);
    assert_eq!(found.asset.name, mine);
    assert_eq!(found.checksums.unwrap().name, "SHA256SUMS.txt");
    assert_eq!(found.signature.unwrap().name, "SHA256SUMS.txt.sig");
    assert_eq!(found.notes, "Notes");
}

#[test]
fn no_update_when_current_drafts_prereleases_or_no_file_for_this_system() {
    let file = asset_name(&Version::parse("1.0.0").unwrap(), "macos", "aarch64");
    let json = api("v1.0.0", "", &[&file]);
    assert!(
        release::parse(&json, "1.0.0", "macos", "aarch64")
            .unwrap()
            .is_none()
    );
    assert!(
        release::parse(&json, "1.0.1", "macos", "aarch64")
            .unwrap()
            .is_none()
    );
    let draft = api("v1.0.0", r#","draft":true"#, &[&file]);
    assert!(
        release::parse(&draft, "0.9.0", "macos", "aarch64")
            .unwrap()
            .is_none()
    );
    let pre = api("v1.0.0", r#","prerelease":true"#, &[&file]);
    assert!(
        release::parse(&pre, "0.9.0", "macos", "aarch64")
            .unwrap()
            .is_none()
    );
    // Newer, but built for another system only.
    assert!(matches!(
        release::parse(&json, "0.9.0", "windows", "x86_64"),
        Err(crate::Error::NoBuild)
    ));
    assert!(release::parse("not json", "0.9.0", "macos", "aarch64").is_err());
}

#[test]
fn a_checksum_is_found_by_file_name() {
    let a = "a".repeat(64);
    let b = "B".repeat(64);
    let sums = format!("{a}  one.zip\n{b} *two.zip\nshort  three.zip\n");
    assert_eq!(checksum_for(&sums, "one.zip"), Some(a));
    assert_eq!(checksum_for(&sums, "two.zip"), Some("b".repeat(64)));
    assert_eq!(checksum_for(&sums, "three.zip"), None);
    assert_eq!(checksum_for(&sums, "four.zip"), None);
}

#[test]
fn the_bundle_is_found_from_the_executable() {
    assert_eq!(
        bundle_of(Path::new(
            "/Applications/Silentium.app/Contents/MacOS/silentium"
        )),
        Some("/Applications/Silentium.app".into())
    );
    assert_eq!(bundle_of(Path::new("/repo/target/debug/silentium")), None);
}

/// Talks to GitHub: `cargo test -p silentium-updater -- --ignored`.
#[test]
#[ignore]
fn the_latest_release_can_be_asked_for() {
    // The running version is the latest, or newer: nothing to update to.
    assert!(matches!(crate::check("999.0.0"), Ok(None)));
}

/// Replaces a fake installed app with the one in a real archive, with the
/// system's own `ditto`, the way an update does (without starting it).
#[cfg(target_os = "macos")]
#[test]
fn macos_replaces_the_bundle_and_keeps_the_old_one_when_it_cannot() {
    use std::{fs, process::Command};
    let root = std::env::temp_dir().join(format!("silentium-install-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let make = |dir: &Path, tag: &str| {
        let bin = dir.join("Silentium.app/Contents/MacOS");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("silentium"), tag).unwrap();
    };
    let installed = root.join("apps");
    make(&installed, "old");
    let fresh = root.join("fresh");
    make(&fresh, "new");
    let archive = root.join("Silentium-9.9.9-macos-aarch64.zip");
    let status = Command::new("ditto")
        .args(["-c", "-k", "--keepParent"])
        .arg(fresh.join("Silentium.app"))
        .arg(&archive)
        .status()
        .unwrap();
    assert!(status.success());

    let exe = installed.join("Silentium.app/Contents/MacOS/silentium");
    let target = crate::install::replace_bundle(&archive, &exe).unwrap();
    assert_eq!(target, installed.join("Silentium.app"));
    assert_eq!(fs::read_to_string(&exe).unwrap(), "new");
    assert!(!installed.join(".Silentium.app.old").exists());

    // Not an app: nothing is touched.
    let loose = root.join("loose/silentium");
    assert!(matches!(
        crate::install::replace_bundle(&archive, &loose),
        Err(crate::Error::NotInstalled)
    ));
    let _ = fs::remove_dir_all(&root);
}

/// The new app opens after the old one is gone, not while it still runs.
#[cfg(unix)]
#[test]
fn the_new_app_starts_only_after_the_old_one_has_exited() {
    use std::{fs, process::Command, thread, time::Duration};
    let root = std::env::temp_dir().join(format!("silentium-relaunch-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let marker = root.join("started");

    // Stands for the running app.
    let mut old = Command::new("sleep").arg("1").spawn().unwrap();
    crate::install::relaunch_after_exit("/usr/bin/touch", old.id(), &marker).unwrap();

    thread::sleep(Duration::from_millis(400));
    assert!(!marker.exists(), "started while the old app still ran");
    old.wait().unwrap();
    for _ in 0..50 {
        if marker.exists() {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    assert!(marker.exists(), "never started after the old app exited");
    let _ = fs::remove_dir_all(&root);
}
