//! Apps on a Mac.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use objc2::rc::Retained;
use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};
use objc2_foundation::{NSBundle, NSString};

use super::{full, label};

const HEX: &str = "anomaly.hex";

pub fn apps() -> Vec<PathBuf> {
    let inside = |dir: &Path| -> Vec<PathBuf> {
        let entries = fs::read_dir(dir).into_iter().flatten().flatten();
        entries.map(|entry| entry.path()).collect()
    };
    let is_app = |path: &PathBuf| path.extension().is_some_and(|end| end == "app");
    let mut apps = vec![PathBuf::from("/System/Library/CoreServices/Finder.app")];
    for dir in [
        "/Applications".into(),
        "/System/Applications".into(),
        full("~/Applications"),
    ] {
        let (here, others): (Vec<_>, Vec<_>) = inside(&dir).into_iter().partition(is_app);
        apps.extend(here);
        // One folder down, for Utilities and the like.
        let deeper = others.iter().filter(|path| path.is_dir());
        apps.extend(deeper.flat_map(|path| inside(path)).filter(is_app));
    }
    apps.retain(|app| !label(app).ends_with("URL Handler"));
    apps
}

/// Opens an app, a folder or an address, in the app `with` when given.
pub fn open(what: &OsStr, with: Option<&Path>) -> Result<(), String> {
    let mut command = Command::new("/usr/bin/open");
    if let Some(app) = with {
        command.arg("-a").arg(app);
    }
    ran(command.arg(what))
}

/// Opens a file in the owner's text editor.
pub fn edit(file: &Path) -> Result<(), String> {
    ran(Command::new("/usr/bin/open").arg("-t").arg(file))
}

fn ran(command: &mut Command) -> Result<(), String> {
    let ran = command.output().map_err(|error| error.to_string())?;
    if ran.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&ran.stderr);
    Err(format!("That won’t open: {}", why.trim()))
}

/// Asks the app to quit: whether it takes that, or `None` when it isn't open.
pub fn close(app: &Path) -> Result<Option<bool>, String> {
    let open = running(&bundle(app).unwrap_or_default());
    let closed = open.iter().map(|app| app.terminate());
    Ok(closed.reduce(|a, b| a && b))
}

pub fn close_all_but(keep: &[PathBuf]) -> Result<(), String> {
    for app in others(keep) {
        app.terminate();
    }
    Ok(())
}

/// Hex answers the same key, and both would type. Hex's own tests press that
/// key, so under test this Mac's Hex doesn't count.
pub fn hex_is_running() -> bool {
    !cfg!(test) && !running(HEX).is_empty()
}

pub fn quit_hex() {
    for app in running(HEX) {
        app.terminate();
    }
}

fn bundle(app: &Path) -> Option<String> {
    let bundle = NSBundle::bundleWithPath(&NSString::from_str(app.to_str()?))?;
    Some(bundle.bundleIdentifier()?.to_string())
}

/// Asked by identifier, because the list of all apps lags behind.
fn running(bundle: &str) -> Vec<Retained<NSRunningApplication>> {
    let id = NSString::from_str(bundle);
    NSRunningApplication::runningApplicationsWithBundleIdentifier(&id).to_vec()
}

/// The apps with a Dock icon, without `keep`, Finder and Fairy.
fn others(keep: &[PathBuf]) -> Vec<Retained<NSRunningApplication>> {
    let mut kept: Vec<String> = keep.iter().filter_map(|app| bundle(app)).collect();
    kept.push("com.apple.finder".into());
    let apps = NSWorkspace::sharedWorkspace()
        .runningApplications()
        .to_vec();
    apps.into_iter()
        .filter(|app| app.activationPolicy() == NSApplicationActivationPolicy::Regular)
        .filter(|app| app.processIdentifier() != std::process::id() as i32)
        .filter(|app| {
            let id = app.bundleIdentifier().map(|id| id.to_string());
            id.is_none_or(|id| !kept.contains(&id))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mac_has_apps() {
        let apps = apps();
        for name in ["Finder", "Safari", "Terminal", "Notes"] {
            assert!(apps.iter().any(|app| label(app) == name), "{name}");
        }
    }

    #[test]
    fn closing_everything_spares_finder_and_what_is_kept() {
        let names = |keep: &[PathBuf]| -> Vec<String> {
            let ids = others(keep)
                .into_iter()
                .filter_map(|app| app.bundleIdentifier());
            ids.map(|id| id.to_string()).collect()
        };
        let all = names(&[]);
        assert!(!all.contains(&"com.apple.finder".to_string()));
        for app in apps() {
            if let Some(id) = bundle(&app).filter(|id| all.contains(id)) {
                assert!(!names(std::slice::from_ref(&app)).contains(&id), "{id}");
            }
        }
    }
}
