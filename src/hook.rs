//! Klavye kancası. Kendi thread'inde çalışır; arayüz bu thread'i asla bekletmez.
//! Motor da bu thread'e aittir, bu yüzden tuş yolunda hiç kilit yoktur.

use crate::config::Config;
use crate::engine::{EXTENDED, Engine, Key, Stroke};
use crate::win;
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Kendi gönderdiğimiz olayların imzası ("EZPK").
const TAG: usize = 0x455A_504B;
const ESC: Key = 0x01;
const HOTKEY_VK: u32 = VK_F8 as u32;
const FOREGROUND_CHECK_MS: u32 = 500;

pub enum Cmd {
    Config(Config),
    Toggle,
    Capture(bool),
}

/// Bir çiftin (fiziksel, oyuna giden) durumu.
pub type PairState = ([bool; 2], [bool; 2]);

#[derive(Debug, Clone)]
pub enum Event {
    /// Yalnızca EasyPeek penceresi öndeyken gönderilir; oyundayken arayüz çizilmez.
    State(Instant, Vec<PairState>),
    Captured(Key),
    CaptureCancelled,
    Foreground {
        exe: Option<String>,
        own: bool,
        needs_admin: bool,
    },
    Enabled(bool),
    InjectionBlocked,
    HotkeyTaken,
    HookFailed,
}

#[derive(Clone)]
pub struct Handle {
    tx: Sender<Cmd>,
    thread: u32,
}

impl Handle {
    pub fn send(&self, cmd: Cmd) {
        if self.tx.send(cmd).is_ok() {
            unsafe { PostThreadMessageW(self.thread, WM_APP, 0, 0) };
        }
    }
}

struct State {
    engine: Engine,
    config: Config,
    rx: Receiver<Cmd>,
    tx: Sender<Event>,
    hook: HHOOK,
    /// Durumu en son hangi öndeki pencereye göre ayarladık.
    window: HWND,
    exe: Option<String>,
    own: bool,
    active: bool,
    capturing: bool,
    /// Atama sırasında yakalanan tuş bırakılana kadar yutulur.
    swallow: Option<Key>,
    blocked_reported: bool,
}

thread_local!(static STATE: RefCell<Option<State>> = const { RefCell::new(None) });

fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.try_borrow_mut().ok().and_then(|mut s| s.as_mut().map(f)))
}

pub fn start(config: Config) -> (Handle, Receiver<Event>) {
    let (tx, rx) = channel();
    let (etx, erx) = channel();
    let (id_tx, id_rx) = channel();
    std::thread::Builder::new()
        .name("klavye".into())
        .spawn(move || run(config, rx, etx, id_tx))
        .expect("klavye thread'i başlatılamadı");
    let thread = id_rx.recv().expect("klavye thread'i başlamadı");
    (Handle { tx, thread }, erx)
}

fn run(config: Config, rx: Receiver<Cmd>, tx: Sender<Event>, ready: Sender<u32>) {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        // Mesaj kuyruğunu oluştur; yoksa ilk PostThreadMessage kaybolur.
        PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
        win::keep_thread_fast();

        let engine = Engine::new(&config.pairs);
        STATE.with(|s| {
            *s.borrow_mut() = Some(State {
                engine,
                config,
                rx,
                tx: tx.clone(),
                hook: null_mut(),
                window: null_mut(),
                exe: None,
                own: false,
                active: false,
                capturing: false,
                swallow: None,
                blocked_reported: false,
            })
        });
        if RegisterHotKey(null_mut(), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, HOTKEY_VK) == 0 {
            let _ = tx.send(Event::HotkeyTaken);
        }
        for ev in [EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_DESKTOPSWITCH] {
            SetWinEventHook(ev, ev, null_mut(), Some(on_window_event), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
        refresh_foreground();
        SetTimer(null_mut(), 0, FOREGROUND_CHECK_MS, None);
        let _ = ready.send(GetCurrentThreadId());

        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            match msg.message {
                WM_APP => drain_commands(),
                WM_HOTKEY => toggle(),
                WM_TIMER => check_foreground(),
                _ => {
                    DispatchMessageW(&msg);
                }
            }
        }
    }
}

/// Klavye yalnızca gerektiğinde dinlenir: listedeki bir oyun ya da kendi penceremiz
/// öndeyken. Aksi hâlde kanca tamamen kaldırılır.
///
/// `renew`: Windows zaman aşımına uğrayan bir kancayı haber vermeden silebildiği için
/// pencere değişiminde yenisi kurulur, sonra eskisi kaldırılır. Tuşların durumu bundan
/// sonra okunmalı; yoksa arada bırakılan bir tuş gözden kaçar.
fn sync_hook(renew: bool) {
    let Some((wanted, old)) = with(|s| (s.own || s.should_run(), s.hook)) else { return };
    let mut new = old;
    if !wanted {
        new = null_mut();
    } else if renew || old.is_null() {
        new =
            unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), GetModuleHandleW(null()), 0) };
        if new.is_null() {
            with(|s| s.tx.send(Event::HookFailed));
            return;
        }
    }
    with(|s| s.hook = new);
    if !old.is_null() && old != new {
        unsafe { UnhookWindowsHookEx(old) };
    }
}

fn drain_commands() {
    while let Some(Ok(cmd)) = with(|s| s.rx.try_recv()) {
        match cmd {
            Cmd::Config(c) => {
                with(|s| {
                    if s.config.pairs != c.pairs {
                        s.engine = Engine::new(&c.pairs);
                    }
                    s.config = c;
                });
                sync_hook(false);
                with(State::apply);
            }
            Cmd::Toggle => toggle(),
            Cmd::Capture(on) => {
                with(|s| s.capturing = on);
            }
        }
    }
}

fn toggle() {
    with(|s| s.config.enabled = !s.config.enabled);
    sync_hook(false);
    with(|s| {
        s.apply();
        let _ = s.tx.send(Event::Enabled(s.config.enabled));
    });
}

impl State {
    /// Kendi penceremizde her zaman çalışsın ki kullanıcı deneyebilsin.
    fn should_run(&self) -> bool {
        if self.own { self.config.enabled } else { self.config.runs_in(self.exe.as_deref()) }
    }

    fn apply(&mut self) {
        let active = self.should_run();
        if active && !self.active {
            // Dinlemediğimiz sürede olanları bilmiyoruz.
            self.engine.resync(is_down);
        }
        self.active = active;
        self.engine.set_active(active);
    }

    fn publish(&self) {
        if self.own {
            let states = (0..self.config.pairs.len()).map(|i| self.engine.state(i)).collect();
            let _ = self.tx.send(Event::State(Instant::now(), states));
        }
    }
}

/// Windows öne gelme olayını yük altında bazen hiç göndermiyor (ölçüldü). Bu yüzden
/// olaylara ek olarak ara sıra bakılır; pencere aynıysa hiçbir şey yapılmaz.
fn check_foreground() {
    let now = unsafe { GetForegroundWindow() };
    if with(|s| s.window != now).unwrap_or(false) {
        refresh_foreground();
    }
}

fn refresh_foreground() {
    let window = unsafe { GetForegroundWindow() };
    let fg = win::foreground();
    with(|s| {
        s.window = window;
        s.exe = fg.exe.clone();
        s.own = fg.own;
        s.blocked_reported = false;
        // Tuş atama yalnızca kendi penceremizde: başka yerde basılan tuş yakalanmasın.
        if !fg.own && std::mem::take(&mut s.capturing) {
            let _ = s.tx.send(Event::CaptureCancelled);
        }
    });
    sync_hook(true);
    with(|s| {
        s.engine.resync(is_down);
        s.apply();
        let _ =
            s.tx.send(Event::Foreground { exe: fg.exe, own: fg.own, needs_admin: fg.needs_admin });
        s.publish();
    });
}

unsafe extern "system" fn on_window_event(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    refresh_foreground();
}

fn is_down(key: Key) -> bool {
    let sc = (key & 0xFF) as u32 | if key & EXTENDED != 0 { 0xE000 } else { 0 };
    unsafe {
        let vk = MapVirtualKeyW(sc, MAPVK_VSC_TO_VK_EX);
        vk != 0 && GetAsyncKeyState(vk as i32) < 0
    }
}

unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let next = || unsafe { CallNextHookEx(null_mut(), code, wp, lp) };
    if code != HC_ACTION as i32 {
        return next();
    }
    let k = unsafe { &*(lp as *const KBDLLHOOKSTRUCT) };
    let injected = k.flags & LLKHF_INJECTED != 0;
    if injected && (k.dwExtraInfo == TAG || !cfg!(feature = "accept-injected")) {
        return next();
    }
    let ext = if k.flags & LLKHF_EXTENDED != 0 { EXTENDED } else { 0 };
    let key = (k.scanCode as Key & 0xFF) | ext;
    let down = k.flags & LLKHF_UP == 0;

    let decision = with(|s| {
        if s.swallow == Some(key) {
            if !down {
                s.swallow = None;
            }
            return None;
        }
        if s.capturing && down {
            s.capturing = false;
            s.swallow = Some(key);
            let _ =
                s.tx.send(if key == ESC { Event::CaptureCancelled } else { Event::Captured(key) });
            return None;
        }
        let ours = s.config.pairs.iter().any(|p| p.a == key || p.b == key);
        let d = s.engine.on_event(key, down);
        if ours {
            s.publish();
        }
        Some(d)
    });
    // Buradan sonra durum ödünç alınmış değil: SendInput kancayı yeniden çağırır.
    match decision {
        None => return next(),
        Some(None) => return 1,
        Some(Some(d)) => {
            if d.send.is_empty() || inject(&d.send) {
                return if d.pass { next() } else { 1 };
            }
        }
    }
    // Hile koruması ya da yetki farkı gönderimi engelledi: gerçek tuşu bırak geçsin.
    with(|s| {
        s.engine.injection_failed();
        if !std::mem::replace(&mut s.blocked_reported, true) {
            let _ = s.tx.send(Event::InjectionBlocked);
        }
    });
    next()
}

/// Hepsini tek çağrıda gönderir; Windows araya başka girdi sokmaz.
fn inject(strokes: &[Stroke]) -> bool {
    let mut buf: [INPUT; 2] = unsafe { std::mem::zeroed() };
    for (slot, s) in buf.iter_mut().zip(strokes) {
        let mut flags = KEYEVENTF_SCANCODE;
        if s.key & EXTENDED != 0 {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if !s.down {
            flags |= KEYEVENTF_KEYUP;
        }
        slot.r#type = INPUT_KEYBOARD;
        slot.Anonymous.ki =
            KEYBDINPUT { wVk: 0, wScan: s.key & 0xFF, dwFlags: flags, time: 0, dwExtraInfo: TAG };
    }
    let n = strokes.len().min(2) as u32;
    unsafe { SendInput(n, buf.as_ptr(), size_of::<INPUT>() as i32) == n }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test programının penceresi yoktur; öndeki pencere hep başkasınındır.
    #[test]
    fn leaving_the_window_cancels_key_capture() {
        let (_cmd, rx) = channel();
        let (tx, events) = channel();
        let config = Config::default();
        STATE.with(|s| {
            *s.borrow_mut() = Some(State {
                engine: Engine::new(&config.pairs),
                config,
                rx,
                tx,
                hook: null_mut(),
                window: null_mut(),
                exe: None,
                own: true,
                active: false,
                capturing: true,
                swallow: None,
                blocked_reported: false,
            })
        });
        refresh_foreground();
        assert_eq!(with(|s| (s.own, s.capturing)), Some((false, false)));
        assert!(events.try_iter().any(|e| matches!(e, Event::CaptureCancelled)));
        assert!(with(|s| s.hook.is_null()).unwrap(), "başka programda klavye dinleniyor");
    }
}
