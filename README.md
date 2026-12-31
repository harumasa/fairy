<h1 align="center"><img src="docs/fairy/hero.svg" width="100%" alt="Fairy: voice dictation and voice commands for Mac, Windows and Linux"></h1>

**Fairy is a free, open-source voice dictation app for Mac, Windows and Linux that also takes
voice commands.** Hold a key and talk. She types what you say into any app, and when it is a
command, such as "open Terminal", she does it. Speech to text runs offline on your computer,
with Parakeet, Whisper and other local models. She looks like the AI from Zenless Zone Zero.

<p align="center">
<a href="https://github.com/harumasa/fairy/releases/latest"><img src="docs/fairy/get-mac.svg" width="32%" alt="Download Fairy for Mac"></a>
<a href="https://github.com/harumasa/fairy/releases/latest"><img src="docs/fairy/get-windows.svg" width="32%" alt="Download Fairy for Windows"></a>
<a href="https://github.com/harumasa/fairy/releases/latest"><img src="docs/fairy/get-linux.svg" width="32%" alt="Download Fairy for Linux"></a>
</p>

## <img src="docs/fairy/icon-talk.svg" width="30" height="30" align="top" alt=""> Voice commands

<p><img src="docs/fairy/demo.svg" width="100%" alt="You say: open Terminal and YouTube. Fairy opens both. You say anything else, and she types it."></p>

| Say | What happens |
| --- | --- |
| "Open Terminal and Safari" | Opens every app you name |
| "Close everything except Safari" | Asks the other apps to quit, so unsaved work is safe |
| "Open YouTube" | Opens a website you gave a name |
| "Search Google for Bangboo" | Searches there |
| "Open website in VS Code" | Opens a project folder in an app |
| "Take a note to buy milk" | Adds a line to your notes file |
| "Start work" | Does whatever you told her it means |

Anything that isn't a command is typed at the cursor, in whatever app you are in.

## <img src="docs/fairy/icon-fix.svg" width="30" height="30" align="top" alt=""> Fix a command yourself

<p><img src="docs/fairy/commands.png" width="100%" alt="Fairy's Commands page, with a box that shows what a sentence would do"></p>

You don't have to wait for a new version when she gets one wrong:

- **She mishears a command.** Under **Commands → Your phrases**, write what you say and what
  she should do.
- **She mishears a name.** Add the wrong spelling after a comma in the name of that website,
  search or phrase.
- **You want a routine.** One phrase can do several things. Put `;` between them.

The box at the top of the page shows what a sentence would do before you say it. Everything is
also in one file, `commands.json`: in `~/Library/Application Support/fairy` on a Mac,
`%APPDATA%\fairy` on Windows and `~/.local/share/fairy` on Linux.

## <img src="docs/fairy/icon-keys.svg" width="30" height="30" align="top" alt=""> Four AIs, eight themes

<p><img src="docs/fairy/keys.svg" width="100%" alt="The four AI themes: Fairy, Jinni, Youkai and Ghost"></p>

Pick who sits in the sidebar. Each has its own colors, light and dark, and an eye that follows your
pointer. Four more themes are named after places in New Eridu: the city itself, Sixth Street,
Lumina Square and Waifei.

<details>
<summary>See the app in all four</summary>
<br>
<p><img src="docs/fairy/themes.png" width="100%" alt="Fairy's settings window in the Fairy, Jinni, Youkai and Ghost themes"></p>
</details>

## <img src="docs/fairy/icon-get.svg" width="30" height="30" align="top" alt=""> Install

Get the file for your computer from the [latest release](https://github.com/harumasa/fairy/releases/latest). On the
first start Fairy downloads a speech model.

**Mac** (Apple silicon, macOS 15 or newer): unzip `fairy-…-macos-arm64.zip` and move Fairy to
Applications. She isn't registered with Apple, so macOS blocks her the first time. Open her
once, then go to **System Settings → Privacy & Security** and press **Open Anyway**.

**Windows** (10 or 11): run `fairy-setup-…-windows-x64.exe`, or `…-arm64.exe` on an ARM PC. The
installer isn't signed with a Microsoft certificate, so SmartScreen warns you. Press **More
info**, then **Run anyway**.

**Linux** (x64 or ARM64, glibc 2.36 or newer):

```sh
curl -fsSL https://github.com/harumasa/fairy/releases/latest/download/install-linux.sh | sh
```

New versions download by themselves and are ready the next time she starts. She only accepts one
signed with her own key. `SHA256SUMS` in every release lets you check a download.

## <img src="docs/fairy/icon-build.svg" width="30" height="30" align="top" alt=""> Build from source

You need [Rust](https://rustup.rs) and Git. Then:

```sh
git clone https://github.com/harumasa/fairy.git
cd fairy
```

**Mac**, with the command line tools (`xcode-select --install`) and CMake (`brew install cmake`):

```sh
scripts/build-fairy.sh
ditto target/app/Fairy.app /Applications/Fairy.app
open /Applications/Fairy.app
```

**Windows**, in PowerShell. The first line installs what is missing:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup-windows.ps1
cargo build --release
.\target\release\hex.exe
```

**Linux**, on Ubuntu 24.04 or newer:

```sh
sudo apt install git curl jq clang cmake ninja-build pkg-config python3 glslc spirv-headers \
  libasound2-dev libssl-dev libgtk-3-dev libxkbcommon-x11-dev libx11-xcb-dev libfontconfig1-dev \
  libfreetype-dev libxcursor-dev libxi-dev libxrandr-dev libopenblas-dev libvulkan-dev
scripts/install-linux.sh
```

`scripts/install-linux.sh uninstall` removes her again and keeps your settings.
The packages for other systems are in [docs/linux.md](docs/linux.md).


[FAIRY.md](FAIRY.md) says where everything is in the code, how to run the tests and how to make a
release.

## <img src="docs/fairy/icon-ask.svg" width="30" height="30" align="top" alt=""> Questions

**Why does my Discord say "Using Fairy", or Jinni, Youkai or Ghost?** While she is open, Fairy tells the Discord app on your
computer so, along with her theme. It never includes what you say. Turn it off with **Show on
Discord** on the General page.

**Does it work offline?** Yes. After the first model download, speech recognition runs on your
computer and your voice is never uploaded. Fairy goes online to look for updates, and for
things you ask for, such as a web search.

**Is it free?** Yes, with no account and no word limit. If you were looking for a free, local
alternative to Wispr Flow or Superwhisper, this is one.

**Which speech models can I use?** NVIDIA Parakeet, Whisper large-v3-turbo, Cohere
Transcribe, Qwen3-ASR, Nemotron, Granite Speech and more, or your own GGUF file. Together
they cover dozens of languages. Voice commands are in English for now.

**What else can she do?** Replace words, keep a searchable history, transcribe meetings and audio files,
and record the screen. From a terminal, `fairy transcribe talk.m4a` prints a transcript;
[docs/cli.md](docs/cli.md) lists the commands under Hex's name.

**I already use Hex. What happens to it?** Fairy brings over its settings and models on her first
start and leaves Hex as it is. Keep only one open, because both listen for the same key.

## <img src="docs/fairy/icon-thanks.svg" width="30" height="30" align="top" alt=""> Credits

[Hex](https://github.com/anomalyco/hex), by Anomaly and its contributors, is the foundation Fairy is
built on. Its code and hers are under the [MIT license](LICENSE).

**Zenless Zone Zero, its characters, names, logos, art and sounds belong to HoYoverse.** The license
doesn't cover them. Fairy is a free fan project that HoYoverse did not make or approve, and
she may not be sold. See [NOTICE](NOTICE).
