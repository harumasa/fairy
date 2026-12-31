//! Shipped highlights. The feed follows the Labs registry: the newest eight
//! labs this build offers, each with its own date, copy, and card icon, then
//! the hand-written Sounds note. Highlighting a lab is independent of whether
//! the person has switched it on.
use super::*;
use crate::calendar::date::{LocalDate, local_date};
use crate::desktop::i18n::tr_named;
use crate::labs::Feature;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
enum Highlight {
    Lab(Feature),
    Sounds,
}

impl Highlight {
    fn open(self, ui: &mut Ui, tx: &mut Tx) {
        match self {
            Self::Lab(feature) => labs::reveal(
                ui,
                &labs::LabsLink {
                    lab: Some(feature.name().into()),
                    ..Default::default()
                },
                tx,
            ),
            Self::Sounds => {
                ui.select_pane(Pane::General, tx);
                sound_sets::open(ui);
            }
        }
    }

    fn row(self, p: Paint, symbol: &'static rune::Icon) -> (u32, El) {
        let (day, id, title, summary, button, label) = match self {
            Self::Lab(f) => (
                f.added(),
                f.name(),
                tr(f.title()),
                tr(f.summary()),
                format!("open-lab-{}", f.name()),
                tr("Labs"),
            ),
            Self::Sounds => (
                20261029,
                "sounds",
                tr("Sounds"),
                tr("Preview the tones Hex plays when you dictate."),
                "open-sounds".to_owned(),
                tr("Sounds"),
            ),
        };
        let link = lists::row_button(
            p,
            &button,
            label,
            controls::ButtonKind::Secondary,
            move |ui, tx| self.open(ui, tx),
        );
        (
            day,
            controls::icon_row(
                p,
                &format!("highlight-{id}"),
                symbol,
                title,
                Some(summary),
                link,
            ),
        )
    }
}

/// What's new lists no more than this many labs.
const NEWEST_LABS: usize = 8;
/// The day a fixture's feed dates from when this build offers no lab at all.
const FIXTURE_DAY: u32 = 20261115;

pub(super) fn feed(ui: &Ui, p: Paint) -> El {
    if crate::fairy::LOOK {
        return fairy_feed(p);
    }
    // Newest first, then the registry's own order, as Labs lists its newest.
    let mut labs = labs::offered_labs(ui);
    labs.sort_by_key(|(feature, _)| {
        std::cmp::Reverse((
            feature.added(),
            Feature::ALL
                .iter()
                .position(|known| known == feature)
                .unwrap_or(0),
        ))
    });
    labs.truncate(NEWEST_LABS);
    let today = if ui.is_fixture() {
        Some(LocalDate::from_ymd(
            labs.first()
                .map_or(FIXTURE_DAY, |(feature, _)| feature.added()),
        ))
    } else {
        local_date(crate::history::now_ms() as i64)
    };
    let highlights = labs
        .into_iter()
        .map(|(feature, icon)| (Highlight::Lab(feature), icon))
        .chain([(Highlight::Sounds, &icons::VOLUME)])
        .map(|(entry, symbol)| entry.row(p, symbol));
    let feed = controls::page(p, "whats-new-feed").children(sections(p, today, highlights));
    super::settings_body(p, "whats-new-scroll", feed)
}

/// Where a Fairy highlight's button leads.
#[derive(Clone, Copy)]
enum Goes {
    To(Pane),
    Web(&'static str),
}

type News = (
    &'static rune::Icon,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Goes,
);

/// Fairy's own releases, newest first. English only, like the Commands page.
const RELEASES: [(&str, &str, &[News]); 3] = [
    (
        "1-0-2",
        "Fairy 1.0.2",
        &[(
            &icons::GAMEPAD,
            "discord-eyes",
            "Her eye moves on Discord",
            "She looks around and blinks on your profile, in your theme's colors, and Jinni, Youkai \
             and Ghost go by their own names.",
            "General",
            Goes::To(Pane::General),
        )],
    ),
    (
        "1-0-1",
        "Fairy 1.0.1",
        &[
            (
                &icons::GAMEPAD,
                "discord",
                "Using Fairy, on Discord",
                "Your profile shows her while she is open, in the theme you chose. Never what you say. \
             Turn it off with Show on Discord, under Application.",
                "General",
                Goes::To(Pane::General),
            ),
            (
                &icons::HALF,
                "ghost",
                "Ghost, as she really looks",
                "Her theme and her eye are redrawn from her official picture.",
                "Themes",
                Goes::To(Pane::General),
            ),
        ],
    ),
    (
        "1-0-0",
        "Fairy 1.0",
        &[
            (
                &icons::TERMINAL,
                "commands",
                "She does what you say",
                "Open and close apps, search the web, play music, take a note. Hold the same key you \
             dictate with.",
                "Commands",
                Goes::To(Pane::Commands),
            ),
            (
                &icons::PEN,
                "phrases",
                "Teach her your own words",
                "If she gets a command wrong, tell her what you say and what she should do.",
                "Your phrases",
                Goes::To(Pane::Commands),
            ),
            (
                &icons::SPARKLES,
                "keys",
                "Four AIs, eight themes",
                "Fairy, Jinni, Youkai and Ghost each have their own colors and their own eye, and it \
             follows your pointer.",
                "Themes",
                Goes::To(Pane::General),
            ),
            (
                &icons::GLOBE,
                "platforms",
                "Mac, Windows and Linux",
                "New versions install themselves and are ready the next time she starts.",
                "Releases",
                Goes::Web(concat!(crate::fairy::home!(), "/releases")),
            ),
        ],
    ),
];

const CREDITS: [News; 2] = [
    (
        &icons::BOX_TOOL,
        "hex",
        "Hex is her foundation",
        "Dictation, models, meetings and screen recording come from Hex, the open-source app by \
         Anomaly that Fairy is built on.",
        "Hex",
        Goes::Web("https://github.com/anomalyco/hex"),
    ),
    (
        &icons::TAG,
        "hoyoverse",
        "Zenless Zone Zero belongs to HoYoverse",
        "So do its characters, names, logos, art and sounds. Fairy is a free fan project. \
         HoYoverse did not make or approve it.",
        "Official site",
        Goes::Web("https://zenless.hoyoverse.com"),
    ),
];

fn fairy_feed(p: Paint) -> El {
    let rows = |news: &'static [News]| {
        Vec::from_iter(news.iter().map(|&(icon, key, title, about, label, goes)| {
            let button = lists::row_button(
                p,
                &format!("open-{key}"),
                label,
                controls::ButtonKind::Secondary,
                move |ui: &mut Ui, tx: &mut Tx| match goes {
                    Goes::To(pane) => ui.select_pane(pane, tx),
                    Goes::Web(url) => {
                        if ui.live()
                            && let Err(error) = crate::desktop::opencode_catalog::open_url(url)
                        {
                            ui.error = Some(format!("{error:#}"));
                        }
                    }
                },
            );
            controls::icon_row(p, &format!("news-{key}"), icon, title, Some(about), button)
        }))
    };
    let feed = controls::page(p, "whats-new-feed")
        .children(
            RELEASES
                .iter()
                .map(|(key, title, news)| controls::section(p, key, title, rows(news))),
        )
        .child(controls::section(p, "credits", "Credits", rows(&CREDITS)));
    super::settings_body(p, "whats-new-scroll", feed)
}

fn sections(
    p: Paint,
    today: Option<LocalDate>,
    rows: impl IntoIterator<Item = (u32, El)>,
) -> impl Iterator<Item = El> {
    let mut days = BTreeMap::<_, Vec<_>>::new();
    for (day, row) in rows {
        days.entry(day).or_default().push(row);
    }
    days.into_iter().rev().map(move |(day, rows)| {
        controls::section(
            p,
            &format!("day-{day}"),
            &heading(LocalDate::from_ymd(day), today),
            rows,
        )
    })
}

fn heading(date: LocalDate, today: Option<LocalDate>) -> String {
    match today.map(|today| today.days() - date.days()) {
        Some(0) => return tr("Today").into(),
        Some(1) => return tr("Yesterday").into(),
        Some(days @ 2..=6) => return tr_fill("{} days ago", &days.to_string()),
        _ => (),
    }
    let months = tr("Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec");
    let month = months
        .split_whitespace()
        .nth((date.month - 1) as usize)
        .unwrap_or("");
    let fields = [
        ("month", month),
        ("day", &date.day.to_string()),
        ("year", &date.year.to_string()),
    ];
    if today.is_some_and(|today| today.year == date.year) {
        tr_named("{month} {day}", &fields)
    } else {
        tr_named("{month} {day}, {year}", &fields)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_count_local_days_not_hours() {
        // Just after a 23-hour day and late in a 25-hour day in US Pacific
        // time. Interpret the wall times in the test process's own zone.
        for (now, entry, label) in [
            ("2026-03-09T00:01", 20260308, "Yesterday"),
            ("2026-11-01T23:59", 20261031, "Yesterday"),
            ("2027-01-01", 20270101, "Today"),
            ("2027-01-01", 20261231, "Yesterday"),
            ("2024-03-01", 20240228, "2 days ago"),
            ("2026-11-04", 20261029, "6 days ago"),
            ("2026-11-05", 20261029, "Oct 29"),
            ("2027-01-01", 20261029, "Oct 29, 2026"),
        ] {
            let instant = crate::meeting::query::parse_time(now, 0, false).unwrap();
            assert_eq!(
                heading(LocalDate::from_ymd(entry), local_date(instant as i64)),
                label
            );
        }
    }

    #[test]
    fn entries_on_one_day_share_a_section() {
        let rows = [
            (20261101, rune::el()),
            (20261029, rune::el()),
            (20261101, rune::el()),
        ];
        assert_eq!(sections(Paint::new(true, 1.0), None, rows).count(), 2);
    }
}
