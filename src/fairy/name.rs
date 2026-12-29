//! Hex's texts name the app in hundreds of places, in fifteen languages. They
//! are renamed as they are looked up, so none of them had to change.

use std::collections::HashMap;
use std::sync::Mutex;

/// Fairy's own page. Her updates come from its releases.
macro_rules! home {
    () => {
        "https://github.com/harumasa/fairy"
    };
}
pub(crate) use home;
pub const HOME: &str = home!();

/// `text` with Hex called Fairy. Kept for good, as the texts are few.
pub fn named(text: &str) -> &str {
    // Hex's own tests compare Hex's own words.
    if cfg!(test) || !mentions(text) {
        return text;
    }
    static NAMED: Mutex<Option<HashMap<String, &'static str>>> = Mutex::new(None);
    let mut named = NAMED.lock().unwrap_or_else(|error| error.into_inner());
    named
        .get_or_insert_default()
        .entry(text.to_owned())
        .or_insert_with(|| rename(text).leak())
}

fn mentions(text: &str) -> bool {
    text.contains("Hex") || text.contains("hex")
}

/// Hex's page, except for the agent instructions, which are the same for both.
const HEX_HOME: &str = "anoma.ly/hex";

/// Whole words only. Hex's file names, web addresses and microphone keep theirs.
fn rename(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    if let Some((before, after)) = text.split_once(HEX_HOME)
        && !after.starts_with('/')
    {
        let home = HOME.trim_start_matches("https://");
        return rename(before) + home + &rename(after);
    }
    while let Some(at) = rest.find("Hex").into_iter().chain(rest.find("hex")).min() {
        let (before, word) = (&rest[..at], &rest[at..at + 3]);
        let after = &rest[at + 3..];
        out += before;
        let mut next = after.chars();
        let (first, second) = (next.next(), next.next());
        let glued = |c: char| c.is_alphanumeric() || matches!(c, '/' | '_' | '-' | '@');
        let whole = !out.ends_with(|c: char| glued(c) || c == '.')
            && !first.is_some_and(glued)
            && !(first == Some('.') && second.is_some_and(char::is_alphanumeric))
            && !after.starts_with(" Microphone");
        out += match (whole, word) {
            (true, "Hex") => "Fairy",
            (true, _) => "fairy",
            (false, word) => word,
        };
        rest = after;
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_apps_name_changes() {
        for (hex, fairy) in [
            ("Quit Hex", "Quit Fairy"),
            ("Hex's words. Hex.", "Fairy's words. Fairy."),
            ("Beende Hex …", "Beende Fairy …"),
            ("hex history --since 7d", "fairy history --since 7d"),
            ("hex://labs", "fairy://labs"),
            ("anoma.ly/hex/skill.md", "anoma.ly/hex/skill.md"),
            (
                "Install Hex from anoma.ly/hex to",
                "Install Fairy from github.com/harumasa/fairy to",
            ),
            (
                "hex.config.ts and hex-annotate",
                "hex.config.ts and hex-annotate",
            ),
            ("Hex Microphone", "Hex Microphone"),
            ("Hexagon, hexes, Éhex", "Hexagon, hexes, Éhex"),
            ("Nothing", "Nothing"),
        ] {
            assert_eq!(rename(hex), fairy);
        }
    }
}
