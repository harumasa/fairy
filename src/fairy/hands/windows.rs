//! Apps on Windows: everything the Start menu lists, Store apps included.
//!
//! An app is kept as `shell:AppsFolder\<id>\<name>`: up to the name it is the
//! address Windows opens, and the name is the last part, as in any path.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItem2, KF_FLAG_DEFAULT,
    SHCreateItemFromParsingName, SHGetKnownFolderItem, SIGDN, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING,
};
use windows_core::HSTRING;
use windows_sys::Win32::Foundation::{CloseHandle, HWND};
use windows_sys::Win32::System::Threading::{OpenEventW, SYNCHRONIZATION_SYNCHRONIZE};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, SW_SHOWNORMAL, WM_CLOSE};

use super::label;
use crate::windows::context::{taskbar_windows, window_title};
use crate::windows::input::window_process_path;

pub fn apps() -> Vec<PathBuf> {
    listed().unwrap_or_else(|error| {
        tracing::warn!(%error, "could not list the Start menu");
        Vec::new()
    })
}

fn listed() -> windows_core::Result<Vec<PathBuf>> {
    let mut apps = Vec::new();
    // SAFETY: Plain COM calls; every interface is counted by its wrapper.
    unsafe {
        // Refused when this thread already chose another mode, which works too.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut next = [None];
            if items.Next(&mut next, None).is_err() {
                break;
            }
            let [Some(item)] = next else { break };
            let (Some(id), Some(name)) = (
                said(&item, SIGDN_PARENTRELATIVEPARSING),
                said(&item, SIGDN_NORMALDISPLAY),
            ) else {
                continue;
            };
            let name = name.replace(['\\', '/'], " ");
            if !name.to_lowercase().contains("uninstall") {
                apps.push(format!(r"shell:AppsFolder\{id}\{name}").into());
            }
        }
    }
    Ok(apps)
}

fn said(item: &IShellItem, how: SIGDN) -> Option<String> {
    // SAFETY: The string is copied, then freed the way the shell asks.
    unsafe {
        let text = item.GetDisplayName(how).ok()?;
        let copy = text.to_string().ok();
        CoTaskMemFree(Some(text.0 as *const _));
        copy
    }
}

/// The program behind an app of the desktop kind. Store apps have none.
fn program(app: &Path) -> Option<PathBuf> {
    // System.Link.TargetParsingPath
    const TARGET: windows::Win32::Foundation::PROPERTYKEY =
        windows::Win32::Foundation::PROPERTYKEY {
            fmtid: windows_core::GUID::from_u128(0xb9b4b3fc_2b51_4a42_b5d8_324146afcf25),
            pid: 2,
        };
    // SAFETY: As in `listed` and `said`.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let address = HSTRING::from(app.parent()?.as_os_str());
        let item: IShellItem2 = SHCreateItemFromParsingName(&address, None).ok()?;
        let text = item.GetString(&TARGET).ok()?;
        let path = text.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(text.0 as *const _));
        path.filter(|path| path.is_file())
    }
}

/// Opens an app, a folder or an address, in the app `with` when given.
pub fn open(what: &OsStr, with: Option<&Path>) -> Result<(), String> {
    let Some(app) = with else {
        let app = Path::new(what);
        return match app.parent().filter(|_| app.starts_with("shell:AppsFolder")) {
            Some(address) => execute(address.as_os_str(), None),
            None => execute(what, None),
        };
    };
    let program = program(app).ok_or_else(|| format!("{} can’t open that.", label(app)))?;
    // A path or an address holds no quote; a trailing \ would escape ours.
    let what = what.to_string_lossy();
    let quoted = format!("\"{}\"", what.trim_end_matches('\\'));
    execute(program.as_os_str(), Some(&quoted))
}

/// Opens a file in the owner's text editor.
pub fn edit(file: &Path) -> Result<(), String> {
    execute(
        "notepad.exe".as_ref(),
        Some(&format!("\"{}\"", file.display())),
    )
}

fn execute(what: &OsStr, arguments: Option<&str>) -> Result<(), String> {
    let wide = |text: &OsStr| -> Vec<u16> { text.encode_wide().chain([0]).collect() };
    let (verb, target) = (wide("open".as_ref()), wide(what));
    let arguments = arguments.map(|text| wide(text.as_ref()));
    // SAFETY: Every string ends in zero and outlives the call.
    let answer = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            arguments
                .as_ref()
                .map_or(std::ptr::null(), |text| text.as_ptr()),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    // Windows answers more than 32 when it worked.
    if answer > 32 {
        Ok(())
    } else {
        Err(format!("That won’t open: Windows error {answer}"))
    }
}

/// Closes the app's windows as their X does, so it can still ask about unsaved
/// work: whether they took that, or `None` when it has none.
pub fn close(app: &Path) -> Result<Option<bool>, String> {
    let program = program(app);
    let asked = windows()
        .into_iter()
        .filter(|window| window.belongs_to(app, program.as_deref()))
        .map(|window| window.close());
    Ok(asked.reduce(|a, b| a && b))
}

pub fn close_all_but(keep: &[PathBuf]) -> Result<(), String> {
    let keep: Vec<_> = keep.iter().map(|app| (app, program(app))).collect();
    for window in windows() {
        if !keep
            .iter()
            .any(|(app, program)| window.belongs_to(app, program.as_deref()))
        {
            window.close();
        }
    }
    Ok(())
}

struct Window {
    handle: HWND,
    program: PathBuf,
    title: String,
}

/// The windows on the taskbar, without Fairy's own and the desktop itself.
fn windows() -> Vec<Window> {
    let own = std::env::current_exe().unwrap_or_default();
    let windows = taskbar_windows().into_iter().filter_map(|handle| {
        Some(Window {
            handle,
            program: window_process_path(handle)?,
            title: window_title(handle).unwrap_or_default(),
        })
    });
    windows
        .filter(|window| window.program != own && window.title != "Program Manager")
        .collect()
}

impl Window {
    /// By its program, or by the name its title ends in, which is all that
    /// tells Store apps apart: they share one program.
    fn belongs_to(&self, app: &Path, program: Option<&Path>) -> bool {
        let same = |a: &Path, b: &Path| a.as_os_str().eq_ignore_ascii_case(b.as_os_str());
        match program {
            Some(program) => same(program, &self.program),
            None => {
                let name = label(app);
                self.title == name || self.title.ends_with(&format!("- {name}"))
            }
        }
    }

    fn close(&self) -> bool {
        // SAFETY: Posting to a window that is gone fails and does nothing.
        unsafe { PostMessageW(self.handle, WM_CLOSE, 0, 0) != 0 }
    }
}

/// Hex answers the same key, and both would type. It holds this event while
/// it is open (`windows::app::APP_INSTANCE_EVENT`, under Hex's own name).
pub fn hex_is_running() -> bool {
    if cfg!(test) {
        return false;
    }
    let name: Vec<u16> = r"Local\anomaly.hex.app".encode_utf16().chain([0]).collect();
    // SAFETY: The name ends in zero; the handle is closed at once.
    unsafe {
        let event = OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr());
        !event.is_null() && CloseHandle(event) != 0
    }
}

pub fn quit_hex() {
    let hex = dirs::data_dir().map(|data| data.join(r"hex\bin\hex.com"));
    if let Some(hex) = hex.filter(|hex| hex.is_file())
        && let Err(error) = crate::desktop::background_process::command(hex)
            .arg("quit")
            .spawn()
    {
        tracing::warn!(%error, "could not quit Hex");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_menu_has_apps_with_programs() {
        let apps = apps();
        assert!(!apps.is_empty());
        assert!(apps.iter().all(|app| !label(app).is_empty()));
        assert!(apps.iter().any(|app| program(app).is_some()));
    }

    #[test]
    fn a_store_app_is_known_by_its_title() {
        let window = |title: &str| Window {
            handle: std::ptr::null_mut(),
            program: r"C:\Windows\System32\ApplicationFrameHost.exe".into(),
            title: title.into(),
        };
        let app = Path::new(r"shell:AppsFolder\Microsoft.WindowsCalculator!App\Calculator");
        assert_eq!(label(app), "Calculator");
        assert!(window("Calculator").belongs_to(app, None));
        assert!(window("Science - Calculator").belongs_to(app, None));
        assert!(!window("Settings").belongs_to(app, None));
    }
}
