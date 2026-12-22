//! Petites fonctions Windows : boites de message, processus, raccourcis, registre...

use std::{
    ffi::OsStr,
    mem::size_of,
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use windows::{
    core::{Interface, PCWSTR, PWSTR},
    Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, FILETIME, HANDLE, HWND},
        System::{
            Com::{
                CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
            },
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
                TH32CS_SNAPPROCESS,
            },
            SystemInformation::{GetLocalTime, GetSystemTimeAsFileTime},
            LibraryLoader::{GetProcAddress, LoadLibraryW},
            Threading::{
                CreateMutexW, GetProcessTimes, OpenProcess, QueryFullProcessImageNameW,
                TerminateProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
                PROCESS_TERMINATE,
            },
        },
        UI::{
            Controls::{
                TASKDIALOGCONFIG, TASKDIALOGCONFIG_0, TASKDIALOG_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION,
                TD_INFORMATION_ICON,
            },
            Shell::{
                FileOpenDialog, IFileOpenDialog, FOLDERID_Desktop, IShellLinkW, SHGetKnownFolderPath,
                ShellExecuteW, ShellLink, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, KF_FLAG_DEFAULT,
                SIGDN_FILESYSPATH,
            },
            WindowsAndMessaging::{
                FindWindowW, MessageBoxW, SetForegroundWindow, SetWindowPos, ShowWindow, HWND_TOPMOST,
                IDYES, MB_DEFBUTTON2, SWP_NOMOVE, SWP_NOSIZE,
                MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_ICONWARNING, MB_OK,
                MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO, MESSAGEBOX_STYLE, SW_HIDE, SW_RESTORE,
                SW_SHOW, SW_SHOWNORMAL,
            },
        },
    },
};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub fn wide(value: &str) -> Vec<u16> {
    OsStr::new(value).encode_wide().chain(Some(0)).collect()
}

pub fn wide_path(value: &Path) -> Vec<u16> {
    value.as_os_str().encode_wide().chain(Some(0)).collect()
}

// ---------------------------------------------------------------- boites de message

fn message_box(title: &str, text: &str, style: MESSAGEBOX_STYLE) -> bool {
    let title = wide(title);
    let text = wide(text);
    let result = unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            style | MB_SETFOREGROUND | MB_TOPMOST,
        )
    };
    result == IDYES
}

pub fn info(title: &str, text: &str) {
    message_box(title, text, MB_OK | MB_ICONINFORMATION);
}

pub fn warning(title: &str, text: &str) {
    message_box(title, text, MB_OK | MB_ICONWARNING);
}

pub fn error(title: &str, text: &str) {
    message_box(title, text, MB_OK | MB_ICONERROR);
}

/// Yes / No (No par defaut). Retourne true si l'utilisateur clique sur Yes.
/// Les boutons sont toujours "Yes" et "No", quelle que soit la langue de Windows.
pub fn ask_yes_no(title: &str, text: &str) -> bool {
    match task_dialog_yes_no(title, text) {
        Some(answer) => answer,
        // comctl32 v6 indisponible : boite classique (boutons dans la langue de Windows)
        None => message_box(title, text, MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2),
    }
}

const ID_YES: i32 = 6;
const ID_NO: i32 = 7;

/// Au premier plan, meme quand la demande vient d'un programme en arriere plan.
unsafe extern "system" fn task_dialog_callback(
    hwnd: HWND,
    message: windows::Win32::UI::Controls::TASKDIALOG_NOTIFICATIONS,
    _wparam: windows::Win32::Foundation::WPARAM,
    _lparam: windows::Win32::Foundation::LPARAM,
    _data: isize,
) -> windows::core::HRESULT {
    if message.0 == 0 {
        // TDN_CREATED
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = SetForegroundWindow(hwnd);
    }
    windows::core::HRESULT(0)
}

type TaskDialogIndirectFn = unsafe extern "system" fn(
    *const TASKDIALOGCONFIG,
    *mut i32,
    *mut i32,
    *mut windows::core::BOOL,
) -> windows::core::HRESULT;

/// TaskDialog avec des boutons "Yes" / "No" ecrits par nous.
/// Charge dynamiquement : sans manifeste comctl32 v6 la fonction n'existe pas -> None.
fn task_dialog_yes_no(title: &str, text: &str) -> Option<bool> {
    unsafe {
        let library = LoadLibraryW(PCWSTR(wide("comctl32.dll").as_ptr())).ok()?;
        let function = GetProcAddress(library, windows::core::s!("TaskDialogIndirect"))?;
        let task_dialog: TaskDialogIndirectFn = std::mem::transmute(function);

        let title = wide(title);
        let text = wide(text);
        let yes = wide("Yes");
        let no = wide("No");
        let buttons = [
            TASKDIALOG_BUTTON {
                nButtonID: ID_YES,
                pszButtonText: PCWSTR(yes.as_ptr()),
            },
            TASKDIALOG_BUTTON {
                nButtonID: ID_NO,
                pszButtonText: PCWSTR(no.as_ptr()),
            },
        ];
        let config = TASKDIALOGCONFIG {
            cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
            dwFlags: TDF_ALLOW_DIALOG_CANCELLATION,
            pszWindowTitle: PCWSTR(title.as_ptr()),
            Anonymous1: TASKDIALOGCONFIG_0 {
                pszMainIcon: TD_INFORMATION_ICON,
            },
            pszContent: PCWSTR(text.as_ptr()),
            cButtons: buttons.len() as u32,
            pButtons: buttons.as_ptr(),
            nDefaultButton: ID_NO,
            pfCallback: Some(task_dialog_callback),
            ..Default::default()
        };
        let mut pressed = 0i32;
        let result = task_dialog(&config, &mut pressed, std::ptr::null_mut(), std::ptr::null_mut());
        if result.is_err() {
            return None;
        }
        Some(pressed == ID_YES)
    }
}

// ---------------------------------------------------------------- shell

pub fn open_target(target: &str) {
    let target = wide(target);
    let verb = wide("open");
    unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn spawn_detached(exe: &Path, args: &[&str]) -> std::io::Result<()> {
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    let mut command = Command::new(exe);
    command
        .args(args)
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    if let Some(dir) = exe.parent() {
        command.current_dir(dir);
    }
    command.spawn().map(|_| ())
}

pub fn desktop_dir() -> PathBuf {
    unsafe {
        if let Ok(path) = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None) {
            let text = path.to_string();
            CoTaskMemFree(Some(path.0 as *const _));
            if let Ok(text) = text {
                return PathBuf::from(text);
            }
        }
    }
    crate::paths::desktop_dir()
}

/// Boite "Choisir un dossier" de Windows.
pub fn pick_folder() -> Option<PathBuf> {
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let result = (|| -> windows::core::Result<Option<PathBuf>> {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
            if dialog.Show(None).is_err() {
                return Ok(None);
            }
            let item = dialog.GetResult()?;
            let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = name.to_string();
            CoTaskMemFree(Some(name.0 as *const _));
            Ok(path.ok().map(PathBuf::from))
        })();
        if init.is_ok() {
            CoUninitialize();
        }
        result.ok().flatten()
    }
}

pub fn create_shortcut(
    lnk: &Path,
    target: &Path,
    args: &str,
    icon: &Path,
    description: &str,
) -> Result<(), String> {
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let result = (|| -> windows::core::Result<()> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let target_w = wide_path(target);
            link.SetPath(PCWSTR(target_w.as_ptr()))?;
            let args_w = wide(args);
            link.SetArguments(PCWSTR(args_w.as_ptr()))?;
            if let Some(dir) = target.parent() {
                let dir_w = wide_path(dir);
                link.SetWorkingDirectory(PCWSTR(dir_w.as_ptr()))?;
            }
            let icon_w = wide_path(icon);
            link.SetIconLocation(PCWSTR(icon_w.as_ptr()), 0)?;
            let desc_w = wide(description);
            link.SetDescription(PCWSTR(desc_w.as_ptr()))?;
            let file: IPersistFile = link.cast()?;
            let lnk_w = wide_path(lnk);
            file.Save(PCWSTR(lnk_w.as_ptr()), true)?;
            Ok(())
        })();
        if init.is_ok() {
            CoUninitialize();
        }
        result.map_err(|e| e.to_string())
    }
}

// ---------------------------------------------------------------- fenetres

pub fn find_window(title: &str) -> Option<HWND> {
    let title = wide(title);
    unsafe { FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr())).ok() }
}

pub fn show_window(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
    }
}

pub fn hide_window(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

// ---------------------------------------------------------------- processus

#[derive(Clone, Debug)]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
}

pub fn list_processes() -> Vec<ProcInfo> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return out;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                out.push(ProcInfo {
                    pid: entry.th32ProcessID,
                    name: String::from_utf16_lossy(&entry.szExeFile[..len]),
                });
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
    }
    out
}

pub fn find_processes(name: &str) -> Vec<ProcInfo> {
    list_processes()
        .into_iter()
        .filter(|p| p.name.eq_ignore_ascii_case(name))
        .collect()
}

pub fn process_path(pid: u32) -> Option<PathBuf> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buffer = vec![0u16; 1024];
        let mut size = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut size,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        ok.then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..size as usize])))
    }
}

pub fn kill_process(pid: u32) -> bool {
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_TERMINATE, false, pid) else {
            return false;
        };
        let ok = TerminateProcess(handle, 0).is_ok();
        let _ = CloseHandle(handle);
        ok
    }
}

fn filetime_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64
}

/// Depuis combien de temps le processus tourne.
pub fn process_age(pid: u32) -> Option<Duration> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut created = FILETIME::default();
        let mut exited = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        let ok = GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user).is_ok();
        let _ = CloseHandle(handle);
        if !ok {
            return None;
        }
        let now = filetime_u64(GetSystemTimeAsFileTime());
        let start = filetime_u64(created);
        Some(Duration::from_nanos(now.saturating_sub(start).saturating_mul(100)))
    }
}

/// Un seul exemplaire du programme : renvoie None si un autre tourne deja.
pub struct SingleInstance(HANDLE);

impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub fn single_instance(name: &str) -> Option<SingleInstance> {
    unsafe {
        let name = wide(name);
        let handle = CreateMutexW(None, false, PCWSTR(name.as_ptr())).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(handle);
            return None;
        }
        Some(SingleInstance(handle))
    }
}

// ---------------------------------------------------------------- dates

pub fn local_date() -> String {
    let t = unsafe { GetLocalTime() };
    let month = MONTHS[(t.wMonth as usize).clamp(1, 12) - 1];
    format!("{} {}, {}", month, t.wDay, t.wYear)
}

pub fn timestamp() -> String {
    let t = unsafe { GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// "2026-12-12T10:00:00Z" -> "Dec 12, 2026"
pub fn pretty_date(iso: &str) -> String {
    let part = iso.get(..10).unwrap_or(iso);
    let mut it = part.split('-');
    match (it.next(), it.next(), it.next()) {
        (Some(y), Some(m), Some(d)) => match (m.parse::<usize>(), d.parse::<u32>()) {
            (Ok(m), Ok(d)) if (1..=12).contains(&m) => format!("{} {}, {}", MONTHS[m - 1], d, y),
            _ => iso.to_string(),
        },
        _ => iso.to_string(),
    }
}

// ---------------------------------------------------------------- registre

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Themes-Vault";

pub fn set_run_entry(name: &str, command: &str) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey(RUN_KEY).map_err(|e| e.to_string())?;
    key.set_value(name, &command).map_err(|e| e.to_string())
}

pub fn remove_run_entry(name: &str) {
    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(RUN_KEY, winreg::enums::KEY_SET_VALUE)
    {
        let _ = key.delete_value(name);
    }
}

pub fn has_run_entry(name: &str) -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN_KEY)
        .and_then(|key| key.get_value::<String, _>(name))
        .is_ok()
}

/// Entree dans "Applications installees" de Windows.
pub fn write_uninstall_entry(install: &Path, version: &str, size_kb: u32) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey(UNINSTALL_KEY).map_err(|e| e.to_string())?;
    let exe = install.join(crate::EXE_APP);
    let uninstall = install.join(crate::EXE_UNINSTALL);
    let set = |name: &str, value: String| key.set_value(name, &value).map_err(|e| e.to_string());
    set("DisplayName", crate::APP_NAME.to_string())?;
    set("DisplayVersion", version.to_string())?;
    set("Publisher", crate::DEVELOPER.to_string())?;
    set("InstallLocation", install.to_string_lossy().into_owned())?;
    set("DisplayIcon", exe.to_string_lossy().into_owned())?;
    set(
        "UninstallString",
        format!("\"{}\"", uninstall.to_string_lossy()),
    )?;
    set("URLInfoAbout", crate::GITHUB_URL.to_string())?;
    key.set_value("EstimatedSize", &size_kb).map_err(|e| e.to_string())?;
    key.set_value("NoModify", &1u32).map_err(|e| e.to_string())?;
    key.set_value("NoRepair", &1u32).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn remove_uninstall_entry() {
    let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(UNINSTALL_KEY);
}
