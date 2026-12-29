//! Carries out commands: opens, closes, searches, and writes notes.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[cfg_attr(target_os = "linux", path = "hands/linux.rs")]
#[cfg_attr(target_os = "macos", path = "hands/macos.rs")]
#[cfg_attr(target_os = "windows", path = "hands/windows.rs")]
mod platform;

use super::brain::{Act, World, label};
use super::commands::{Commands, full};
pub(super) use platform::edit;
use platform::{apps, close, close_all_but, open};
pub use platform::{hex_is_running, quit_hex};

/// Everything that can be named right now.
pub fn world(commands: &Commands) -> World {
    let inside = |dir: &Path| -> Vec<PathBuf> {
        let entries = fs::read_dir(dir).into_iter().flatten().flatten();
        entries.map(|entry| entry.path()).collect()
    };
    // A folder full of projects, or one project on its own.
    let projects = |dir: PathBuf| {
        if dir.join(".git").exists() {
            vec![dir]
        } else {
            inside(&dir)
        }
    };
    let folders = commands.projects.iter().flat_map(|dir| projects(full(dir)));
    World {
        apps: apps(),
        folders: folders
            .filter(|path| path.is_dir() && !label(path).starts_with('.'))
            .collect(),
        sites: commands.sites.clone(),
        searches: commands.searches.clone(),
        phrases: commands.phrases.clone(),
    }
}

/// Does everything asked and says so. `Err` names each part that failed.
pub fn perform(acts: &[Act], commands: &Commands) -> Result<String, String> {
    let failed: Vec<String> = acts
        .iter()
        .filter_map(|act| perform_one(act, commands).err())
        .collect();
    if failed.is_empty() {
        Ok(sentence(acts))
    } else {
        Err(failed.join(" "))
    }
}

/// "Opening Terminal and Safari. Closing Notes".
pub fn sentence(acts: &[Act]) -> String {
    let said: Vec<(&str, String)> = acts.iter().map(says).collect();
    let mut line = String::new();
    for (n, (verb, name)) in said.iter().enumerate() {
        let follows = n > 0 && said[n - 1].0 == *verb;
        line += match (n, follows) {
            (0, _) => "",
            (_, false) => ". ",
            _ if said.get(n + 1).is_some_and(|next| next.0 == *verb) => ", ",
            _ => " and ",
        };
        if !follows {
            line += verb;
            line += " ";
        }
        line += name;
    }
    line
}

fn says(act: &Act) -> (&'static str, String) {
    let within = |name: String, app: &Option<PathBuf>| match app {
        Some(app) => format!("{name} in {}", label(app)),
        None => name,
    };
    match act {
        Act::OpenApp(app) => ("Opening", label(app)),
        Act::OpenSite { name, with, .. } => ("Opening", within(name.clone(), with)),
        Act::OpenFolder { folder, with } => ("Opening", within(label(folder), with)),
        Act::Close(app) => ("Closing", label(app)),
        Act::CloseAllBut(keep) => {
            let keep: Vec<String> = keep.iter().map(|app| label(app)).collect();
            (
                "Closing",
                format!("everything except {}", keep.join(" and ")),
            )
        }
        Act::Search { place, words, .. } => ("Searching", format!("{place} for {words}")),
        Act::Note(text) => ("Noted:", text.clone()),
    }
}

fn perform_one(act: &Act, commands: &Commands) -> Result<(), String> {
    match act {
        Act::OpenApp(app) => open(app.as_ref(), None),
        Act::OpenSite { url, with, .. } => open(url.as_ref(), with.as_deref()),
        Act::OpenFolder { folder, with } => open(folder.as_ref(), with.as_deref()),
        Act::Search { url, .. } => open(url.as_ref(), None),
        Act::Close(app) => match close(app)? {
            Some(true) => Ok(()),
            Some(false) => Err(format!("{} won’t close.", label(app))),
            None => Err(format!("{} isn’t open.", label(app))),
        },
        Act::CloseAllBut(keep) => close_all_but(keep),
        Act::Note(text) => {
            let file = full(&commands.notes);
            note(&file, text).map_err(|error| format!("Can’t write to {}: {error}", file.display()))
        }
    }
}

fn note(file: &Path, text: &str) -> std::io::Result<()> {
    file.parent().map(fs::create_dir_all).transpose()?;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?;
    writeln!(file, "- {} {text}", now())
}

/// The local time, as "2026-12-29 14:30".
fn now() -> String {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let tm = crate::meeting::local_tm(since.unwrap_or_default().as_millis() as u64);
    let (year, month) = (tm.tm_year + 1900, tm.tm_mon + 1);
    let (day, hour, minute) = (tm.tm_mday, tm.tm_hour, tm.tm_min);
    format!("{year}-{month:02}-{day:02} {hour:02}:{minute:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_added_never_replaced() {
        let file = std::env::temp_dir().join(format!("fairy-{}/notes.md", std::process::id()));
        note(&file, "First").unwrap();
        note(&file, "Second").unwrap();
        let text = fs::read_to_string(&file).unwrap();
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "{text}");
        // "- 2026-12-29 14:30 First"
        assert_eq!(lines[0].len(), "- 2026-12-29 14:30 First".len(), "{text}");
        assert!(
            lines[0].ends_with(" First") && lines[1].ends_with(" Second"),
            "{text}"
        );
    }

    #[test]
    fn a_project_can_stand_alone() {
        let dir = std::env::temp_dir().join(format!("fairy-projects-{}", std::process::id()));
        fs::create_dir_all(dir.join("many/one")).unwrap();
        fs::create_dir_all(dir.join("alone/.git")).unwrap();
        let projects = ["many", "alone"].map(|name| dir.join(name).display().to_string());
        let commands = Commands {
            projects: projects.to_vec(),
            ..Commands::default()
        };
        let folders = world(&commands).folders;
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(folders, [dir.join("many/one"), dir.join("alone")]);
    }

    #[test]
    fn says_what_it_does() {
        let app = |name: &str| PathBuf::from(format!("/Applications/{name}.app"));
        let acts = [
            Act::OpenApp(app("Terminal")),
            Act::OpenApp(app("Notes")),
            Act::OpenFolder {
                folder: "/code/nth".into(),
                with: Some(app("Cursor")),
            },
            Act::CloseAllBut(vec![app("Safari")]),
        ];
        assert_eq!(
            sentence(&acts),
            "Opening Terminal, Notes and nth in Cursor. Closing everything except Safari"
        );
        // A bare Linux box has no display to look for windows on.
        #[cfg(not(target_os = "linux"))]
        assert_eq!(
            perform(&[Act::Close(app("No Such App"))], &Commands::default()),
            Err("No Such App isn’t open.".into())
        );
    }
}
