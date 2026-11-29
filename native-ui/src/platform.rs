use std::{
    ffi::OsString,
    os::windows::ffi::{OsStrExt, OsStringExt},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT},
    System::Threading::{OpenProcess, WaitForSingleObject},
    UI::{
        Controls::Dialogs::{
            CommDlgExtendedError, GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST,
            OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
        },
        WindowsAndMessaging::{
            GWL_STYLE, GetWindowLongPtrW, MB_ICONERROR, MB_OK, MessageBoxW, SWP_FRAMECHANGED,
            SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos,
            WS_MAXIMIZEBOX,
        },
    },
};

/// Keep native resizing/minimize/close while disabling title-bar maximization.
pub fn configure_window(window: &dyn iced::window::Window) -> bool {
    use iced::window::raw_window_handle::RawWindowHandle;
    let Ok(handle) = window.window_handle() else {
        return false;
    };
    let RawWindowHandle::Win32(raw) = handle.as_raw() else {
        return false;
    };
    let hwnd = raw.hwnd.get() as _;
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        SetWindowLongPtrW(hwnd, GWL_STYLE, style & !(WS_MAXIMIZEBOX as isize));
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        GetWindowLongPtrW(hwnd, GWL_STYLE) & WS_MAXIMIZEBOX as isize == 0
    }
}

fn equalizer_file(save: bool, english: bool) -> Result<Option<std::path::PathBuf>, String> {
    let mut path = vec![0u16; 32768];
    if save {
        let name = wide("NovaMix-EQ.json");
        path[..name.len()].copy_from_slice(&name);
    }
    let filter = wide("NovaMix equalizer (*.json)\0*.json\0\0");
    let extension = wide("json");
    let title = wide(match (save, english) {
        (true, true) => "Export equalizer preset",
        (false, true) => "Import equalizer preset",
        (true, false) => "Esporta preset equalizzatore",
        (false, false) => "Importa preset equalizzatore",
    });
    let mut dialog: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    dialog.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    dialog.lpstrFile = path.as_mut_ptr();
    dialog.nMaxFile = path.len() as u32;
    dialog.lpstrFilter = filter.as_ptr();
    dialog.lpstrTitle = title.as_ptr();
    dialog.lpstrDefExt = extension.as_ptr();
    dialog.Flags = OFN_PATHMUSTEXIST
        | OFN_NOCHANGEDIR
        | if save {
            OFN_OVERWRITEPROMPT
        } else {
            OFN_FILEMUSTEXIST
        };
    let selected = unsafe {
        if save {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        }
    };
    if selected == 0 {
        return if unsafe { CommDlgExtendedError() } == 0 {
            Ok(None)
        } else {
            Err("Could not open the file dialog.".into())
        };
    }
    let end = path
        .iter()
        .position(|&c| c == 0)
        .ok_or("Invalid preset path.")?;
    Ok(Some(std::path::PathBuf::from(OsString::from_wide(
        &path[..end],
    ))))
}
pub fn import_equalizer(english: bool) -> Result<Option<crate::equalizer::PresetFile>, String> {
    let Some(path) = equalizer_file(false, english)? else {
        return Ok(None);
    };
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|_| "Could not open the preset file.")?;
    let mut data = String::new();
    file.take(65537)
        .read_to_string(&mut data)
        .map_err(|_| "Could not read the preset file.")?;
    crate::equalizer::PresetFile::parse(&data).map(Some)
}
pub fn export_equalizer(
    english: bool,
    preset: crate::equalizer::PresetFile,
) -> Result<bool, String> {
    if !preset.profile.valid() {
        return Err("Invalid equalizer profile.".into());
    }
    let Some(path) = equalizer_file(true, english)? else {
        return Ok(false);
    };
    let text = serde_json::to_string_pretty(&preset).map_err(|_| "Could not encode the preset.")?;
    std::fs::write(path, text).map_err(|_| "Could not save the preset file.")?;
    Ok(true)
}

fn wide(text: &str) -> Vec<u16> {
    std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(Some(0))
        .collect()
}

pub fn error(text: &str) {
    // This function is only called with static/sanitized errors, never argv.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide(text).as_ptr(),
            wide("NovaMix").as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

pub struct Parent(HANDLE);
// An owned, wait-only process handle may be moved to the IPC worker.
unsafe impl Send for Parent {}
impl Parent {
    pub fn open(pid: u32) -> Result<Self, String> {
        const PROCESS_SYNCHRONIZE: u32 = 0x00100000;
        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
        if handle.is_null() {
            Err("NovaMix engine is not available. Start NovaMix.exe.".into())
        } else {
            Ok(Self(handle))
        }
    }
    pub fn alive(&self) -> bool {
        unsafe { WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT }
    }
}
impl Drop for Parent {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub fn save_report(report: &str, english: bool) -> Result<bool, String> {
    if report.is_empty() || report.len() > 2 * 1024 * 1024 || report.contains('\0') {
        return Err("Invalid diagnostic report.".into());
    }
    let mut path = vec![0u16; 32768];
    let name = wide(if english {
        "novamix-diagnostics.txt"
    } else {
        "diagnostica-novamix.txt"
    });
    path[..name.len()].copy_from_slice(&name);
    let title = wide(if english {
        "Save NovaMix diagnostics"
    } else {
        "Salva diagnostica NovaMix"
    });
    let filter = wide("Text report (*.txt)\0*.txt\0\0");
    let extension = wide("txt");
    let mut dialog: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    dialog.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    dialog.lpstrFile = path.as_mut_ptr();
    dialog.nMaxFile = path.len() as u32;
    dialog.lpstrFilter = filter.as_ptr();
    dialog.lpstrTitle = title.as_ptr();
    dialog.lpstrDefExt = extension.as_ptr();
    dialog.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    if unsafe { GetSaveFileNameW(&mut dialog) } == 0 {
        return if unsafe { CommDlgExtendedError() } == 0 {
            Ok(false)
        } else {
            Err("Could not open the save dialog.".into())
        };
    }
    let length = path
        .iter()
        .position(|&ch| ch == 0)
        .ok_or("Invalid report path.")?;
    let selected = OsString::from_wide(&path[..length]);
    std::fs::write(std::path::PathBuf::from(selected), report)
        .map_err(|_| "Could not save the report in the selected location.".to_owned())?;
    Ok(true)
}
