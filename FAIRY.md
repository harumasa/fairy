# Fairy

A fork of [Hex](https://github.com/anomalyco/hex) 3.9.1 (MIT), for people who work on
her. She does everything Hex does, and carries out a dictation that is a command.

| Different from Hex | Where |
| --- | --- |
| Voice commands: apps, websites, searches, projects, notes | `src/fairy/`, `src/rune_ui/commands.rs`, the hooks in `src/parakeet.rs` (Mac) and `src/{linux,windows}/dictation/output.rs` |
| Opening and closing apps on each system | `src/fairy/hands/`, `close_windows` in `src/linux/context.rs` |
| The line under the pill that says what was done | `show_done` in `src/rune_ui/live_text.rs` |
| Shows on Discord that she is open: on by default, off with Show on Discord on the General page | `src/fairy/discord.rs`, `discord_row` in `src/rune_ui/general/look.rs`, pictures from `docs/fairy/discord.py` |
| Her name in place of Hex's in every text | `src/fairy/name.rs`, used by `src/desktop/i18n.rs` |
| Eight themes, light and dark, and accent colors, on the General page | `src/fairy/theme.rs`, `src/rune_ui/general/look.rs`, `palette` in `src/rune_hud/dot_scope/scope.rs` |
| The four "Keys" on her screen: Fairy, Jinni, Youkai and Ghost | `FACES` in `src/rune_ui/controls/eridu.rs`, `assets/fairy/keys.py` |
| The New Eridu look: her screen, panels, discs, tape, dots, sheets, switches, checkboxes, buttons | `src/rune_ui/controls/eridu.rs`, called from `controls.rs`, `controls/`, `sidebar.rs` and the first-run screens |
| Her eye follows the pointer while her window is in front, and what you press clicks | `drive` and `watch` in `eridu.rs`, `src/feedback/clicks.rs` |
| The "New Eridu" sounds and the clicks, cut from the game by `uv run --script scripts/sounds/fairy.py` | `resources/audio/sounds/eridu/`, `resources/audio/sounds/fairy/` |
| Idles on less power: the model lets go of the GPU sooner, the key listener and the front-app watch wake less often | `main` in `src/main.rs`, `listener_wait` in `src/recognition.rs`, `src/dictation/context.rs` |
| Clears a dead Device Control entry when Allow is pressed | `NativeHost::send` in `src/rune_ui/macos_host.rs` |
| Own app id, folders, `fairy://` links and `fairy` command | `app.fairy.Fairy`, `~/Library/Application Support/fairy`, `~/.config/fairy` |
| Takes over Hex's settings and models on the first start | `import_hex` in `src/fairy/commands.rs` |
| Leaves the shortcuts alone while Hex is open too | `src/recognition/capture_actions.rs`, `src/rune_ui/commands.rs` |
| Builds without Xcode | `build.rs`, `src/apple_intelligence.swift`, `scripts/build-fairy.sh` |
| Updates from her own GitHub releases, signed with her own key, stable only | `src/updater/`, `packaging/fairy-release.pub`, `app/fairy-requirement.txt` |
| Her own first run | `onboarding_kit/scenes/fairy.scene`, `ERIDU` in `game/lines.rs`, `things_to_say` in `landing.rs` |
| Her own What's new and credits | `fairy_feed` in `src/rune_ui/whats_new.rs`: add a section for each release |
| Her own names on Windows and Linux, so she never touches an installed Hex | `app.fairy.Fairy`, `fairy.exe`, `fairy.service`, `packaging/` |
| Hex's GitHub workflows are set aside | `.github/hex/`, hers is `.github/workflows/build.yml` |

The package, the environment variables (`HEX_…`) and most file names keep Hex's names, so
merging a new Hex stays easy. Hex's documents in `docs/` describe Hex.

Every change to the look sits behind `fairy::LOOK`, which is off in tests, so Hex's own
picture and layout tests go on testing Hex. The speaking pill keeps Hex's
motion; each strand has its own theme color, crossings shine white, and a syllable
sends a ripple through the unlit dots (`ripple` in `scope.rs`, `second` in the shader). To draw it through its real shader:

    HEX_HUD_THEME=youkai HEX_HUD_FRAMES=<folder> cargo test --locked --bin hex rune_hud_frames -- --ignored

## Build

The [README](README.md#build-it-yourself) has the steps for each system. A build from a
checkout never updates itself (`HEX_LOCAL_BUILD` in `.cargo/config.toml`).

On a Mac, `scripts/build-fairy.sh` signs with a certificate it makes the first time
(`scripts/fairy-identity.sh`), kept in its own keychain, `fairy-signing`. macOS ties the
microphone and Device Control permissions to that certificate, so a new one means
allowing both again.

Quit Hex to use her: both listen for the same key, and she waits while Hex is open.

## Release

1. Set the version in `Cargo.toml` and `Cargo.lock`, add it to `RELEASES` in
   `src/rune_ui/whats_new.rs`, and commit.
2. Push the commit and its tag: `git tag v1.0.0 && git push origin HEAD v1.0.0`. GitHub builds
   Windows and Linux into a draft release.
3. When that is done, run `scripts/release.sh` on the Mac with the keys. It adds the Mac
   app, the signatures and `stable.json`, and publishes. Installed copies update from then on.

`scripts/release.sh --dry-run` does step 3 without GitHub, from the files in `dist/release`.
`FAIRY_RELEASE_DIR=dist/release` then lets the ignored test `a_release_is_an_update_this_app_takes`
check the result.

Two secrets make this possible, both only in the keychains of that Mac. Keep a copy of each
in a password manager: without them, installed copies can never be updated again.

- The Mac certificate: `~/Library/Keychains/fairy-signing.keychain-db`, whose password is the
  login keychain's item `app.fairy.signing`.
- The Windows and Linux key: `scripts/fairy-release-key.sh` prints it.

## Take over a new Hex

    git fetch upstream --tags
    git switch hex-history            # only on the maintainer's Mac: it holds Hex's commits
    git restore --source main --staged --worktree . && git commit -m "Fairy as released"
    git merge v<version>
    git switch main
    git restore --source hex-history --staged --worktree . && git commit

`main` starts fresh at Fairy 1.0.0 and never contains Hex's commits: never push `hex-history`.

The files in the table are where conflicts can happen. `cargo test --locked` tells
whether everything still works.

## Credits

The typeface is Gabarito, under the SIL Open Font License in
`assets/fairy/Gabarito-OFL.txt`. The eye, the screen and the alarm mark in
`assets/fairy/` are cut from official Zenless Zone Zero art, and so is Youkai's eye.
The game shows Jinni and Ghost only as people, so their eyes are drawn in
`assets/fairy/keys.py`: Jinni's from the star, gem and keyhole she wears, Ghost's from
her official picture: her winged mark, its slit, her halo and her screens' plum.

The sounds in `scripts/sounds/zenless/` and those cut from them are recordings of the
game, uploaded by players (addresses in `scripts/sounds/fairy.py`). HoYoverse owns them, as
[NOTICE](NOTICE) says.

Hex is by Anomaly and its contributors, under the MIT license in `LICENSE`. Fairy is
a character of Zenless Zone Zero. Her name and picture belong to HoYoverse; this is a
fan project, not made or approved by them, and may not be sold.

## The GitHub page

`uv run --script docs/fairy/art.py` draws the README's pictures. The repository's settings, once it exists:

```sh
gh repo edit harumasa/fairy \
  --description "Local voice dictation and voice commands for Mac, Windows and Linux, in a Zenless Zone Zero look" \
  --add-topic dictation,linux,local-first,macos,mcp,meeting-transcription,offline,open-source,parakeet,rust,speech-recognition,speech-to-text,voice-control,voice-dictation,whisper,voice-commands,windows,zenless-zone-zero,zzz,hoyoverse
```

Upload `docs/fairy/social.png` by hand under Settings, Social preview. GitHub has no command for it.
