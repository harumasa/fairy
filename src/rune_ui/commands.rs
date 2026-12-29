//! Fairy's Commands page: the switch, a line that shows what a sentence would
//! do, and the websites, searches, projects and notes a command can name.
//! shortcut: these words are English only, like the commands themselves; put
//! them through `tr` once `fairy::understand` speaks another language.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use rune::{El, TextEdit, col, edit_access, el, row, text};
use rune_kit::{ControlSize, TextInput};

use super::controls::{
    self, ButtonKind, DESCRIPTION, METRICS, Paint, button, card_surface, icon_row, icon_toggle_row,
    note, page, quiet_button, section_with,
};
use super::lists::remove_button;
use super::{DRAFT_DELAY, Ui, icons};
use crate::desktop::file_dialog::{Dialog, Pending, Target, open as open_dialog};
use crate::desktop::i18n::tr;
use crate::fairy::{
    Commands, World, hex_is_running, quit_hex, routine, sentence, understand, world,
};

/// How often the page looks again at the apps, the folders and the file,
/// which an agent or an editor may have changed.
const LOOK_AGAIN: Duration = Duration::from_secs(5);
const NAME_WIDTH: f32 = 170.0;
const ROW_HEIGHT: f32 = 40.0;

/// A browser this system comes with, for the examples.
#[cfg(target_os = "macos")]
macro_rules! browser {
    () => {
        "Safari"
    };
}
#[cfg(target_os = "windows")]
macro_rules! browser {
    () => {
        "Microsoft Edge"
    };
}
#[cfg(target_os = "linux")]
macro_rules! browser {
    () => {
        "Firefox"
    };
}

/// Something to say, and what it shows off.
const EXAMPLES: [(&rune::Icon, &str, &str); 6] = [
    (
        &icons::PANEL,
        concat!("Open Terminal and ", browser!()),
        "Apps, as many as you name",
    ),
    (
        &icons::POWER,
        concat!("Close everything except ", browser!()),
        "Asks each app to quit, so unsaved work is safe",
    ),
    (
        &icons::GLOBE,
        concat!("Open YouTube in ", browser!()),
        "Your websites, in the browser you name",
    ),
    (
        super::list_detail::SEARCH_ICON,
        "Search YouTube for Fairy",
        "Your searches, or Google when you name none",
    ),
    (
        &icons::FOLDER,
        "Open website in Terminal",
        "Your projects, in the app you name",
    ),
    (
        &icons::PLAIN_BOOK,
        "Take a note to water the plants",
        "One line, with the time, in your notes file",
    ),
];

/// The lists of two halves: a name and an address, or a phrase and commands.
#[derive(Clone, Copy, PartialEq)]
enum List {
    Phrases,
    Sites,
    Searches,
}

/// A name and its address. The identity stays with the row while others go.
struct Link {
    id: u64,
    list: List,
    name: TextEdit,
    address: TextEdit,
}

#[derive(Default)]
pub(super) struct CommandsPane {
    /// What the file holds, as far as this page knows.
    saved: Commands,
    on: bool,
    projects: Vec<String>,
    links: Vec<Link>,
    notes: TextEdit,
    trial: TextEdit,
    world: World,
    next_id: u64,
    /// What an edit for a row that is gone lands in; never saved.
    detached: TextEdit,
    unsaved_since: Option<Instant>,
    looked_at: Option<Instant>,
    folder: Option<Pending>,
    /// Hex is open too, so Fairy leaves the dictation key to it.
    hex: bool,
    /// Why the file can't be read or written. The page leaves it alone then.
    broken: Option<String>,
    error: Option<String>,
}

impl CommandsPane {
    pub(super) fn load() -> Self {
        let mut pane = Self::default();
        pane.look();
        pane
    }

    /// Reads the file and this Mac again. True when the page changes.
    fn look(&mut self) -> bool {
        self.looked_at = Some(Instant::now());
        let changed = match Commands::load() {
            Ok(commands) => {
                let mended = self.broken.take().is_some();
                let first = self.links.is_empty() && self.notes.text.is_empty();
                let changed = commands != self.saved || first;
                if changed {
                    self.show(commands);
                }
                changed || mended
            }
            Err(error) => self.broken.replace(error.clone()) != Some(error),
        };
        self.world = world(&self.saved);
        let hex = std::mem::replace(&mut self.hex, hex_is_running());
        changed || hex != self.hex
    }

    fn show(&mut self, commands: Commands) {
        self.links.clear();
        for (list, pairs) in [
            (List::Phrases, &commands.phrases),
            (List::Sites, &commands.sites),
            (List::Searches, &commands.searches),
        ] {
            for (name, address) in pairs {
                self.push(list, name, address);
            }
        }
        self.on = commands.on;
        self.projects = commands.projects.clone();
        self.notes = TextEdit::new(commands.notes.clone());
        self.saved = commands;
    }

    fn push(&mut self, list: List, name: &str, address: &str) -> &mut Link {
        self.next_id += 1;
        self.links.push(Link {
            id: self.next_id,
            list,
            name: TextEdit::new(name.to_string()),
            address: TextEdit::new(address.to_string()),
        });
        self.links.last_mut().expect("just added")
    }

    fn field(&mut self, id: u64, address: bool) -> &mut TextEdit {
        match self.links.iter_mut().find(|link| link.id == id) {
            Some(link) if address => &mut link.address,
            Some(link) => &mut link.name,
            None => {
                self.detached = TextEdit::default();
                &mut self.detached
            }
        }
    }

    /// The page as it would be saved: rows still missing a half are left out.
    fn drafted(&self) -> Commands {
        let pairs = |list: List| -> BTreeMap<String, String> {
            let rows = self.links.iter().filter(|link| link.list == list);
            rows.filter_map(|link| {
                let name = link.name.text.trim();
                let address = link.address.text.trim();
                let whole = !name.is_empty() && !address.is_empty() && !lacks_words(link);
                let address = match list {
                    List::Phrases => address.to_string(),
                    _ => web(address),
                };
                whole.then(|| (name.to_string(), address))
            })
            .collect()
        };
        let notes = self.notes.text.trim();
        Commands {
            on: self.on,
            notes: if notes.is_empty() {
                self.saved.notes.clone()
            } else {
                notes.to_string()
            },
            projects: self.projects.clone(),
            sites: pairs(List::Sites),
            searches: pairs(List::Searches),
            phrases: pairs(List::Phrases),
        }
    }

    /// Lets go of every field, so none takes the keyboard back later.
    pub(super) fn blur(&mut self) {
        let links = self.links.iter_mut();
        let fields = links.flat_map(|link| [&mut link.name, &mut link.address]);
        for field in fields.chain([&mut self.notes, &mut self.trial]) {
            field.focused = false;
        }
    }

    fn save(&mut self, live: bool) {
        self.unsaved_since = None;
        let drafted = self.drafted();
        if self.broken.is_some() || drafted == self.saved {
            return;
        }
        self.error = if live { drafted.save().err() } else { None };
        if self.error.is_none() {
            self.saved = drafted;
            if live {
                self.world = world(&self.saved);
            }
        }
    }
}

/// An address typed without its beginning is a website's.
fn web(address: &str) -> String {
    if address.contains("://") {
        address.to_string()
    } else {
        format!("https://{address}")
    }
}

/// A search that has nowhere to put the words.
fn lacks_words(link: &Link) -> bool {
    link.list == List::Searches
        && !link.address.text.trim().is_empty()
        && !link.address.text.contains("{}")
}

/// Saves edits once typing pauses, takes the folder dialog's answer, and
/// looks at the file and the Mac again. True when the page changed.
pub(super) fn poll(ui: &mut Ui, now: Instant) -> bool {
    let live = ui.live();
    let shown = ui.pane == super::Pane::Commands && !ui.labs_open && ui.is_on_screen();
    let pane = &mut ui.commands;
    let mut changed = false;
    // A page that never read the file has nothing to say about it.
    if live && pane.looked_at.is_none() {
        return false;
    }
    if let Some(choice) = pane.folder.as_ref().and_then(Pending::poll) {
        pane.folder = None;
        match choice {
            Ok(Some(folder)) => {
                let folder = short(&folder);
                if !pane.projects.contains(&folder) {
                    pane.projects.push(folder);
                }
                pane.save(live);
            }
            Ok(None) => {}
            Err(error) => pane.error = Some(error),
        }
        changed = true;
    }
    if pane.broken.is_none() && pane.drafted() != pane.saved {
        let since = *pane.unsaved_since.get_or_insert(now);
        // Leaving the page saves at once.
        if !shown || now.duration_since(since) >= DRAFT_DELAY {
            pane.save(live);
            changed = true;
        }
    } else {
        pane.unsaved_since = None;
        let due = pane
            .looked_at
            .is_none_or(|at| now.duration_since(at) >= LOOK_AGAIN);
        if live && shown && due && pane.links.iter().all(|link| !half(link)) {
            changed |= pane.look();
        }
    }
    changed
}

/// A row still being filled in, which reading the file again would drop.
fn half(link: &Link) -> bool {
    link.name.text.trim().is_empty() || link.address.text.trim().is_empty() || lacks_words(link)
}

/// A path in the home folder starts with `~`.
fn short(path: &std::path::Path) -> String {
    let home = crate::app_paths::home_dir();
    match home.and_then(|home| path.strip_prefix(home).ok().map(PathBuf::from)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

pub(super) fn pane(ui: &Ui, p: Paint) -> El {
    let pane = &ui.commands;
    let mut content = page(p, "content")
        .children(pane.hex.then(|| hex_is_open(p)))
        .child(hello(pane, p));
    if let Some(broken) = &pane.broken {
        content = content.child(mistake(p, broken));
        return super::settings_body(p, "commands-scroll", content);
    }
    if let Some(error) = &pane.error {
        content = content.child(card_surface(p, "error").child(note("why", error, p.danger())));
    }
    content = content
        .child(examples(p))
        .child(links(pane, p, List::Phrases))
        .child(links(pane, p, List::Sites))
        .child(links(pane, p, List::Searches))
        .child(projects(pane, p))
        .child(notes(pane, p));
    super::settings_body(p, "commands-scroll", content)
}

/// Fairy, the switch, and the line to try things on.
fn hello(pane: &CommandsPane, p: Paint) -> El {
    let words = col()
        .key("words")
        .grow(1.0)
        .min_w(0.0)
        .gap(3.0)
        .child(
            text("Hold your dictation key and tell Fairy what to do")
                .key("title")
                .font(controls::row_title(p))
                .color(p.text())
                .wrap(),
        )
        .child(
            text("When all you say is a command, she does it. Anything else is typed, as always.")
                .key("about")
                .font(DESCRIPTION)
                .color(p.muted())
                .wrap(),
        );
    let lead = row()
        .key("lead")
        .px(controls::row_px(p))
        .py(14.0)
        .gap(14.0)
        .center_y()
        .child(words);
    let switch = icon_toggle_row(
        p,
        "voice-commands",
        &icons::MIC,
        "Voice commands",
        if pane.on {
            "Turn off to have everything you say typed"
        } else {
            "Everything you say is typed"
        },
        pane.on,
        |ui: &mut Ui| {
            ui.commands.on = !ui.commands.on;
            let live = ui.live();
            ui.commands.save(live);
        },
    );
    card_surface(p, "hello").children(controls::stack(
        p,
        vec![lead.into(), switch.into(), attempt(pane, p).into()],
    ))
}

/// Type a sentence, see what it would do. Nothing is carried out.
fn attempt(pane: &CommandsPane, p: Paint) -> El {
    let said = pane.trial.text.trim();
    let (result, ink) = if said.is_empty() {
        ("What it does shows here".to_string(), p.faint())
    } else {
        match understand(said, &pane.world) {
            Some(acts) => (sentence(&acts), p.k.c.text_accent),
            None => ("Typed as you said it".to_string(), p.muted()),
        }
    };
    let half = |key: &str| row().key(key).grow(1.0).flex_basis(220.0).min_w(0.0);
    row()
        .key("try")
        .px(controls::row_px(p))
        .py(8.0)
        .gap(12.0)
        .center_y()
        .flex_wrap()
        .child(
            half("in").child(
                TextInput::new(&pane.trial)
                    .label("Try a command")
                    .placeholder(concat!("Try it here: open ", browser!()))
                    .width(None)
                    .on_edit(|ui: &mut Ui| &mut ui.commands.trial)
                    .build(p.k)
                    .key("trial")
                    .grow(1.0),
            ),
        )
        .child(
            half("out").child(
                text(result)
                    .key("result")
                    .font(p.k.ty.ui_compact)
                    .color(ink)
                    .wrap()
                    .grow(1.0),
            ),
        )
}

fn examples(p: Paint) -> El {
    let rows = EXAMPLES.iter().enumerate().map(|(n, (icon, say, about))| {
        let said = format!("“{say}”");
        icon_row(
            p,
            &format!("example{n}"),
            icon,
            &said,
            Some(about),
            el().key("none"),
        )
    });
    controls::section(p, "examples", "What you can say", rows.collect())
}

fn links(pane: &CommandsPane, p: Paint, list: List) -> El {
    let (key, title, name, address, about) = match list {
        List::Phrases => (
            "phrases",
            "Your phrases",
            "When I say",
            "Do this",
            "For a routine, such as “start work”, or a command she mishears. Put ; between two commands.",
        ),
        List::Sites => (
            "sites",
            "Websites",
            "Name",
            "Address",
            "More names for one website go after a comma, such as how it is misheard.",
        ),
        List::Searches => (
            "searches",
            "Searches",
            "Name",
            "Address with {}",
            "{} is where your words go in the address.",
        ),
    };
    let add = quiet_button(p, "add", "Add", &format!("Add to {title}"), move |ui| {
        ui.commands.push(list, "", "").name.focused = true;
    });
    let mut rows: Vec<El> = Vec::new();
    for link in pane.links.iter().filter(|link| link.list == list) {
        let id = link.id;
        let field = |edit, label: &str, address: bool| {
            TextInput::new(edit)
                .label(label)
                .placeholder(label)
                .on_edit(edit_access(move |ui: &mut Ui| {
                    ui.commands.field(id, address)
                }))
        };
        rows.push(
            row()
                .key(format!("link{id}"))
                .h(ROW_HEIGHT)
                .px(METRICS.row_px)
                .gap(8.0)
                .center_y()
                .child(
                    field(&link.name, name, false)
                        .width(Some(NAME_WIDTH))
                        .build(p.k)
                        .key("name")
                        .shrink()
                        .min_w(110.0),
                )
                .child(
                    field(&link.address, address, true)
                        .width(None)
                        .build(p.k)
                        .key("address")
                        .grow(1.0)
                        .shrink(),
                )
                .child(remove_button(
                    p,
                    ControlSize::Regular,
                    move |ui: &mut Ui| {
                        ui.commands.links.retain(|link| link.id != id);
                        let live = ui.live();
                        ui.commands.save(live);
                    },
                )),
        );
    }
    let lacking = pane
        .links
        .iter()
        .any(|link| link.list == list && lacks_words(link));
    let ink = if lacking { p.danger() } else { p.muted() };
    // A phrase that means nothing would only be typed, so it says so here.
    let unknown = pane.links.iter().filter(|link| {
        let does = link.address.text.trim();
        link.list == List::Phrases
            && list == List::Phrases
            && !does.is_empty()
            && routine(does, &pane.world).is_none()
    });
    rows.extend(unknown.map(|link| {
        let why = format!(
            "“{}” isn’t a command she knows, so nothing would happen.",
            link.address.text.trim()
        );
        note(&format!("unknown{}", link.id), &why, p.danger())
    }));
    rows.push(note("about", about, ink));
    section_with(p, key, title, add, rows)
}

fn projects(pane: &CommandsPane, p: Paint) -> El {
    let add = quiet_button(p, "add", "Add", "Add a project folder", |ui: &mut Ui| {
        if ui.commands.folder.is_some() || !ui.live() {
            return;
        }
        let waker = ui.modes.waker.clone();
        let dialog = Dialog {
            title: "Choose a folder of projects, or one project".into(),
            target: Target::Folder,
            directory: crate::app_paths::home_dir(),
        };
        ui.commands.folder = Some(open_dialog(dialog, move || {
            if let Some(waker) = &waker {
                waker();
            }
        }));
    });
    let mut rows: Vec<El> = pane
        .projects
        .iter()
        .map(|folder| {
            let gone = folder.clone();
            let remove = remove_button(p, ControlSize::Regular, move |ui: &mut Ui| {
                ui.commands.projects.retain(|folder| *folder != gone);
                let live = ui.live();
                ui.commands.save(live);
            });
            icon_row(p, folder, &icons::FOLDER, folder, None, remove)
        })
        .collect();
    rows.push(note(
        "about",
        "Every folder inside can be opened by its name. A folder with a Git project is one project.",
        p.muted(),
    ));
    section_with(p, "projects", "Projects", add, rows)
}

fn notes(pane: &CommandsPane, p: Paint) -> El {
    let file = TextInput::new(&pane.notes)
        .label("Notes file")
        .width(Some(300.0))
        .on_edit(|ui: &mut Ui| &mut ui.commands.notes)
        .build(p.k)
        .key("file");
    controls::section(
        p,
        "notes",
        "Notes",
        vec![icon_row(
            p,
            "notes-file",
            &icons::PLAIN_BOOK,
            "Notes file",
            Some("Made on the first note, such as one in your Obsidian vault"),
            file,
        )],
    )
}

fn hex_is_open(p: Paint) -> El {
    let quit = button(
        p,
        "quit-hex",
        "Quit Hex",
        ButtonKind::Secondary,
        |ui: &mut Ui, _| {
            // The page looks again soon, should Hex stay open.
            ui.commands.hex = false;
            if ui.live() {
                quit_hex();
            }
        },
    );
    controls::card(
        p,
        "hex",
        vec![controls::setting_row(
            p,
            "hex-is-open",
            "Hex is open too",
            Some("Both answer the same key, so Fairy waits until Hex is closed"),
            quit,
        )],
    )
}

/// The file has a mistake, so it is left as it is until it is mended.
fn mistake(p: Paint, why: &str) -> El {
    let open = button(
        p,
        "open-file",
        tr("Open file"),
        ButtonKind::Secondary,
        |ui: &mut Ui, _| {
            if ui.live()
                && let Err(error) = Commands::reveal()
            {
                ui.commands.error = Some(error);
            }
        },
    );
    controls::card(
        p,
        "mistake",
        vec![controls::setting_row(
            p,
            "commands-file",
            "Commands are off until this is fixed",
            Some(why),
            open,
        )],
    )
}

/// The page with the names a new Fairy knows, and nothing read from disk.
pub(super) fn fixture(ui: &mut Ui) {
    *ui = super::scenes::mac_fixture();
    ui.pane = super::Pane::Commands;
    let pane = &mut ui.commands;
    pane.show(Commands::default());
    let app = |name: &str| PathBuf::from(format!("/Applications/{name}.app"));
    pane.world = World {
        apps: [browser!(), "Terminal", "Notes"].map(app).to_vec(),
        folders: vec!["/Projects/website".into()],
        sites: pane.saved.sites.clone(),
        searches: pane.saved.searches.clone(),
        ..World::default()
    };
    pane.push(
        List::Phrases,
        "Start work",
        "open Terminal and Notes; open YouTube",
    );
    pane.saved = pane.drafted();
    pane.world.phrases = pane.saved.phrases.clone();
    pane.trial = TextEdit::new("Open Terminal and YouTube".to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pane() -> CommandsPane {
        let mut ui = Ui::fixture_base();
        fixture(&mut ui);
        ui.commands
    }

    #[test]
    fn every_example_is_a_command() {
        let world = pane().world;
        for (_, say, _) in EXAMPLES {
            assert!(understand(say, &world).is_some(), "{say}");
        }
    }

    #[test]
    fn only_whole_rows_are_saved() {
        let mut pane = pane();
        assert_eq!(pane.drafted(), pane.saved);
        pane.push(List::Sites, "Keddit", "keddit.in");
        pane.push(List::Sites, "Half", " ");
        pane.push(List::Phrases, "Good night", "close everything except Notes");
        pane.push(List::Searches, "Bing", "https://bing.com/search");
        let drafted = pane.drafted();
        assert_eq!(drafted.sites["Keddit"], "https://keddit.in");
        assert_eq!(
            drafted.phrases["Good night"],
            "close everything except Notes"
        );
        assert_eq!(drafted.sites.len(), pane.saved.sites.len() + 1);
        assert_eq!(drafted.searches, pane.saved.searches);
        pane.save(false);
        assert_eq!(pane.saved, drafted);
    }
}
