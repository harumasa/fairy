//! Fairy's look: the black menus of New Eridu, cream type, one color for what
//! is on and one for the thing to press, and the themes made from it.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, PoisonError};

use rune::{Color, TextStyle};
use rune_kit::Kit;
use serde::{Deserialize, Serialize};

/// Whether the app wears Fairy's look. Hex's own tests compare pictures and
/// sizes of Hex, so they get Hex.
// `FAIRY_LOOK=1 cargo test … rune_hud_frames` renders the pill in her look.
pub const LOOK: bool = !cfg!(test) || option_env!("FAIRY_LOOK").is_some();

/// Gabarito for words, for `AppSpec::fonts`; the theme's own faces follow it
/// for the letters it lacks, and for code.
static FONTS: [&[u8]; 4] = [
    include_bytes!("../../assets/fairy/Gabarito.ttf"),
    rune_theme_opencode::FONTS[0],
    rune_theme_opencode::FONTS[1],
    rune_theme_opencode::FONTS[2],
];

pub fn fonts() -> &'static [&'static [u8]] {
    if LOOK {
        &FONTS
    } else {
        rune_theme_opencode::FONTS
    }
}

pub fn families() -> (&'static str, &'static str) {
    if LOOK {
        ("Gabarito, Inter", rune_theme_opencode::FAMILIES.1)
    } else {
        rune_theme_opencode::FAMILIES
    }
}

/// What the app wears: the four "Keys", the AIs Fairy is one of, then places in
/// the city. Every theme but New Eridu is New Eridu's own light and dark,
/// turned to one hue.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Fairy,
    Jinni,
    Youkai,
    Ghost,
    NewEridu,
    SixthStreet,
    LuminaSquare,
    Waifei,
}

impl Theme {
    pub const ALL: [Self; 8] = [
        Self::Fairy,
        Self::Jinni,
        Self::Youkai,
        Self::Ghost,
        Self::NewEridu,
        Self::SixthStreet,
        Self::LuminaSquare,
        Self::Waifei,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Fairy => "Fairy",
            Self::Jinni => "Jinni",
            Self::Youkai => "Youkai",
            Self::Ghost => "Ghost",
            Self::NewEridu => "New Eridu",
            Self::SixthStreet => "Sixth Street",
            Self::LuminaSquare => "Lumina Square",
            Self::Waifei => "Waifei",
        }
    }

    const fn dye(self) -> Dye {
        let (hue, dark, light, lift, fill, pop) = match self {
            Self::Fairy => (266.0, 0.062, 0.034, 0.055, BLUE, 0x7fe0ff),
            // The Storyteller, in black and white.
            Self::Jinni => (275.0, 0.007, 0.004, 0.05, 0x666b78, 0xeceef4),
            // Youkai's own eye.
            Self::Youkai => (350.0, 0.055, 0.032, 0.045, 0xb0296f, 0xff9ac9),
            // Her plum screens, close to black, and the red of her mark.
            Self::Ghost => (338.0, 0.034, 0.018, 0.008, 0xd5153f, 0xff5c80),
            Self::NewEridu => (0.0, 0.0, 0.0, 0.0, BLUE, 0xfccc00),
            Self::SixthStreet => (52.0, 0.03, 0.032, 0.03, 0xb9470b, 0xffb63d),
            Self::LuminaSquare => (215.0, 0.038, 0.026, 0.035, 0x0b7684, 0xffa3b8),
            Self::Waifei => (168.0, 0.034, 0.028, 0.03, 0x0c7a5c, 0xf0c869),
        };
        Dye {
            hue,
            dark,
            light,
            lift,
            fill,
            pop,
        }
    }
}

/// How a theme differs from New Eridu.
struct Dye {
    /// Degrees round the OKLCH wheel, and how strong, in dark and in light.
    hue: f32,
    dark: f32,
    light: f32,
    /// How much lighter its dark side is, so its color shows.
    lift: f32,
    /// What is on, unless an [`Accent`] is chosen.
    fill: u32,
    /// The one thing to press, and the tape.
    pop: u32,
}

/// The color of what is on.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Accent {
    /// The theme's own.
    #[default]
    Theme,
    Blue,
    Violet,
    Pink,
    Orange,
    Green,
    Teal,
}

impl Accent {
    pub const ALL: [Self; 7] = [
        Self::Theme,
        Self::Blue,
        Self::Violet,
        Self::Pink,
        Self::Orange,
        Self::Green,
        Self::Teal,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Theme => "Theme's own",
            Self::Blue => "Blue",
            Self::Violet => "Violet",
            Self::Pink => "Pink",
            Self::Orange => "Orange",
            Self::Green => "Green",
            Self::Teal => "Teal",
        }
    }

    pub const fn fill(self, theme: Theme) -> u32 {
        match self {
            Self::Theme => theme.dye().fill,
            Self::Blue => BLUE,
            Self::Violet => 0x7a3ff2,
            Self::Pink => 0xc92272,
            Self::Orange => 0xb9470b,
            Self::Green => 0x1a7a3c,
            Self::Teal => 0x0b7684,
        }
    }
}

static WORN: [AtomicU8; 2] = [const { AtomicU8::new(0) }; 2];

/// Puts a look on; every surface has it from its next frame.
pub fn wear(theme: Theme, accent: Accent) {
    WORN[0].store(theme as u8, Ordering::Relaxed);
    WORN[1].store(accent as u8, Ordering::Relaxed);
}

/// Which of the four Keys looks out of her screen, by its place in
/// [`Theme::ALL`]. She keeps it herself in the city's themes.
pub fn key() -> usize {
    match worn().0 {
        theme @ (Theme::Jinni | Theme::Youkai | Theme::Ghost) => theme as usize,
        _ => 0,
    }
}

fn worn() -> (Theme, Accent) {
    let at = |n: usize| usize::from(WORN[n].load(Ordering::Relaxed));
    (Theme::ALL[at(0)], Accent::ALL[at(1)])
}

/// The kit every surface paints with. Hex calls `rune_theme_opencode::kit`.
pub fn kit(dark: bool) -> &'static Kit {
    if LOOK {
        let (theme, accent) = worn();
        kit_of(theme, accent, dark)
    } else {
        rune_theme_opencode::kit(dark)
    }
}

/// The kit of a look that may not be worn.
pub fn kit_of(theme: Theme, accent: Accent, dark: bool) -> &'static Kit {
    cached((theme, accent), dark, 0, || {
        dress(rune_theme_opencode::kit(dark).clone(), theme, accent)
    })
}

/// A kit made from [`kit`] by `make`, once for each look; `variant` tells the
/// makers apart and is never 0.
pub fn kit_variant(dark: bool, variant: u8, make: impl FnOnce() -> Kit) -> &'static Kit {
    cached(worn(), dark, variant, make)
}

type Key = ((Theme, Accent), bool, bool, u8);

fn cached(
    look: (Theme, Accent),
    dark: bool,
    variant: u8,
    make: impl FnOnce() -> Kit,
) -> &'static Kit {
    // Kits are lent out for good, so each is made once and kept: only the
    // looks that were tried on, a few kilobytes each.
    static KITS: Mutex<Vec<(Key, &'static Kit)>> = Mutex::new(Vec::new());
    let kits = || KITS.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (look, dark, rune::theme::blends_srgb(), variant);
    let found = kits().iter().find(|(k, _)| *k == key).map(|(_, kit)| *kit);
    found.unwrap_or_else(|| {
        // Not under the lock: one kit is made from another.
        let kit: &'static Kit = Box::leak(Box::new(make()));
        kits().push((key, kit));
        kit
    })
}

/// The speaking pill's colors, sRGB 0–1.
pub struct Pill {
    pub dots: [f32; 3],
    /// A dot the voice is on.
    pub lit: [f32; 3],
    /// The other strand's dots.
    pub second: [f32; 3],
    pub plate: [f32; 3],
}

pub fn pill() -> Pill {
    let (theme, accent) = worn();
    let dye = theme.dye();
    let [_, a, b] = lab(accent.fill(theme));
    let near_black = lab(0x0b0c18)[0];
    let tint = dye.dark.min(0.02);
    let (sin, cos) = dye.hue.to_radians().sin_cos();
    Pill {
        dots: rgb([0.65, a, b]),
        lit: rgb([0.9, a * 0.45, b * 0.45]),
        second: [16, 8, 0].map(|bits| (dye.pop >> bits & 0xff) as f32 / 255.0),
        plate: rgb([near_black, tint * cos, tint * sin]),
    }
}

/// OKLab of an sRGB color: lightness as the eye sees it, then hue and
/// strength together.
fn lab(shade: u32) -> [f32; 3] {
    let [r, g, b] = [16, 8, 0].map(|bits| {
        let c = (shade >> bits & 0xff) as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// The sRGB color of an OKLab one, 0–1, clipped to what a screen shows.
fn rgb([l, a, b]: [f32; 3]) -> [f32; 3] {
    let x = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let y = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let z = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_94 * z,
        -1.268_438 * x + 2.609_757_4 * y - 0.341_319_38 * z,
        -0.004_196_086_3 * x - 0.703_418_6 * y + 1.707_614_7 * z,
    ]
    .map(|c| {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    })
}

fn packed(color: [f32; 3]) -> u32 {
    color
        .iter()
        .fold(0, |all, c| all << 8 | (c * 255.0).round() as u32)
}

/// One appearance, from the back of the window to the front.
struct Shades {
    window: u32,
    panel: u32,
    plate: u32,
    raised: u32,
    track: u32,
    line: u32,
    edge: u32,
    ink: u32,
    muted: u32,
    faint: u32,
    accent: u32,
}

const DARK: Shades = Shades {
    window: 0x080809,
    panel: 0x111113,
    plate: 0x1c1c1f,
    raised: 0x29292d,
    track: 0x45454b,
    line: 0x303035,
    edge: 0x5c5c63,
    ink: 0xf1ecdc,
    muted: 0xb3afa3,
    faint: 0x918e84,
    accent: 0x86b2ff,
};

const LIGHT: Shades = Shades {
    window: 0xd3d1c8,
    panel: 0xe9e7df,
    plate: 0xfbfaf6,
    raised: 0xffffff,
    track: 0xaeaca2,
    line: 0xcfcdc3,
    edge: 0x8f8d84,
    ink: 0x131316,
    muted: 0x4f4d47,
    faint: 0x59574f,
    accent: 0x1746d1,
};

const BLUE: u32 = 0x2b67fb;
/// Words on any theme's `pop`.
const ON_POP: u32 = 0x131316;

impl Shades {
    /// `theme`'s own, from New Eridu's.
    fn of(theme: Theme, accent: Accent, dark: bool) -> Self {
        let mut s = if dark { DARK } else { LIGHT };
        let dye = theme.dye();
        let (strength, lift) = if dark {
            (dye.dark, dye.lift)
        } else {
            (dye.light, 0.0)
        };
        let (sin, cos) = dye.hue.to_radians().sin_cos();
        if theme != Theme::NewEridu {
            // Grounds take the color, words a breath of it.
            for (shade, part, lift) in [
                (&mut s.window, 0.8, lift),
                (&mut s.panel, 0.9, lift),
                (&mut s.plate, 1.0, lift),
                (&mut s.raised, 1.15, lift),
                (&mut s.track, 1.3, lift),
                (&mut s.line, 1.3, lift),
                (&mut s.edge, 1.4, lift),
                (&mut s.ink, 0.25, 0.0),
                (&mut s.muted, 0.6, lift / 2.0),
                (&mut s.faint, 0.7, lift / 2.0),
            ] {
                let c = strength * part;
                *shade = packed(rgb([lab(*shade)[0] + lift, c * cos, c * sin]));
            }
        }
        let own = [Theme::Fairy, Theme::NewEridu].contains(&theme) && accent == Accent::Theme;
        if !own {
            let [_, a, b] = lab(accent.fill(theme));
            let (l, part) = if dark { (0.8, 0.6) } else { (0.43, 0.9) };
            s.accent = packed(rgb([l, a * part, b * part]));
        }
        s
    }
}

fn dress(mut kit: Kit, theme: Theme, accent: Accent) -> Kit {
    let s = Shades::of(theme, accent, kit.dark);
    let c = &mut kit.c;
    let set = |slots: &mut [&mut Color], shade: u32| {
        for slot in slots {
            **slot = Color::srgb(shade);
        }
    };
    set(&mut [&mut c.page, &mut c.bg_deep], s.window);
    set(&mut [&mut c.bg_base], s.panel);
    set(
        &mut [
            &mut c.layer_01,
            &mut c.surface_base,
            &mut c.surface_raised,
            &mut c.surface_float,
        ],
        s.plate,
    );
    set(&mut [&mut c.layer_02, &mut c.bg_button_neutral], s.raised);
    set(&mut [&mut c.layer_03, &mut c.border_muted], s.line);
    set(&mut [&mut c.border_base, &mut c.border_weak], s.line);
    set(&mut [&mut c.layer_04], s.track);
    set(&mut [&mut c.border_strong], s.edge);
    set(
        &mut [&mut c.text_base, &mut c.text_strong, &mut c.icon_base],
        s.ink,
    );
    set(
        &mut [&mut c.text_muted, &mut c.icon_muted, &mut c.text_weak],
        s.muted,
    );
    set(&mut [&mut c.text_faint, &mut c.icon_faint], s.faint);
    set(
        &mut [&mut c.text_accent, &mut c.icon_accent, &mut c.border_focus],
        s.accent,
    );
    set(&mut [&mut c.bg_accent], accent.fill(theme));
    set(&mut [&mut c.bg_contrast], theme.dye().pop);
    set(&mut [&mut c.text_contrast, &mut c.icon_contrast], ON_POP);
    set(&mut [&mut c.knob, &mut c.knob_on], 0xffffff);
    kit.elevation.button_contrast.clear();

    // Gabarito is wider than Inter and needs no tracking; its middle weights
    // are what tell a title from its explanation.
    let ty = &mut kit.ty;
    let words = |style: &mut TextStyle, weight: f32| {
        style.weight = weight;
        style.tracking = 0.0;
    };
    words(&mut ty.ui, 480.0);
    words(&mut ty.ui_compact, 480.0);
    words(&mut ty.ui_medium, 580.0);
    words(&mut ty.small, 460.0);
    words(&mut ty.small_medium, 620.0);
    words(&mut ty.body, 440.0);
    words(&mut ty.body_medium, 700.0);
    words(&mut ty.text_small, 440.0);
    words(&mut ty.text_small_medium, 640.0);
    words(&mut ty.text_xsmall, 440.0);
    words(&mut ty.text_xsmall_medium, 640.0);
    kit
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG contrast of two opaque colors.
    fn contrast(a: Color, b: Color) -> f32 {
        let light = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b + 0.05;
        let (a, b) = (light(a), light(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn words_stay_readable_on_every_surface() {
        let looks = Theme::ALL
            .into_iter()
            .flat_map(|theme| Accent::ALL.map(|accent| (theme, accent)));
        for (theme, accent) in looks {
            for dark in [true, false] {
                let c = &kit_of(theme, accent, dark).c;
                for ground in [c.bg_deep, c.bg_base, c.layer_01] {
                    for ink in [c.text_base, c.text_muted, c.text_faint, c.text_accent] {
                        let ratio = contrast(ink, ground);
                        assert!(
                            ratio >= 4.5,
                            "{ratio:.1} {theme:?} {accent:?} dark={dark} {ink:?} {ground:?}"
                        );
                    }
                }
                assert!(contrast(c.text_contrast, c.bg_contrast) >= 4.5);
                assert!(
                    contrast(c.white, c.bg_accent) >= 4.5,
                    "{accent:?} {theme:?}"
                );
                // Red still means trouble.
                assert_eq!(c.danger.fg, rune_theme_opencode::kit(dark).c.danger.fg);
            }
        }
    }

    #[test]
    fn colors_survive_the_trip_through_lab() {
        for shade in [0x000000, 0xffffff, 0x2b67fb, 0xfccc00, 0x131316] {
            assert_eq!(packed(rgb(lab(shade))), shade, "{shade:06x}");
        }
    }
}
