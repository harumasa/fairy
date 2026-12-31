//! General's Theme: light or dark, Fairy's themes, and the color of what is
//! on. English only, like the Commands page.

use rune::{El, Tx, col, el, row, text};

use super::super::controls::{self, CardRow, Paint, eridu, icon_row, section, segmented_tx};
use super::super::icons;
use super::Ui;
use crate::app_settings::AppearanceTheme;
use crate::fairy::{Accent, LOOK, Theme, kit_of, wear};

/// Puts the chosen look on, and says whether the window draws dark.
pub(in crate::rune_ui) fn dark(ui: &Ui, system: bool) -> bool {
    if LOOK {
        wear(ui.settings.theme, ui.settings.accent);
    }
    crate::labs::window_dark(&ui.settings.labs, system)
}

pub(super) fn theme_section(ui: &Ui, p: Paint) -> Option<El> {
    if !LOOK {
        return None;
    }
    let labs = &ui.settings.labs;
    let shown = if labs.appearance {
        labs.appearance_theme
    } else {
        AppearanceTheme::System
    };
    let selected = AppearanceTheme::ALL.iter().position(|it| *it == shown);
    let appearance = segmented_tx(
        p,
        "appearance-choice",
        "Appearance",
        &["System", "Light", "Dark"],
        selected.unwrap_or(0),
        |ui: &mut Ui, index, tx: &mut Tx| {
            tx.instant();
            ui.update(|settings| {
                settings.labs.appearance = true;
                settings.labs.appearance_theme = AppearanceTheme::ALL[index];
            });
        },
    );
    let rows: Vec<CardRow> = vec![
        icon_row(
            p,
            "appearance",
            &icons::HALF,
            "Appearance",
            None,
            appearance,
        )
        .into(),
        themes(ui, p).into(),
        icon_row(
            p,
            "accent",
            &icons::DROP,
            "Accent color",
            Some(ui.settings.accent.name()),
            accents(ui, p),
        )
        .into(),
    ];
    Some(section(p, "theme-section", "Theme", rows))
}

/// Among General's application rows.
pub(super) fn discord_row(ui: &Ui, p: Paint) -> Option<CardRow> {
    let row = || {
        controls::icon_toggle_row(
            p,
            "discord-activity",
            &icons::GAMEPAD,
            "Show on Discord",
            "Your profile says Fairy is open and shows her theme, never what you say",
            ui.settings.discord_activity,
            |ui: &mut Ui| {
                let on = !ui.settings.discord_activity;
                ui.update(|settings| settings.discord_activity = on);
            },
        )
    };
    LOOK.then(|| row().into())
}

fn themes(ui: &Ui, p: Paint) -> El {
    let accent = ui.settings.accent;
    row()
        .key("theme")
        .role("radiogroup")
        .label("Theme")
        .test_id(controls::SETTING_ROW)
        .padding(16.0)
        .gap(12.0)
        .flex_wrap()
        .children(Theme::ALL.map(|theme| tile(p, theme, accent, ui.settings.theme == theme)))
}

/// The window in small, wearing `theme`.
fn tile(p: Paint, theme: Theme, accent: Accent, on: bool) -> El {
    let c = &p.k.c;
    let worn = Paint {
        k: kit_of(theme, accent, p.k.dark),
        ..p
    };
    let w = &worn.k.c;
    let bar =
        |width: f32, height: f32, color| el().size(width, height).radius(height / 2.0).fill(color);
    let side = col()
        .key("side")
        .w(34.0)
        .gap(5.0)
        .child(bar(34.0, 10.0, w.text_base))
        .child(bar(24.0, 5.0, w.layer_04))
        .child(bar(28.0, 5.0, w.layer_04))
        .child(bar(20.0, 5.0, w.layer_04));
    let page = eridu::plate(worn, "page")
        .grow(1.0)
        .padding(8.0)
        .justify_between()
        .child(
            row()
                .key("head")
                .center_y()
                .justify_between()
                .child(eridu::lean(bar(34.0, 7.0, w.text_base)))
                .child(eridu::tape(worn, 36.0)),
        )
        .child(
            row()
                .key("line")
                .center_y()
                .justify_between()
                .pr(10.0)
                .child(bar(52.0, 5.0, w.text_muted))
                .child(eridu::lean(
                    el().size(18.0, 10.0).radius(3.0).fill(w.bg_accent),
                )),
        );
    let preview = row()
        .key("preview")
        .h(64.0)
        .padding(7.0)
        .gap(7.0)
        .radius(10.0)
        .fill(w.bg_deep)
        .child(side)
        .child(page)
        .a11y_hidden();
    let (edge, ink) = if on {
        (c.bg_accent, p.text())
    } else {
        (c.border_base, p.muted())
    };
    col()
        .key(format!("theme-{}", theme.name()))
        .role("radio")
        .label(theme.name())
        .checked(on)
        .w(196.0)
        .grow(1.0)
        .padding(4.0)
        .gap(6.0)
        .radius(14.0)
        .border(2.0, edge)
        .hover_border(if on { c.bg_accent } else { c.border_strong })
        .press_scale(0.98)
        .focusable(true)
        .focus_ring(2.0, 2.0, c.border_focus)
        .child(preview)
        .child(
            text(theme.name())
                .key("name")
                .font(p.strong())
                .color(ink)
                .px(6.0)
                .pb(4.0),
        )
        .on_press(move |ui: &mut Ui| {
            ui.update(|settings| settings.theme = theme);
        })
}

fn accents(ui: &Ui, p: Paint) -> El {
    let theme = ui.settings.theme;
    row()
        .key("accent-choice")
        .role("radiogroup")
        .label("Accent color")
        .gap(6.0)
        .children(Accent::ALL.map(|accent| {
            let c = &p.k.c;
            let on = ui.settings.accent == accent;
            let own = &kit_of(theme, accent, p.k.dark).c;
            let mut dot = el()
                .key("dot")
                .center()
                .size(20.0, 20.0)
                .radius(10.0)
                .fill(own.bg_accent);
            if accent == Accent::Theme {
                // An iris: the theme's two colors.
                dot = dot.child(el().size(8.0, 8.0).radius(4.0).fill(own.bg_contrast));
            }
            el().key(format!("accent-{}", accent.name()))
                .role("radio")
                .label(accent.name())
                .checked(on)
                .center()
                .size(28.0, 28.0)
                .radius(14.0)
                .border(2.0, if on { c.text_base } else { c.layer_01 })
                .hover_border(if on { c.text_base } else { c.border_strong })
                .press_scale(0.9)
                .focusable(true)
                .focus_ring(2.0, 1.0, c.border_focus)
                .child(dot)
                .on_press(move |ui: &mut Ui| {
                    ui.update(|settings| settings.accent = accent);
                })
        }))
}
