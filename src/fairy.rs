//! What Fairy adds to Hex: her name, her colors, and voice commands. The rest
//! of the app is Hex, touched as little as possible so its updates still merge.

mod brain;
mod commands;
pub mod discord;
mod hands;
mod name;
mod theme;

pub use brain::{World, routine, understand};
pub use commands::{Commands, import_hex};
pub use hands::{hex_is_running, quit_hex, sentence, world};
pub(crate) use name::home;
pub use name::{HOME, named};
pub use theme::{Accent, LOOK, Theme, families, fonts, key, kit, kit_of, kit_variant, pill, wear};

/// Does what `text` asks when all of it is a command, and says what happened.
/// `None` means these are words to type.
pub fn run(text: &str) -> Option<Result<String, String>> {
    let commands = match Commands::load() {
        Ok(commands) => commands,
        Err(error) => {
            tracing::warn!(%error, "voice commands are off until their file is fixed");
            return None;
        }
    };
    if !commands.on {
        return None;
    }
    if !brain::may_be_command(text, &commands.phrases) {
        return None;
    }
    let acts = understand(text, &world(&commands))?;
    Some(hands::perform(&acts, &commands))
}

/// `run` for Windows and Linux, whose output workers show nothing themselves:
/// says how it went under the pill, and leaves no words to type.
#[cfg(not(target_os = "macos"))]
pub fn obey(text: &str) -> Option<Result<String, String>> {
    let done = run(text)?;
    match &done {
        Ok(said) => crate::rune_ui::live_text::show_done(said.clone()),
        Err(error) => crate::rune_ui::live_text::show_failure(error),
    }
    Some(done.map(|_| String::new()))
}
