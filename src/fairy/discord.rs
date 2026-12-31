//! "Using Fairy", or the Key of her theme, on the user's Discord profile while
//! she is open. It talks to the Discord app on this computer, over its local
//! socket, and says only that she is open, since when, and in which theme.

use std::io::{self, Read, Write};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::Theme;

/// Fairy's application at discord.com/developers. It is public, not a secret.
const APPLICATION: &str = "1588065385616249016";
/// How long a line stays, and how soon she notices that Discord was opened.
const TURN: Duration = Duration::from_secs(30);
const SITE: &str = "https://fairy-ai.pages.dev";
/// What she can do, in turn. Never what the user is doing.
const LINES: [&str; 6] = [
    "Talking instead of typing",
    "Say \u{201c}open Spotify\u{201d} and it opens",
    "Speech to text, fully offline",
    "Searches the web when asked nicely",
    "Takes notes without a keyboard",
    "Listens only while you hold the key",
];

const HELLO: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
const PING: u32 = 3;
const PONG: u32 = 4;

/// The theme to show her in, or `None` to show nothing.
static SHOWN: Mutex<Option<Theme>> = Mutex::new(None);
static CHANGED: Condvar = Condvar::new();

fn shown() -> MutexGuard<'static, Option<Theme>> {
    SHOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Follows the setting. Commands load settings too, but only the app `start`s.
pub fn show(theme: Option<Theme>) {
    let mut shown = shown();
    if *shown != theme {
        *shown = theme;
        CHANGED.notify_all();
    }
}

/// Discord takes the activity down when the socket closes, so quitting needs
/// nothing.
pub fn start() {
    if let Err(error) = std::thread::Builder::new()
        .name("discord".into())
        .spawn(keep_shown)
    {
        tracing::warn!(%error, "Discord won't show Fairy");
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn keep_shown() {
    let since = now();
    // The socket and its place among them.
    let mut discord: Option<(usize, _)> = None;
    let mut wanted = shown();
    loop {
        let Some(theme) = *wanted else {
            discord = None;
            wanted = CHANGED.wait(wanted).unwrap_or_else(PoisonError::into_inner);
            continue;
        };
        drop(wanted);
        // Discord opens a socket for each account signed in, the one on screen
        // first. A slow first one is waited for: the next is someone else.
        let passed_over = discord.as_ref().is_some_and(|(place, _)| {
            *place > 0 && sockets().next().is_some_and(|(first, _)| first < *place)
        });
        let activity = activity(theme, since, now());
        // Sending one is also how she finds out that Discord has quit.
        if passed_over
            || discord
                .as_mut()
                .is_none_or(|(_, socket)| set_activity(socket, &activity).is_err())
        {
            drop(discord.take());
            discord = sockets().next().and_then(|(place, mut socket)| {
                greet(&mut socket)
                    .and_then(|()| set_activity(&mut socket, &activity))
                    .inspect_err(|error| tracing::debug!(%error, "Discord refused"))
                    .ok()?;
                Some((place, socket))
            });
        }
        wanted = shown();
        // Another theme chosen meanwhile is sent right away.
        if *wanted == Some(theme) {
            wanted = CHANGED
                .wait_timeout(wanted, TURN)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

#[cfg(unix)]
fn sockets() -> impl Iterator<Item = (usize, std::os::unix::net::UnixStream)> {
    let folder = std::env::var_os("XDG_RUNTIME_DIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    // Discord itself, then its Flatpak and Snap.
    ["", "app/com.discordapp.Discord", "snap.discord"]
        .into_iter()
        .flat_map(move |inner| {
            let folder = folder.join(inner);
            (0..10).map(move |n| folder.join(format!("discord-ipc-{n}")))
        })
        .enumerate()
        .filter_map(|(place, path)| {
            let socket = std::os::unix::net::UnixStream::connect(path).ok()?;
            let patience = Some(Duration::from_secs(15));
            socket.set_read_timeout(patience).ok()?;
            socket.set_write_timeout(patience).ok()?;
            Some((place, socket))
        })
}

// shortcut: a pipe opened as a file has no timeout, so a frozen Discord holds
// this thread until it quits; use overlapped reads if that ever shows.
#[cfg(windows)]
fn sockets() -> impl Iterator<Item = (usize, std::fs::File)> {
    (0..10).filter_map(|n| {
        let pipe = std::fs::File::options()
            .read(true)
            .write(true)
            .open(format!(r"\\.\pipe\discord-ipc-{n}"));
        Some((n, pipe.ok()?))
    })
}

fn greet(discord: &mut (impl Read + Write)) -> io::Result<()> {
    send(discord, HELLO, &json!({ "v": 1, "client_id": APPLICATION }))?;
    answer(discord)
}

/// The line follows the clock, so a new theme doesn't skip one.
fn activity(theme: Theme, since: u64, now: u64) -> Value {
    let turn = now.saturating_sub(since) / TURN.as_secs();
    // The city's themes keep Fairy herself, as her screen does.
    let who = match theme {
        Theme::Jinni | Theme::Youkai | Theme::Ghost => theme,
        _ => Theme::Fairy,
    };
    let picture = json!(theme);
    let picture = picture.as_str().unwrap_or("fairy");
    json!({
        "name": format!("Using {}", who.name()),
        "details": LINES[turn as usize % LINES.len()],
        // Discord hides the buttons from the user, so the lines are links too.
        "details_url": SITE,
        "state_url": super::HOME,
        "state": "Voice typing and commands",
        "timestamps": { "start": since },
        // Drawn by docs/fairy/discord.py. Discord plays a picture only from the web.
        "assets": {
            "large_image": format!("{SITE}/discord/{picture}.gif"),
            "large_text": format!("{} theme", theme.name()),
            "large_url": SITE,
        },
        "buttons": [
            { "label": "Get Fairy", "url": SITE },
            { "label": "Star on GitHub", "url": super::HOME },
        ],
    })
}

fn set_activity(discord: &mut (impl Read + Write), activity: &Value) -> io::Result<()> {
    send(
        discord,
        FRAME,
        &json!({
            "cmd": "SET_ACTIVITY",
            "nonce": "fairy",
            "args": { "pid": std::process::id(), "activity": activity },
        }),
    )?;
    answer(discord)
}

fn send(discord: &mut impl Write, kind: u32, body: &Value) -> io::Result<()> {
    let body = body.to_string();
    let mut frame = Vec::with_capacity(body.len() + 8);
    frame.extend(kind.to_le_bytes());
    frame.extend((body.len() as u32).to_le_bytes());
    frame.extend(body.as_bytes());
    // In one write: a Windows pipe hands over messages, not a stream.
    discord.write_all(&frame)
}

fn answer(discord: &mut (impl Read + Write)) -> io::Result<()> {
    loop {
        let mut head = [0; 8];
        discord.read_exact(&mut head)?;
        let [a, b, c, d, length @ ..] = head;
        let length = u32::from_le_bytes(length);
        if length > 1 << 20 {
            return Err(io::Error::other("an answer too long to be Discord's"));
        }
        let mut body = vec![0; length as usize];
        discord.read_exact(&mut body)?;
        let body: Value = serde_json::from_slice(&body)?;
        match u32::from_le_bytes([a, b, c, d]) {
            PING => send(discord, PONG, &body)?,
            FRAME if body["evt"] != "ERROR" => return Ok(()),
            FRAME | CLOSE => return Err(io::Error::other(body.to_string())),
            _ => {}
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;

    #[test]
    fn the_lines_take_turns_and_every_theme_has_a_picture() {
        let line = |now| activity(Theme::Fairy, 100, now)["details"].clone();
        assert_eq!(line(129), LINES[0]);
        assert_eq!(line(130), LINES[1]);
        assert_eq!(line(100 + 30 * LINES.len() as u64), LINES[0]);
        assert_eq!(line(0), LINES[0]);
        assert_eq!(activity(Theme::Ghost, 0, 0)["name"], "Using Ghost");
        for theme in Theme::ALL {
            let shown = activity(theme, 0, 0);
            let picture = shown["assets"]["large_image"].as_str().unwrap();
            let file = format!("docs/fairy/discord/{}", picture.rsplit('/').next().unwrap());
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            assert!(root.join(&file).exists(), "{file}");
        }
    }

    #[test]
    fn a_ping_is_answered_and_a_refusal_is_an_error() {
        let shown = activity(Theme::SixthStreet, 7, 7);
        let (mut fairy, mut discord) = UnixStream::pair().unwrap();
        send(&mut discord, PING, &json!({ "n": 1 })).unwrap();
        send(&mut discord, FRAME, &json!({ "evt": null })).unwrap();
        set_activity(&mut fairy, &shown).unwrap();

        let mut read = || {
            let mut head = [0; 8];
            discord.read_exact(&mut head).unwrap();
            let length = u32::from_le_bytes(head[4..].try_into().unwrap());
            let mut body = vec![0; length as usize];
            discord.read_exact(&mut body).unwrap();
            let body: Value = serde_json::from_slice(&body).unwrap();
            (u32::from(head[0]), body)
        };
        let (kind, asked) = read();
        assert_eq!((kind, &asked["cmd"]), (FRAME, &json!("SET_ACTIVITY")));
        assert_eq!(asked["args"]["activity"], shown);
        assert_eq!(shown["name"], "Using Fairy");
        assert_eq!(read(), (PONG, json!({ "n": 1 })));

        send(&mut discord, FRAME, &json!({ "evt": "ERROR" })).unwrap();
        assert!(set_activity(&mut fairy, &shown).is_err());
        send(&mut discord, CLOSE, &json!({ "code": 4000 })).unwrap();
        assert!(greet(&mut fairy).is_err());
        drop(discord);
        assert!(set_activity(&mut fairy, &shown).is_err());
    }
}
