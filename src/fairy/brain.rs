//! Decides what a dictation means: something to do, or words to type.
//!
//! Only a whole dictation that is a command, with every name in it known,
//! counts. Everything else is typed, so ordinary sentences are never lost.
use std::{collections::BTreeMap, path::PathBuf};

/// The names a command can use.
#[derive(Clone, Default)]
pub struct World {
    pub apps: Vec<PathBuf>,
    pub folders: Vec<PathBuf>,
    /// Addresses by name. "Keddit, cadet" is one site and a way it gets misheard.
    pub sites: BTreeMap<String, String>,
    /// Search addresses, with `{}` where the words go.
    pub searches: BTreeMap<String, String>,
    /// The owner's own sentences, and the commands they stand for.
    pub phrases: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    OpenApp(PathBuf),
    OpenSite {
        name: String,
        url: String,
        with: Option<PathBuf>,
    },
    OpenFolder {
        folder: PathBuf,
        with: Option<PathBuf>,
    },
    Close(PathBuf),
    CloseAllBut(Vec<PathBuf>),
    Search {
        place: String,
        words: String,
        url: String,
    },
    Note(String),
}

const BROWSERS: [&str; 13] = [
    "Safari",
    "Google Chrome",
    "Firefox",
    "Arc",
    "Brave Browser",
    "Microsoft Edge",
    "Brave",
    "Brave Web Browser",
    "Chromium",
    "Chromium Web Browser",
    "Firefox Web Browser",
    "Opera",
    "Vivaldi",
];

const OPEN: [&str; 5] = ["open up", "open", "launch", "start", "switch to"];
const CLOSE: [&str; 3] = ["close", "quit", "exit"];
const END: [char; 6] = [' ', '.', '!', '?', ',', '\n'];

/// `text` without a greeting and its last full stop.
fn plain(text: &str) -> &str {
    let mut line = text.trim().trim_end_matches(END);
    for polite in ["hey fairy", "fairy", "please"] {
        line = after(line, polite).unwrap_or(line);
    }
    line
}

/// Whether `text` starts as a command does. Most dictations don't, so nobody
/// waits while Fairy looks up the names on this computer.
pub fn may_be_command(text: &str, phrases: &BTreeMap<String, String>) -> bool {
    let line = plain(text);
    let starts = |verb: &&str| after(line, verb).is_some();
    OPEN.iter().chain(&CLOSE).chain(&["search"]).any(starts)
        || note(line).is_some()
        || phrase(line, phrases).is_some()
}

/// What the owner made this sentence stand for. "good night, night night" is
/// one phrase said two ways.
fn phrase<'a>(line: &str, phrases: &'a BTreeMap<String, String>) -> Option<&'a str> {
    let line = squash(before(line, "please").unwrap_or(line));
    let same = |said: &str| !line.is_empty() && squash(said) == line;
    let (_, does) = phrases
        .iter()
        .find(|(said, _)| same(said) || said.split(',').any(same))?;
    Some(does)
}

/// The commands in "open Mail; close Notes". All of them must be known.
pub fn routine(does: &str, world: &World) -> Option<Vec<Act>> {
    let parts = does
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty());
    let acts: Option<Vec<Vec<Act>>> = parts.map(|part| command(part, world)).collect();
    acts.map(|acts| acts.concat())
        .filter(|acts| !acts.is_empty())
}

pub fn understand(text: &str, world: &World) -> Option<Vec<Act>> {
    match phrase(plain(text), &world.phrases) {
        Some(does) => routine(does, world),
        None => command(text, world),
    }
}

fn command(text: &str, world: &World) -> Option<Vec<Act>> {
    let mut line = plain(text);
    if let Some(note) = note(line) {
        return Some(vec![Act::Note(note)]);
    }
    line = before(line, "please").unwrap_or(line).trim_end_matches(END);
    for verb in OPEN {
        if let Some(rest) = after(line, verb) {
            return world.open(rest);
        }
    }
    for verb in CLOSE {
        if let Some(rest) = after(line, verb) {
            return world.close(rest);
        }
    }
    world.search(after(line, "search")?)
}

/// "Take a note …", or "note" with a pause after it. "Note that …" is a sentence.
fn note(line: &str) -> Option<String> {
    let rest = ["take a note", "make a note", "new note", "note to self"]
        .iter()
        .find_map(|start| after(line, start))
        .or_else(|| after(line, "note").filter(|_| line[4..].starts_with([',', ':', '.'])))?;
    let rest = ["that", "to"]
        .iter()
        .find_map(|word| after(rest, word))
        .unwrap_or(rest);
    let first = rest.chars().next()?;
    Some(first.to_uppercase().chain(rest.chars().skip(1)).collect())
}

impl World {
    fn open(&self, rest: &str) -> Option<Vec<Act>> {
        if let Some((what, app)) = rest
            .to_ascii_lowercase()
            .rfind(" in ")
            .map(|at| (&rest[..at], &rest[at + 4..]))
            && let Some(app) = self.app(app)
        {
            let site = || {
                self.site(what).map(|(name, url)| Act::OpenSite {
                    name,
                    url,
                    with: Some(app.clone()),
                })
            };
            let folder = || {
                self.folder(what).map(|folder| Act::OpenFolder {
                    folder,
                    with: Some(app.clone()),
                })
            };
            let browser = BROWSERS.contains(&label(&app).as_str());
            return if browser { site() } else { folder() }.map(|act| vec![act]);
        }
        each(rest, |name| {
            let named = |kind| before(name, kind).or_else(|| after(name, kind));
            if let Some(name) = named("folder").or_else(|| named("project")) {
                return self
                    .folder(name)
                    .map(|folder| Act::OpenFolder { folder, with: None });
            }
            let site = || {
                self.site(name).map(|(name, url)| Act::OpenSite {
                    name,
                    url,
                    with: None,
                })
            };
            self.app(name).map(Act::OpenApp).or_else(site)
        })
    }

    fn close(&self, rest: &str) -> Option<Vec<Act>> {
        for all in ["everything", "all apps", "all the apps", "every app"] {
            if let Some(rest) = after(rest, all) {
                let keep = ["except for", "except", "but"]
                    .iter()
                    .find_map(|but| after(rest, but))?;
                return Some(vec![Act::CloseAllBut(each(keep, |name| self.app(name))?)]);
            }
        }
        each(rest, |name| self.app(name).map(Act::Close))
    }

    /// "search YouTube for X" or "search for X on YouTube". The place must be named,
    /// because "search for the bug" is something people dictate.
    fn search(&self, rest: &str) -> Option<Vec<Act>> {
        let low = rest.to_ascii_lowercase();
        let first = low.find(" for ").map(|at| {
            (
                after(&rest[..at], "on").unwrap_or(&rest[..at]),
                &rest[at + 5..],
            )
        });
        let last = low.rfind(" on ").map(|at| {
            (
                &rest[at + 4..],
                after(&rest[..at], "for").unwrap_or(&rest[..at]),
            )
        });
        let (place, words, url) =
            [first, last]
                .into_iter()
                .flatten()
                .find_map(|(place, words)| {
                    let at = find(
                        place,
                        &self.searches.keys().map(String::as_str).collect::<Vec<_>>(),
                    )?;
                    let (place, url) = self.searches.iter().nth(at)?;
                    Some((place.clone(), words.trim().to_string(), url))
                })?;
        let url = url.replace("{}", &escape(&words));
        Some(vec![Act::Search { place, words, url }])
    }

    fn app(&self, name: &str) -> Option<PathBuf> {
        let labels: Vec<String> = self.apps.iter().map(|path| label(path)).collect();
        let find = |name| find(name, &labels.iter().map(String::as_str).collect::<Vec<_>>());
        // "What's App" is a name; "the Terminal app" only ends in one.
        let at = find(name).or_else(|| find(before(name, "app")?))?;
        Some(self.apps[at].clone())
    }

    fn site(&self, name: &str) -> Option<(String, String)> {
        let names = |names: &String| {
            names
                .split(',')
                .map(str::trim)
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let all: Vec<(String, &String, &String)> = self
            .sites
            .iter()
            .flat_map(|(key, url)| names(key).into_iter().map(move |name| (name, key, url)))
            .collect();
        let at = find(
            name,
            &all.iter()
                .map(|(name, ..)| name.as_str())
                .collect::<Vec<_>>(),
        )?;
        Some((names(all[at].1).swap_remove(0), all[at].2.clone()))
    }

    fn folder(&self, name: &str) -> Option<PathBuf> {
        let labels: Vec<String> = self.folders.iter().map(|path| label(path)).collect();
        let name = before(name, "folder")
            .or_else(|| before(name, "project"))
            .unwrap_or(name);
        find(name, &labels.iter().map(String::as_str).collect::<Vec<_>>())
            .map(|at| self.folders[at].clone())
    }
}

/// The name people use for an app or folder.
pub fn label(path: &std::path::Path) -> String {
    #[cfg(target_os = "linux")]
    if path.extension().is_some_and(|end| end == "desktop")
        && let Some(name) = crate::application_catalog::desktop_name(path)
    {
        return name;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    name.strip_suffix(".app").unwrap_or(&name).to_string()
}

/// One name, or several joined by commas and "and". All of them must be known.
fn each<T>(list: &str, known: impl Fn(&str) -> Option<T>) -> Option<Vec<T>> {
    if let Some(one) = known(list) {
        return Some(vec![one]);
    }
    let list = list.replace(", and ", ",").replace(" and ", ",");
    let names: Vec<&str> = list.split(',').collect();
    if names.len() < 2 {
        None
    } else {
        names.into_iter().map(|name| known(name.trim())).collect()
    }
}

fn squash(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Which of `names` was said: the whole name, else its first or last words, else
/// a slightly misheard one. Two equally good answers count as none.
fn find(said: &str, names: &[&str]) -> Option<usize> {
    let said = ["the", "my"]
        .iter()
        .find_map(|word| after(said, word))
        .unwrap_or(said);
    let said = match squash(said).as_str() {
        "vscode" => "visualstudiocode".into(),
        other => other.to_string(),
    };
    if let Some(at) = names.iter().position(|name| squash(name) == said) {
        return Some(at);
    }
    // Under four letters ("app", "it") is too little to guess from.
    if said.chars().count() < 4 {
        return None;
    }
    let only = |good: &dyn Fn(&str) -> bool| {
        let mut hits = names.iter().enumerate().filter(|(_, name)| good(name));
        let (at, first) = hits.next()?;
        hits.all(|(_, name)| name == first).then_some(at)
    };
    let part = |name: &str| {
        let words: Vec<&str> = name.split([' ', '-', '_', '.']).collect();
        (1..words.len())
            .any(|n| squash(&words[n..].concat()) == said || squash(&words[..n].concat()) == said)
    };
    let slips = match said.chars().count() {
        0..6 => 0,
        6..11 => 1,
        _ => 2,
    };
    only(&part).or_else(|| only(&|name| slips > 0 && distance(&squash(name), &said) <= slips))
}

/// How many letters must change to turn one word into the other.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for j in 0..b.len() {
            let swap = corner + usize::from(x != b[j]);
            corner = row[j + 1];
            row[j + 1] = swap.min(corner + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// What follows `start` when `text` begins with it as whole words.
fn after<'a>(text: &'a str, start: &str) -> Option<&'a str> {
    let head = text.get(..start.len())?;
    let rest = &text[start.len()..];
    let cut = rest.trim_start_matches([' ', ',', ':', '.']);
    // Speech recognition sometimes writes "OpenZZ lore".
    let apart = cut.len() < rest.len()
        || head.ends_with(char::is_lowercase) && rest.starts_with(char::is_uppercase);
    (head.eq_ignore_ascii_case(start) && apart && !cut.is_empty()).then_some(cut)
}

/// What comes before `end` when `text` finishes with it as a whole word.
fn before<'a>(text: &'a str, end: &str) -> Option<&'a str> {
    let at = text.len().checked_sub(end.len())?;
    let rest = text.get(..at)?;
    let cut = rest.trim_end_matches([' ', ',']);
    (text[at..].eq_ignore_ascii_case(end) && cut.len() < rest.len() && !cut.is_empty())
        .then_some(cut)
}

fn escape(words: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-_.~".contains(&b);
    words
        .bytes()
        .map(|b| {
            if plain(b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let paths = |dir: &str, names: &[&str]| {
            names
                .iter()
                .map(|n| PathBuf::from(format!("{dir}/{n}")))
                .collect()
        };
        let map = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect()
        };
        World {
            apps: paths(
                "/Applications",
                &[
                    "Google Chrome.app",
                    "Visual Studio Code.app",
                    "WhatsApp 2.app",
                    "WhatsApp.app",
                    "Unity Hub.app",
                    "App Store.app",
                    "FindMy.app",
                    "TV.app",
                    "System Settings.app",
                    "Terminal.app",
                    "Notes.app",
                    "Spotify.app",
                    "Safari.app",
                ],
            ),
            folders: paths(
                "/code",
                &["zzzlore", "react-juice", "react-juice-pro", "nth"],
            ),
            sites: map(&[
                ("YouTube", "https://youtube.com"),
                ("ZZZLore", "https://zzzlore.com"),
                ("GachaStatus", "https://gachastatus.com"),
                ("Keddit, cadet", "https://keddit.in"),
                ("Honkai Studio", "https://honkaistudio.app"),
            ]),
            searches: map(&[
                ("YouTube", "https://y.com/?q={}"),
                ("Google", "https://g.com/?q={}"),
            ]),
            phrases: map(&[
                ("good night, night night", "close everything except Notes"),
                (
                    "Start work",
                    "open Terminal and Chrome; open ZZZ lore in VS Code",
                ),
                ("open the door", "open Notes"),
                ("broken", "open Notes; open the moon"),
            ]),
        }
    }

    /// The acts as short words, or "-" when the dictation would be typed.
    fn says(text: &str) -> String {
        let with = |with: &Option<PathBuf>| {
            with.as_ref()
                .map(|app| format!(" in {}", label(app)))
                .unwrap_or_default()
        };
        let names = |list: &[PathBuf]| list.iter().map(|p| label(p)).collect::<Vec<_>>().join("+");
        let Some(acts) = understand(text, &world()) else {
            return "-".into();
        };
        let word = |act: &Act| match act {
            Act::OpenApp(app) => format!("open {}", label(app)),
            Act::OpenSite { name, with: w, .. } => format!("site {name}{}", with(w)),
            Act::OpenFolder { folder, with: w } => format!("folder {}{}", label(folder), with(w)),
            Act::Close(app) => format!("close {}", label(app)),
            Act::CloseAllBut(keep) => format!("close all but {}", names(keep)),
            Act::Search { url, .. } => format!("search {url}"),
            Act::Note(text) => format!("note {text}"),
        };
        acts.iter().map(word).collect::<Vec<_>>().join(", ")
    }

    #[test]
    fn apps() {
        for (said, does) in [
            ("Open Terminal.", "open Terminal"),
            ("open the terminal app please", "open Terminal"),
            ("Fairy, open Terminal.", "open Terminal"),
            ("Switch to Chrome", "open Google Chrome"),
            ("Quit VS Code", "close Visual Studio Code"),
            ("Open What's App!", "open WhatsApp"),
            ("Open Find My", "open FindMy"),
            ("Open settings", "open System Settings"),
            ("Open TV", "open TV"),
            ("Open Spotifi", "open Spotify"),
            (
                "Open Terminal and Chrome.",
                "open Terminal, open Google Chrome",
            ),
            (
                "Open Terminal, Notes, and Spotify.",
                "open Terminal, open Notes, open Spotify",
            ),
            ("Close Notes and Spotify", "close Notes, close Spotify"),
            (
                "Close everything except Chrome.",
                "close all but Google Chrome",
            ),
            (
                "Close all apps but Terminal and Notes",
                "close all but Terminal+Notes",
            ),
        ] {
            assert_eq!(says(said), does, "{said}");
        }
    }

    #[test]
    fn places() {
        for (said, does) in [
            ("Open YouTube.", "site YouTube"),
            ("Open Gacha Status", "site GachaStatus"),
            ("Open ZZZ lore.", "site ZZZLore"),
            ("OpenZZ lore.", "site ZZZLore"),
            (
                "OpenZZ Lore in VS Code.",
                "folder zzzlore in Visual Studio Code",
            ),
            ("Open gatcha status", "site GachaStatus"),
            ("Open Honke Studio", "site Honkai Studio"),
            ("Open cadet", "site Keddit"),
            ("Open YouTube and Terminal", "site YouTube, open Terminal"),
            ("Open ZZZ lore in Chrome", "site ZZZLore in Google Chrome"),
            (
                "Open ZZZ lore in VS Code.",
                "folder zzzlore in Visual Studio Code",
            ),
            (
                "Open the React Juice project in VS Code",
                "folder react-juice in Visual Studio Code",
            ),
            ("Open the React Juice folder", "folder react-juice"),
            (
                "Search YouTube for Kafka build.",
                "search https://y.com/?q=Kafka%20build",
            ),
            (
                "Search on Google for C++ & Rust",
                "search https://g.com/?q=C%2B%2B%20%26%20Rust",
            ),
            (
                "Search for Kafka build on YouTube",
                "search https://y.com/?q=Kafka%20build",
            ),
        ] {
            assert_eq!(says(said), does, "{said}");
        }
    }

    #[test]
    fn phrases() {
        for (said, does) in [
            ("Good night.", "close all but Notes"),
            ("Fairy, night night!", "close all but Notes"),
            (
                "Start work please.",
                "open Terminal, open Google Chrome, folder zzzlore in Visual Studio Code",
            ),
            ("Open the door", "open Notes"),
            // One part means nothing, so none of it happens.
            ("Broken.", "-"),
            ("Good night everyone", "-"),
        ] {
            assert_eq!(says(said), does, "{said}");
        }
        let phrases = world().phrases;
        for said in ["Good night.", "Open Terminal", "Take a note to eat"] {
            assert!(may_be_command(said, &phrases), "{said}");
        }
        assert!(!may_be_command("The weather is nice", &phrases));
    }

    #[test]
    fn notes() {
        assert_eq!(
            says("Note, check the 3.5 stream."),
            "note Check the 3.5 stream"
        );
        assert_eq!(
            says("Take a note check the stream"),
            "note Check the stream"
        );
        assert_eq!(
            says("Take a note to check the 3.5 stream."),
            "note Check the 3.5 stream"
        );
        assert_eq!(
            says("Note to self: open Terminal and close Chrome."),
            "note Open Terminal and close Chrome"
        );
        assert_eq!(
            says("Take a note that Élodie says please"),
            "note Élodie says please"
        );
    }

    #[test]
    fn ordinary_words_are_typed() {
        for said in [
            "",
            "Open",
            "Close.",
            "Note.",
            "Open the window",
            "Close the app",
            "Close everything",
            "Close everything except the door",
            "Open Terminal and run npm install",
            "Open Terminal. Then close Chrome.",
            "I should open Terminal",
            "Note that the build is broken",
            "Notes are important",
            "Search for the bug in main.rs",
            "Search the repo for the bug",
            "Openly Terminal",
            "Open the project in a new window",
            "Écoute",
            "OpenAI is hiring",
            "Close the file in Chrome",
        ] {
            assert_eq!(says(said), "-", "{said}");
        }
    }
}
