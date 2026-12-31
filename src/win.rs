//! Küçük Windows yardımcıları.

use crate::engine::{EXTENDED, Key};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows_sys::Win32::Security::*;
use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetSystemTime;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyNameTextW;
use windows_sys::Win32::UI::Input::{RAWINPUTDEVICE, RIDEV_REMOVE, RegisterRawInputDevices};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const TITLE: &str = "EasyPeek";
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "EasyPeek";

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Programın kendi klasörü ve çalışma klasörü DLL aramasından çıkar. Program
/// "İndirilenler" gibi herkesin yazabildiği bir yerden açılabilir.
pub fn harden_dll_search() -> bool {
    unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) != 0 }
}

/// Kullanıcı "Yönetici olarak çalıştır" dedi mi? O durumda ayarlar yazılmaz: normal
/// yetkiyle değiştirilebilen bir klasöre yönetici yetkisiyle yazmak, başka bir
/// programın bizi kandırıp korunan bir dosyayı ezdirmesine yol açabilir.
pub fn run_as_admin() -> bool {
    unsafe {
        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return true;
        }
        let mut kind: TOKEN_ELEVATION_TYPE = 0;
        let mut n = 0;
        let ok =
            GetTokenInformation(token, TokenElevationType, &mut kind as *mut _ as _, 4, &mut n);
        CloseHandle(token);
        ok == 0 || kind == TokenElevationTypeFull
    }
}

/// Küçük harfli SHA-256. Windows'un kendi şifreleme kütüphanesi hesaplar.
pub fn sha256(data: &[u8]) -> String {
    let mut out = [0u8; 32];
    let (len, size) = (data.len() as u32, out.len() as u32);
    let status = unsafe {
        BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, data.as_ptr(), len, out.as_mut_ptr(), size)
    };
    assert_eq!(status, 0, "SHA-256 hesaplanamadı");
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// Örnek: 2027-01-01T09:30:00Z
pub fn utc_now() -> String {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetSystemTime(&mut t) };
    let (y, mo, d) = (t.wYear, t.wMonth, t.wDay);
    format!("{y:04}-{mo:02}-{d:02}T{:02}:{:02}:{:02}Z", t.wHour, t.wMinute, t.wSecond)
}

pub fn message(text: &str) {
    let style = MB_OK | MB_ICONWARNING | MB_SETFOREGROUND;
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide(TITLE).as_ptr(), style) };
}

pub struct Foreground {
    pub exe: Option<String>,
    pub own: bool,
    pub needs_admin: bool,
}

pub fn foreground() -> Foreground {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        let own = pid == GetCurrentProcessId();
        let needs_admin = pid != 0 && !own && !elevated(GetCurrentProcess()) && {
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            let r = !p.is_null() && elevated(p);
            CloseHandle(p);
            r
        };
        Foreground { exe: exe_name(pid), own, needs_admin }
    }
}

/// Yükseltilmiş bir programın bilgisi normal yetkiyle okunamaz; bu da "evet" demektir.
unsafe fn elevated(process: HANDLE) -> bool {
    unsafe {
        let mut token = null_mut();
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return GetLastError() == ERROR_ACCESS_DENIED;
        }
        let mut e = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut n = 0;
        let size = size_of::<TOKEN_ELEVATION>() as u32;
        GetTokenInformation(token, TokenElevation, &mut e as *mut _ as _, size, &mut n);
        CloseHandle(token);
        e.TokenIsElevated != 0
    }
}

fn exe_name(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(p, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(p);
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        (ok != 0).then(|| path.rsplit('\\').next().unwrap_or(&path).to_string())
    }
}

/// Görünür penceresi olan programlar, alfabetik.
pub fn running_programs() -> Vec<String> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        unsafe {
            if IsWindowVisible(h) != 0 && GetWindowTextLengthW(h) > 0 {
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                if pid != GetCurrentProcessId() {
                    (*(out as *mut Vec<u32>)).push(pid);
                }
            }
        }
        1
    }
    let mut pids: Vec<u32> = vec![];
    unsafe { EnumWindows(Some(each), &mut pids as *mut _ as LPARAM) };
    pids.sort();
    pids.dedup();
    let mut names: Vec<String> = pids.into_iter().filter_map(exe_name).collect();
    // Windows'un kendi pencereleri oyun değildir.
    const SHELL: [&str; 4] =
        ["applicationframehost.exe", "explorer.exe", "systemsettings.exe", "textinputhost.exe"];
    names.retain(|n| !SHELL.contains(&n.to_lowercase().as_str()));
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    names
}

/// Tuşun, kullanıcının klavye düzenindeki adı.
pub fn key_name(key: Key) -> String {
    match key {
        0 => return "?".into(),
        0x148 => return "Yukarı".into(),
        0x150 => return "Aşağı".into(),
        0x14B => return "Sol".into(),
        0x14D => return "Sağ".into(),
        _ => {}
    }
    let l = ((key & 0xFF) as i32) << 16 | if key & EXTENDED != 0 { 1 << 24 } else { 0 };
    let mut buf = [0u16; 32];
    let n = unsafe { GetKeyNameTextW(l, buf.as_mut_ptr(), buf.len() as i32) };
    if n > 0 { String::from_utf16_lossy(&buf[..n as usize]) } else { format!("#{key:X}") }
}

/// winit klavyeyi raw input ile de dinler. Windows, bunu yapan bir programın kendi
/// penceresi öndeyken aynı programın klavye kancasını çağırmaz; bu yüzden kaydı sil.
pub fn drop_raw_keyboard() -> bool {
    let keyboard = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 6,
        dwFlags: RIDEV_REMOVE,
        hwndTarget: null_mut(),
    };
    unsafe { RegisterRawInputDevices(&keyboard, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0 }
}

/// Kendi penceremizi öne getirir; pencere yoksa `false`. Başlığa göre aramak
/// "EasyPeek" adlı bir klasör penceresini de bulurdu, bu yüzden süreç de eşleşmeli.
pub fn show_window() -> bool {
    unsafe {
        let title = wide(TITLE);
        let mut h = null_mut();
        loop {
            h = FindWindowExW(null_mut(), h, null(), title.as_ptr());
            if h.is_null() {
                return false;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(h, &mut pid);
            if pid == GetCurrentProcessId() {
                break;
            }
        }
        if IsIconic(h) != 0 {
            ShowWindow(h, SW_RESTORE);
        }
        SetForegroundWindow(h);
        true
    }
}

/// Pencere yokken ana thread'i sıfır işlemciyle bekletir; simge mesajlarını işler.
/// `wake` çağrılınca döner.
pub fn wait_for_wake() {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_APP && msg.hwnd.is_null() {
                return;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

pub fn current_thread() -> u32 {
    unsafe { GetCurrentThreadId() }
}

pub fn wake(thread: u32) {
    unsafe { PostThreadMessageW(thread, WM_APP, 0, 0) };
}

/// Windows 11, görünür penceresi olmayan programları yavaş çekirdeklere alabilir.
/// Klavye thread'i bunun dışında kalsın; programın geri kalanı kalabilir.
pub fn keep_thread_fast() {
    let state = THREAD_POWER_THROTTLING_STATE {
        Version: THREAD_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: 0,
    };
    unsafe {
        let t = GetCurrentThread();
        SetThreadPriority(t, THREAD_PRIORITY_HIGHEST);
        let size = size_of::<THREAD_POWER_THROTTLING_STATE>() as u32;
        SetThreadInformation(t, ThreadPowerThrottling, &state as *const _ as _, size);
    }
}

fn show_signal() -> HANDLE {
    unsafe { CreateEventW(null(), 0, 0, wide("EasyPeekGoster").as_ptr()) }
}

/// Çalışan kopyadan penceresini göstermesini ister.
pub fn ask_running_copy_to_show() {
    unsafe {
        AllowSetForegroundWindow(ASFW_ANY);
        SetEvent(show_signal());
    }
}

pub fn on_show_request(f: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        let signal = show_signal();
        while unsafe { WaitForSingleObject(signal, INFINITE) } == WAIT_OBJECT_0 {
            f();
        }
    });
}

/// Program zaten çalışıyorsa `false`.
pub fn claim_single_instance() -> bool {
    unsafe {
        let m = CreateMutexW(null(), 0, wide("EasyPeekTekKopya").as_ptr());
        !m.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}

pub fn autostart() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(RUN_KEY).as_ptr(),
            wide(RUN_NAME).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == 0
    }
}

/// Program taşındıysa başlangıç kaydını yeni yere çevirir.
pub fn refresh_autostart() {
    if autostart() {
        set_autostart(true);
    }
}

pub fn set_autostart(on: bool) -> bool {
    let (key, name) = (wide(RUN_KEY), wide(RUN_NAME));
    unsafe {
        if !on {
            return RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) == 0;
        }
        let Ok(exe) = std::env::current_exe() else { return false };
        let v = wide(&format!("\"{}\" --gizli", exe.display()));
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            REG_SZ,
            v.as_ptr() as _,
            (v.len() * 2) as u32,
        ) == 0
    }
}
