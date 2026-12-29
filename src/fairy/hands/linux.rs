//! Apps on Linux: the desktop entries every launcher lists.

use std::ffi::OsStr;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::label;
use crate::application_catalog::{desktop_entries, desktop_exec, metadata};
use crate::linux::context::close_windows;

pub fn apps() -> Vec<PathBuf> {
    desktop_entries()
}

/// Opens an app, a folder or an address, in the app `with` when given.
pub fn open(what: &OsStr, with: Option<&Path>) -> Result<(), String> {
    let app = with.unwrap_or(Path::new(what));
    if app.extension().is_some_and(|end| end == "desktop") {
        let exec = desktop_exec(app).ok_or_else(|| format!("{} won’t open.", label(app)))?;
        return launch(&script(&exec, with.is_some()), with.map(|_| what));
    }
    launch("xdg-open \"$@\"", Some(what))
}

/// Opens a file in the owner's text editor.
pub fn edit(file: &Path) -> Result<(), String> {
    open(file.as_os_str(), None)
}

/// An entry's `Exec` as a line for `sh`: its quoting is the shell's own, and
/// its codes name what is opened, which `"$@"` holds.
fn script(exec: &str, with: bool) -> String {
    let mut line = String::new();
    let mut placed = false;
    let mut letters = exec.chars();
    while let Some(letter) = letters.next() {
        match (letter, letter == '%') {
            (_, false) => line.push(letter),
            _ => match letters.next() {
                Some('u' | 'U' | 'f' | 'F') => {
                    line += "\"$@\"";
                    placed = true;
                }
                Some('%') => line.push('%'),
                _ => {}
            },
        }
    }
    if with && !placed {
        line += " \"$@\"";
    }
    line
}

/// Runs on its own. Under systemd it gets a scope of its own too, or it would
/// close with Fairy, whose service takes everything it started along.
fn launch(script: &str, what: Option<&OsStr>) -> Result<(), String> {
    let mut command = if std::env::var_os("INVOCATION_ID").is_some() {
        let mut scope = Command::new("systemd-run");
        scope.args(["--user", "--scope", "--quiet", "--collect", "sh"]);
        scope
    } else {
        Command::new("sh")
    };
    let mut child = command
        .args(["-c", script, "sh"])
        .args(what)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|error| format!("That won’t open: {error}"))?;
    // Collected when it ends, or it would stay listed as a dead process.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// What an app's windows and process go by.
fn names(app: &Path) -> Vec<String> {
    let entry = app.file_stem().unwrap_or_default().to_string_lossy();
    let process = metadata(app).map(|app| app.name).unwrap_or_default();
    [entry.to_lowercase(), process]
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect()
}

const CANT: &str = "Your desktop doesn’t let apps close each other’s windows.";

/// Closes the app's windows as their X does, so it can still ask about unsaved
/// work: whether they took that, or `None` when it has none.
pub fn close(app: &Path) -> Result<Option<bool>, String> {
    let names = names(app);
    let asked = close_windows(&|window| names.iter().any(|name| window.contains(name)));
    Ok((asked.ok_or(CANT)? > 0).then_some(true))
}

pub fn close_all_but(keep: &[PathBuf]) -> Result<(), String> {
    let keep: Vec<String> = keep.iter().flat_map(|app| names(app)).collect();
    close_windows(&|window| !keep.iter().any(|name| window.contains(name)))
        .map(|_| ())
        .ok_or_else(|| CANT.into())
}

/// Hex answers the same key, and both would type.
pub fn hex_is_running() -> bool {
    let processes = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    !cfg!(test)
        && processes
            .filter_map(|process| std::fs::read_to_string(process.path().join("comm")).ok())
            .any(|name| name.trim_end() == "hex")
}

pub fn quit_hex() {
    if let Err(error) = launch("hex quit", None) {
        tracing::warn!(%error, "could not quit Hex");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_opened_lands_where_the_entry_asks() {
        for (exec, with, line) in [
            (
                "/usr/bin/code --new-window %F",
                true,
                "/usr/bin/code --new-window \"$@\"",
            ),
            (
                "\"/opt/My App/run\" %U",
                false,
                "\"/opt/My App/run\" \"$@\"",
            ),
            ("kitty", true, "kitty \"$@\""),
            ("kitty", false, "kitty"),
            ("app --icon %i 100%%", false, "app --icon  100%"),
        ] {
            assert_eq!(script(exec, with), line);
        }
    }
}
