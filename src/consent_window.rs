//! Onay penceresi. Bilerek düz Windows denetimleriyle yazıldı: ekran kartı sürücüsü
//! olmayan bilgisayarda da açılır ve ekran okuyucular onu olduğu gibi tanır.

use crate::consent::Lang;
use crate::win::wide;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{BST_CHECKED, EM_SETSEL};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus, VK_SHIFT, VK_TAB};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const ACCEPT: usize = IDOK as usize;
const REJECT: usize = IDCANCEL as usize;
const READ: usize = 101;
const RISK: usize = 102;
const LANG: usize = 103;

struct Words {
    title: &'static str,
    warning: &'static str,
    read: &'static str,
    risk: &'static str,
    accept: &'static str,
    reject: &'static str,
    other: &'static str,
}

fn words(l: Lang) -> Words {
    match l {
        Lang::Tr => Words {
            title: "EasyPeek: sözleşme ve risk bildirimi",
            warning: "EasyPeek kullanmak oyun hesabının kapatılmasına yol açabilir. Aşağıdaki metni \
                      oku. Kabul etmezsen EasyPeek kapanır ve bilgisayarında hiçbir şey değişmez.",
            read: "Son Kullanıcı Lisans Sözleşmesini okudum ve kabul ediyorum.",
            risk: "Anti-cheat, oyun hesabı, ban ve diğer teknik riskleri anladım ve kabul ediyorum.",
            accept: "Kabul ediyorum ve devam et",
            reject: "Kabul etmiyorum ve çık",
            other: "English",
        },
        Lang::En => Words {
            title: "EasyPeek: agreement and risk notice",
            warning: "Using EasyPeek may lead to your game account being closed. Read the text below. \
                      If you do not accept, EasyPeek closes and nothing changes on your computer.",
            read: "I have read and accept the End User License Agreement.",
            risk: "I understand and accept the anti-cheat, game account, ban and other technical risks.",
            accept: "I accept, continue",
            reject: "I do not accept, exit",
            other: "Türkçe",
        },
    }
}

/// Markdown başlık işaretlerini kaldırır; metnin kendisi aynen kalır.
fn plain(text: &str) -> String {
    text.lines().map(|l| l.trim_start_matches('#').trim_start()).collect::<Vec<_>>().join("\r\n")
}

struct Page {
    lang: Lang,
    accepted: bool,
    /// Uyarı, metin, iki kutu, kabul, ret, dil.
    items: [HWND; 7],
    fonts: [HFONT; 2],
}

/// Kullanıcı iki kutuyu da işaretleyip kabul ederse kabul ettiği metnin dili.
pub fn ask() -> Option<Lang> {
    unsafe {
        let class = wide("EasyPeekOnay");
        let instance = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            hIcon: LoadIconW(instance, 1 as _),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as _,
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        // Arayüz Türkçe olduğu için pencere de Türkçe açılır; İngilizcesi bir düğme ötede.
        let lang = Lang::Tr;
        let mut page =
            Page { lang, accepted: false, items: [null_mut(); 7], fonts: [null_mut(); 2] };
        let window = CreateWindowExW(
            0,
            class.as_ptr(),
            wide(words(lang).title).as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            760,
            680,
            null_mut(),
            null_mut(),
            instance,
            &mut page as *mut _ as _,
        );
        if window.is_null() {
            return None;
        }
        // Ölçüyü pencerenin açıldığı ekrana göre ver ve ortala.
        let mut area: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut _ as _, 0);
        let dpi = GetDpiForWindow(window) as i32;
        let (sw, sh) = (area.right - area.left, area.bottom - area.top);
        let (w, h) = ((760 * dpi / 96).min(sw), (680 * dpi / 96).min(sh));
        let (x, y) = (area.left + (sw - w) / 2, area.top + (sh - h) / 2);
        SetWindowPos(window, null_mut(), x, y, w, h, SWP_NOZORDER);
        ShowWindow(window, SW_SHOWNORMAL);
        SetForegroundWindow(window);
        SetFocus(page.items[1]);

        let mut msg: MSG = std::mem::zeroed();
        while IsWindow(window) != 0 && GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            // Metin kutusu Sekme tuşunu kendine saklar; klavyeyle de çıkılabilsin.
            if msg.message == WM_KEYDOWN
                && msg.wParam == VK_TAB as usize
                && msg.hwnd == page.items[1]
            {
                let back = (GetKeyState(VK_SHIFT as i32) < 0) as i32;
                SetFocus(GetNextDlgTabItem(window, msg.hwnd, back));
            } else if IsDialogMessageW(window, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        for f in page.fonts {
            DeleteObject(f);
        }
        page.accepted.then_some(page.lang)
    }
}

impl Page {
    unsafe fn create(&mut self, window: HWND) {
        let child = WS_CHILD | WS_VISIBLE;
        let tab = child | WS_TABSTOP;
        let text = tab | WS_VSCROLL | WS_BORDER | (ES_MULTILINE | ES_READONLY) as u32;
        let check = tab | (BS_AUTOCHECKBOX | BS_MULTILINE) as u32;
        let button = tab | BS_PUSHBUTTON as u32;
        let kinds = [
            ("STATIC", child, 0),
            ("EDIT", text, 0),
            ("BUTTON", check, READ),
            ("BUTTON", check, RISK),
            ("BUTTON", button, ACCEPT),
            ("BUTTON", button, REJECT),
            ("BUTTON", button, LANG),
        ];
        for (slot, (class, style, id)) in self.items.iter_mut().zip(kinds) {
            *slot = unsafe {
                CreateWindowExW(
                    0,
                    wide(class).as_ptr(),
                    null(),
                    style,
                    0,
                    0,
                    0,
                    0,
                    window,
                    id as _,
                    GetModuleHandleW(null()),
                    null(),
                )
            };
        }
        unsafe {
            self.set_fonts(window);
            self.show_language(window);
        }
    }

    unsafe fn set_fonts(&mut self, window: HWND) {
        unsafe {
            let dpi = GetDpiForWindow(window) as i32;
            // Sözleşme metni 12 punto: 6502 sayılı Kanun'un 4. maddesindeki en küçük boy.
            for (slot, points) in self.fonts.iter_mut().zip([10, 12]) {
                DeleteObject(*slot);
                *slot = CreateFontW(
                    -(points * dpi / 72),
                    0,
                    0,
                    0,
                    FW_NORMAL as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    0,
                    0,
                    CLEARTYPE_QUALITY as u32,
                    0,
                    wide("Segoe UI").as_ptr(),
                );
            }
            for (i, item) in self.items.iter().enumerate() {
                SendMessageW(*item, WM_SETFONT, self.fonts[(i == 1) as usize] as usize, 1);
            }
        }
    }

    /// Dil değişince metin de değişir; önceki işaretler yeni metin için geçmez.
    unsafe fn show_language(&mut self, window: HWND) {
        let w = words(self.lang);
        let body = plain(self.lang.eula());
        unsafe {
            SetWindowTextW(window, wide(w.title).as_ptr());
            for (item, text) in self.items.iter().zip([
                w.warning,
                body.as_str(),
                w.read,
                w.risk,
                w.accept,
                w.reject,
                w.other,
            ]) {
                SetWindowTextW(*item, wide(text).as_ptr());
            }
            SendMessageW(self.items[1], EM_SETSEL, 0, 0);
            for c in [self.items[2], self.items[3]] {
                SendMessageW(c, BM_SETCHECK, 0, 0);
            }
        }
        self.update();
    }

    fn both_checked(&self) -> bool {
        [self.items[2], self.items[3]]
            .iter()
            .all(|c| unsafe { SendMessageW(*c, BM_GETCHECK, 0, 0) } == BST_CHECKED as isize)
    }

    fn update(&self) {
        unsafe { EnableWindow(self.items[4], self.both_checked() as i32) };
    }

    unsafe fn layout(&self, window: HWND) {
        unsafe {
            let mut r: RECT = std::mem::zeroed();
            GetClientRect(window, &mut r);
            let s = |v: i32| v * GetDpiForWindow(window) as i32 / 96;
            let (w, h, m) = (r.right, r.bottom, s(16));
            let inner = w - 2 * m;
            let bottom = h - m - s(32);
            let checks = bottom - s(12) - 2 * s(34);
            let place = |i: usize, x, y, w, h| {
                MoveWindow(self.items[i], x, y, w, h, 1);
            };
            place(0, m, m, inner, s(42));
            place(1, m, m + s(50), inner, checks - s(10) - (m + s(50)));
            place(2, m, checks, inner, s(34));
            place(3, m, checks + s(34), inner, s(34));
            let (bw, gap) = (s(210), s(8));
            place(6, m, bottom, s(90), s(32));
            place(5, w - m - bw, bottom, bw, s(32));
            place(4, w - m - 2 * bw - gap, bottom, bw, s(32));
        }
    }

    unsafe fn command(&mut self, window: HWND, id: usize) {
        match id {
            READ | RISK => self.update(),
            LANG => {
                self.lang = if self.lang == Lang::Tr { Lang::En } else { Lang::Tr };
                unsafe { self.show_language(window) };
            }
            // Düğme kapalı olsa da mesaj dışarıdan gelebilir; kutulara yeniden bakılır.
            ACCEPT if self.both_checked() => {
                self.accepted = true;
                unsafe { DestroyWindow(window) };
            }
            REJECT => {
                unsafe { DestroyWindow(window) };
            }
            _ => {}
        }
    }
}

unsafe extern "system" fn proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_NCCREATE {
            let c = &*(lp as *const CREATESTRUCTW);
            SetWindowLongPtrW(window, GWLP_USERDATA, c.lpCreateParams as isize);
        }
        let page = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut Page;
        if page.is_null() {
            return DefWindowProcW(window, msg, wp, lp);
        }
        match msg {
            WM_CREATE => (*page).create(window),
            WM_SIZE => (*page).layout(window),
            WM_COMMAND => (*page).command(window, wp & 0xFFFF),
            WM_DPICHANGED => {
                let r = &*(lp as *const RECT);
                (*page).set_fonts(window);
                let (w, h) = (r.right - r.left, r.bottom - r.top);
                SetWindowPos(window, null_mut(), r.left, r.top, w, h, SWP_NOZORDER);
            }
            _ => return DefWindowProcW(window, msg, wp, lp),
        }
        0
    }
}
