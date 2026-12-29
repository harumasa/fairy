//! What the owner can name in a command, kept in `commands.json` beside
//! Hex's `settings.json`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::app_paths::{home_dir, support_dir};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Commands {
    pub on: bool,
    pub notes: String,
    pub projects: Vec<String>,
    /// Addresses by name. "Keddit, cadet" is one site and a way it is misheard.
    pub sites: BTreeMap<String, String>,
    /// Search addresses, with `{}` where the words go.
    pub searches: BTreeMap<String, String>,
    /// The owner's own sentences and the commands they stand for, with `;`
    /// between two: how a command is mended when it is misheard, or a routine.
    pub phrases: BTreeMap<String, String>,
}

impl Default for Commands {
    fn default() -> Self {
        let map = |pairs: &[(&str, &str)]| {
            let own = |(name, url): &(&str, &str)| (name.to_string(), url.to_string());
            pairs.iter().map(own).collect()
        };
        Self {
            on: true,
            notes: "~/Documents/Fairy Notes.md".into(),
            projects: vec!["~/Projects".into()],
            sites: map(&[
                ("YouTube", "https://www.youtube.com"),
                ("GitHub", "https://github.com"),
                ("Gmail", "https://mail.google.com"),
            ]),
            searches: map(&[
                ("Google", "https://www.google.com/search?q={}"),
                ("YouTube", "https://www.youtube.com/results?search_query={}"),
                ("GitHub", "https://github.com/search?q={}"),
                (
                    "Wikipedia",
                    "https://en.wikipedia.org/w/index.php?search={}",
                ),
            ]),
            phrases: BTreeMap::new(),
        }
    }
}

impl Commands {
    pub fn load() -> Result<Self, String> {
        Self::load_from(&file()?)
    }

    fn load_from(file: &Path) -> Result<Self, String> {
        match fs::read_to_string(file) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|error| format!("There is a mistake in commands.json: {error}")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(format!("Can’t read commands.json: {error}")),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        crate::durable::write_private(&file()?, text.as_bytes())
            .map_err(|error| format!("Can’t save commands.json: {error}"))
    }

    /// Opens the file in the owner's text editor.
    pub fn reveal() -> Result<(), String> {
        super::hands::edit(&file()?).map_err(|_| "Can’t open commands.json".into())
    }
}

fn file() -> Result<PathBuf, String> {
    Ok(support_dir()
        .map_err(|error| error.to_string())?
        .join("commands.json"))
}

/// `~/x` as a full path.
pub(super) fn full(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), home_dir()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => path.into(),
    }
}

/// Fairy's first start takes over the settings and models of a Hex on this
/// computer, so nothing is set up or downloaded twice. Hex keeps its own copies;
/// on APFS the models take no extra room. History stays with Hex.
pub fn import_hex() {
    let (Ok(own), Some(hex)) = (support_dir(), dirs::data_dir().map(|data| data.join("hex")))
    else {
        return;
    };
    if std::env::var_os("HEX_APPLICATION_SUPPORT_DIR").is_some()
        || own.join("settings.json").exists()
        || !hex.join("settings.json").exists()
    {
        return;
    }
    // Windows keeps models in its other data folder; elsewhere both are one.
    let models = dirs::data_local_dir()
        .unwrap_or_default()
        .join("hex/models");
    if let Err(error) = import(&hex, &models, &own) {
        tracing::warn!(%error, "could not take over Hex's settings");
    }
}

fn import(hex: &Path, models: &Path, own: &Path) -> std::io::Result<()> {
    crate::app_paths::create_private_dir(own)?;
    if models.is_dir() {
        copy_folder(models, &own.join("models"))?;
    }
    for name in ["onboarding-complete", "correction-pairs.json"] {
        if hex.join(name).exists() {
            fs::copy(hex.join(name), own.join(name))?;
        }
    }
    // Last, so an import that was cut short starts over.
    let mut settings: serde_json::Value =
        serde_json::from_slice(&fs::read(hex.join("settings.json"))?)?;
    forget_scripts(&mut settings);
    crate::durable::write_private(
        &own.join("settings.json"),
        serde_json::to_string_pretty(&settings)?.as_bytes(),
    )
}

/// Scripts stay in Hex's config folder, so their names mean nothing here.
fn forget_scripts(settings: &mut serde_json::Value) {
    const BUILT_IN: [&str; 3] = ["lowercase", "no-trailing-punctuation", "spongebob-case"];
    match settings {
        serde_json::Value::Object(map) => {
            for (key, value) in map {
                match value {
                    serde_json::Value::Array(ids) if key == "transformations" => {
                        ids.retain(|id| id.as_str().is_some_and(|id| BUILT_IN.contains(&id)));
                    }
                    value => forget_scripts(value),
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(forget_scripts),
        _ => {}
    }
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let (path, target) = {
            let entry = entry?;
            (entry.path(), to.join(entry.file_name()))
        };
        if path.is_dir() {
            copy_folder(&path, &target)?;
        } else {
            fs::copy(&path, &target)?;
            // A model is trusted by its size and time, so it keeps them.
            fs::File::options()
                .write(true)
                .open(&target)?
                .set_modified(path.metadata()?.modified()?)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fairy-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_mistake_in_the_file_is_reported_and_kept() {
        let dir = folder("commands");
        let file = dir.join("commands.json");
        assert_eq!(Commands::load_from(&file), Ok(Commands::default()));
        fs::write(&file, r#"{"on": false}"#).unwrap();
        let off = Commands::load_from(&file).unwrap();
        assert!(!off.on && off.sites == Commands::default().sites);
        fs::write(&file, "{ oops").unwrap();
        assert!(Commands::load_from(&file).unwrap_err().contains("mistake"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "{ oops");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn hex_is_taken_over_without_its_scripts() {
        let dir = folder("import");
        let (hex, own) = (dir.join("hex"), dir.join("own"));
        fs::create_dir_all(hex.join("models/deep")).unwrap();
        fs::write(hex.join("models/deep/model.gguf"), "weights").unwrap();
        fs::write(
            hex.join("settings.json"),
            r#"{"sound_theme":"classic","dictation_processing":{"default_mode":
                {"transformations":["app-commands","lowercase"]}}}"#,
        )
        .unwrap();
        import(&hex, &hex.join("models"), &own).unwrap();
        let time = |file: PathBuf| file.metadata().unwrap().modified().unwrap();
        assert_eq!(
            time(hex.join("models/deep/model.gguf")),
            time(own.join("models/deep/model.gguf"))
        );
        let settings: serde_json::Value =
            serde_json::from_slice(&fs::read(own.join("settings.json")).unwrap()).unwrap();
        assert_eq!(settings["sound_theme"], "classic");
        assert_eq!(
            settings["dictation_processing"]["default_mode"]["transformations"],
            serde_json::json!(["lowercase"])
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
