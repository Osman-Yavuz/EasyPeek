//! Yeni sürüm var mı? Açılışta GitHub'a bir kez sorulur, hiçbir şey indirilmez ve
//! çalıştırılmaz. Cevaptan yalnızca sürüm numarası okunur; indirme adresi sabittir.

use crate::win::wide;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const HOST: &str = "github.com";
const LATEST: &str = "/Osman-Yavuz/EasyPeek/releases/latest";
const TAG: &str = "https://github.com/Osman-Yavuz/EasyPeek/releases/tag/v";
const DOWNLOAD: &str =
    "https://github.com/Osman-Yavuz/EasyPeek/releases/latest/download/EasyPeek-Kurulum-x64.exe";
const TIMEOUT_MS: i32 = 10_000;

pub type Version = [u32; 3];

/// Bu programdan yeni bir sürüm varsa numarası. Ağ yoksa ya da cevap anlaşılmazsa `None`.
/// Saniyeler sürebilir; arayüzün dışında bir thread'de çağrılmalı.
pub fn check() -> Option<Version> {
    let latest = from_redirect(&redirect_of_latest()?)?;
    is_newer(latest, version(env!("CARGO_PKG_VERSION"))?).then_some(latest)
}

/// Kurulum dosyasını kullanıcının kendi tarayıcısında indirir.
pub fn open_download() -> bool {
    let (verb, url) = (wide("open"), wide(DOWNLOAD));
    let r = unsafe {
        ShellExecuteW(null_mut(), verb.as_ptr(), url.as_ptr(), null(), null(), SW_SHOWNORMAL)
    };
    r as isize > 32
}

fn is_newer(latest: Version, mine: Version) -> bool {
    latest > mine
}

/// Yalnızca `1.2.3` biçimi; başka hiçbir karakter kabul edilmez.
fn version(text: &str) -> Option<Version> {
    let part =
        |s: &str| s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse::<u32>().ok()).flatten();
    let parts: Option<Vec<u32>> = text.split('.').map(part).collect();
    parts?.try_into().ok()
}

/// İşi bitince kapanan WinHTTP tutamacı.
struct Net(*mut core::ffi::c_void);

impl Net {
    fn new(h: *mut core::ffi::c_void) -> Option<Self> {
        (!h.is_null()).then_some(Net(h))
    }
}

impl Drop for Net {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// GitHub son sürümün sayfasına yönlendirir. Yönlendirme izlenmez, yalnızca adresi okunur.
/// Çerez, hesap ya da bu bilgisayara ait bir bilgi gönderilmez. Sertifikayı Windows doğrular.
fn redirect_of_latest() -> Option<String> {
    let (agent, host, verb, path) = (wide("EasyPeek"), wide(HOST), wide("HEAD"), wide(LATEST));
    unsafe {
        let session = Net::new(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS);
        let connection =
            Net::new(WinHttpConnect(session.0, host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0))?;
        let request = Net::new(WinHttpOpenRequest(
            connection.0,
            verb.as_ptr(),
            path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let off = WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES;
        let ok = WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            &off as *const u32 as _,
            size_of::<u32>() as u32,
        ) != 0
            && WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(request.0, null_mut()) != 0;
        // Daha uzun bir adres beklenen biçimde olamaz; sığmazsa çağrı başarısız olur.
        let mut buf = [0u16; 256];
        let mut bytes = size_of_val(&buf) as u32;
        let read = ok
            && WinHttpQueryHeaders(
                request.0,
                WINHTTP_QUERY_LOCATION,
                null(),
                buf.as_mut_ptr() as _,
                &mut bytes,
                null_mut(),
            ) != 0;
        read.then(|| String::from_utf16_lossy(&buf[..(bytes as usize / 2).min(buf.len())]))
    }
}

/// Yönlendirme adresindeki sürüm. Beklenen adrese birebir uymayan her şey yok sayılır.
fn from_redirect(location: &str) -> Option<Version> {
    version(location.strip_prefix(TAG)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_version_from_the_redirect() {
        assert_eq!(from_redirect(&format!("{TAG}0.1.2")), Some([0, 1, 2]));
        assert_eq!(from_redirect(&format!("{TAG}12.0.345")), Some([12, 0, 345]));
    }

    #[test]
    fn anything_unexpected_is_ignored() {
        for tail in [
            "",
            "1.2",
            "1.2.3.4",
            "1.2.3-beta",
            "1.2.x",
            "+1.2.3",
            " 1.2.3",
            "1..3",
            "1.2.99999999999",
        ] {
            assert_eq!(from_redirect(&format!("{TAG}{tail}")), None, "{tail}");
        }
        for url in [
            "",
            "https://github.com/login",
            "http://github.com/Osman-Yavuz/EasyPeek/releases/tag/v9.9.9",
            "https://github.com.ornek.com/Osman-Yavuz/EasyPeek/releases/tag/v9.9.9",
            "https://github.com/baskasi/EasyPeek/releases/tag/v9.9.9",
        ] {
            assert_eq!(from_redirect(url), None, "{url}");
        }
    }

    #[test]
    fn only_a_higher_version_is_an_update() {
        assert!(is_newer([0, 1, 10], [0, 1, 9]));
        assert!(is_newer([1, 0, 0], [0, 9, 9]));
        assert!(!is_newer([0, 1, 2], [0, 1, 2]));
        assert!(!is_newer([0, 1, 1], [0, 1, 2]));
    }

    #[test]
    fn this_program_has_a_readable_version() {
        assert!(version(env!("CARGO_PKG_VERSION")).is_some());
    }
}
