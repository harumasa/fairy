//! The clicks of Fairy's own window (`scripts/sounds/fairy.py`), quieter than
//! any dictation sound and silent when sounds are off.

use rodio::buffer::SamplesBuffer;

use super::{Result, Tone, decode_wav, play};

/// What was pressed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Click {
    /// A button or a choice.
    Press,
    /// A switch thrown on or off.
    On,
    Off,
    /// Another page.
    Page,
}

/// Plays `click` in Fairy; Hex's own tests never hear it asked for.
pub fn click(click: Click) {
    if crate::fairy::LOOK {
        play(Tone::Click(click));
    }
}

/// In [`Click`]'s order.
pub(super) fn load() -> Result<[SamplesBuffer; 4]> {
    Ok([
        decode_wav(bundled_sound!("fairy", "press"))?,
        decode_wav(bundled_sound!("fairy", "on"))?,
        decode_wav(bundled_sound!("fairy", "off"))?,
        decode_wav(bundled_sound!("fairy", "page"))?,
    ])
}
