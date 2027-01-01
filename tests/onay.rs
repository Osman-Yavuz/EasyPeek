//! Sözleşme onayını ve DLL korumasını gerçek program üzerinde dener.
//!
//! Taşınabilir sürüm testleri her yerde çalışır; ayarlar geçici bir klasöre gider.
//! Kurulum testleri kullanıcı hesabına gerçekten kurulum yapar. Bu yüzden yalnızca
//! boş bir makinede (GitHub Actions) ve açıkça istenince çalışır:
//!   EASYPEEK_KURULUM=<kurulum.exe> EASYPEEK_ESKI_KURULUM=<eski kurulum.exe> cargo test --test onay -- --ignored
#![cfg(windows)]

use easypeek::consent::{self, EULA_VERSION, Lang, Record};
use easypeek::win::wide;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::ptr::null_mut;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const TITLES: [&str; 2] =
    ["EasyPeek: sözleşme ve risk bildirimi", "EasyPeek: agreement and risk notice"];
const READ: [&str; 2] = ["Son Kullanıcı Lisans Sözleşmesini", "I have read and accept"];
const RISK: [&str; 2] = ["Anti-cheat, oyun hesabı", "I understand and accept the anti-cheat"];
const ACCEPT: [&str; 2] = ["Kabul ediyorum", "I accept"];
const REJECT: [&str; 2] = ["Kabul etmiyorum", "I do not accept"];
const REJECTED: Option<i32> = Some(3);

/// Program tek kopya çalışır; testler de sırayla.
static TURN: Mutex<()> = Mutex::new(());
fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn wait<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "beklenen olmadı: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn text(h: HWND) -> String {
    let mut buf = [0u16; 512];
    let mut n = 0;
    unsafe {
        let (len, p) = (buf.len(), buf.as_mut_ptr() as isize);
        SendMessageTimeoutW(h, WM_GETTEXT, len, p, SMTO_ABORTIFHUNG, 1000, &mut n);
    }
    String::from_utf16_lossy(&buf[..n.min(buf.len())])
}

unsafe extern "system" fn collect(h: HWND, out: LPARAM) -> i32 {
    unsafe { (*(out as *mut Vec<HWND>)).push(h) };
    1
}

fn windows_of(pids: &[u32]) -> Vec<HWND> {
    let mut all: Vec<HWND> = vec![];
    unsafe { EnumWindows(Some(collect), &mut all as *mut _ as LPARAM) };
    all.retain(|h| {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(*h, &mut pid) };
        pids.contains(&pid) && unsafe { IsWindowVisible(*h) } != 0
    });
    all
}

/// Adı verilenlerden biriyle başlayan görünür denetim; "$" ile bitiyorsa tam eşleşmeli.
fn child(window: HWND, names: &[&str]) -> Option<HWND> {
    let mut all: Vec<HWND> = vec![];
    unsafe { EnumChildWindows(window, Some(collect), &mut all as *mut _ as LPARAM) };
    all.into_iter().find(|h| {
        let t = text(*h).replace('&', "");
        (unsafe { IsWindowVisible(*h) }) != 0
            && names.iter().any(|n| match n.strip_suffix('$') {
                Some(whole) => t == whole,
                None => t.starts_with(n),
            })
    })
}

fn click(window: HWND, names: &[&str]) {
    let h = child(window, names).unwrap_or_else(|| panic!("düğme yok: {names:?}"));
    unsafe { PostMessageW(h, BM_CLICK, 0, 0) };
    std::thread::sleep(Duration::from_millis(150));
}

fn enabled(window: HWND, names: &[&str]) -> bool {
    child(window, names).is_some_and(|h| unsafe { IsWindowEnabled(h) } != 0)
}

fn snapshot<T: Copy>(
    flags: u32,
    pid: u32,
    mut e: T,
    first: unsafe extern "system" fn(HANDLE, *mut T) -> i32,
    next: unsafe extern "system" fn(HANDLE, *mut T) -> i32,
) -> Vec<T> {
    let mut out = vec![];
    unsafe {
        let s = CreateToolhelp32Snapshot(flags, pid);
        let mut ok = first(s, &mut e);
        while ok != 0 {
            out.push(e);
            ok = next(s, &mut e);
        }
        CloseHandle(s);
    }
    out
}

fn name(buf: &[u16]) -> String {
    String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0).unwrap_or(buf.len())])
}

fn processes() -> Vec<PROCESSENTRY32W> {
    let mut e: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    e.dwSize = size_of::<PROCESSENTRY32W>() as u32;
    snapshot(TH32CS_SNAPPROCESS, 0, e, Process32FirstW, Process32NextW)
}

/// Klavye kancasının thread'i var mı? Kanca yalnızca o thread'de kurulur.
fn listens(pid: u32) -> bool {
    let mut e: THREADENTRY32 = unsafe { std::mem::zeroed() };
    e.dwSize = size_of::<THREADENTRY32>() as u32;
    snapshot(TH32CS_SNAPTHREAD, 0, e, Thread32First, Thread32Next)
        .iter()
        .filter(|t| t.th32OwnerProcessID == pid)
        .any(|t| unsafe {
            let h = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, t.th32ThreadID);
            let mut p = null_mut();
            let ok = GetThreadDescription(h, &mut p) >= 0 && !p.is_null();
            CloseHandle(h);
            ok && {
                let n = (0..).take_while(|i| *p.add(*i) != 0).count();
                let found = String::from_utf16_lossy(std::slice::from_raw_parts(p, n)) == "klavye";
                LocalFree(p as _);
                found
            }
        })
}

fn registry(key: &str, value: &str) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut size = size_of_val(&buf) as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(value).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr() as _,
            &mut size,
        )
    };
    (r == 0).then(|| name(&buf))
}

fn autostart() -> Option<String> {
    registry(r"Software\Microsoft\Windows\CurrentVersion\Run", "EasyPeek")
}

/// Yalnızca boş test makinesindeki kurulum testi kullanır.
fn set_autostart(command: &str) {
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let add = ["add", key, "/v", "EasyPeek", "/t", "REG_SZ", "/f", "/d", command];
    assert!(Command::new("reg").args(add).status().unwrap().success());
}

struct Portable {
    child: Child,
    dir: PathBuf,
}

impl Portable {
    fn folder(test: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("easypeek-onay-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("veri")).unwrap();
        fs::copy(env!("CARGO_BIN_EXE_EasyPeek"), d.join("EasyPeek.exe")).unwrap();
        d
    }
    fn start(dir: &Path, args: &[&str]) -> Self {
        let child = Command::new(dir.join("EasyPeek.exe"))
            .args(args)
            .env("APPDATA", dir.join("veri"))
            .current_dir(dir)
            .spawn()
            .unwrap();
        Portable { child, dir: dir.into() }
    }
    fn record(&self) -> PathBuf {
        consent::path(Some(&self.dir.join("veri"))).unwrap()
    }
    fn dialog(&mut self) -> HWND {
        let pid = self.child.id();
        wait("onay penceresi", || {
            assert!(self.child.try_wait().unwrap().is_none(), "program onay sormadan kapandı");
            windows_of(&[pid]).into_iter().find(|h| TITLES.contains(&text(*h).as_str()))
        })
    }
    /// Onaydan önce ne dosya, ne başlangıç kaydı, ne de klavye dinleyicisi olmalı.
    fn untouched(&self) {
        assert_eq!(fs::read_dir(self.dir.join("veri")).unwrap().count(), 0, "dosya oluştu");
        assert!(!listens(self.child.id()), "onaydan önce klavye dinleniyor");
    }
    fn running(&self) {
        wait("programın çalışması", || listens(self.child.id()).then_some(()));
    }
    fn exit_code(&mut self) -> Option<i32> {
        wait("programın kapanması", || self.child.try_wait().unwrap()).code()
    }
}

impl Drop for Portable {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// 1 ve 7: iki kutu işaretlenip kabul edilir; ikinci açılışta yeniden sorulmaz.
#[test]
fn accepting_both_starts_the_program_and_is_remembered() {
    let _t = turn();
    let dir = Portable::folder("kabul");
    let mut p = Portable::start(&dir, &["--gizli"]);
    let w = p.dialog();
    p.untouched();
    click(w, &READ);
    click(w, &RISK);
    assert!(enabled(w, &ACCEPT));
    click(w, &ACCEPT);
    p.running();
    assert!(consent::given(&p.record()));

    p.child.kill().unwrap();
    p.child.wait().unwrap();
    p.child = Command::new(dir.join("EasyPeek.exe"))
        .arg("--gizli")
        .env("APPDATA", dir.join("veri"))
        .spawn()
        .unwrap();
    p.running();
    let asked = windows_of(&[p.child.id()]).iter().any(|h| TITLES.contains(&text(*h).as_str()));
    assert!(!asked, "ikinci açılışta yeniden soruldu");
}

/// 2, 3, 4: eksik onayla devam edilemez, dışarıdan gönderilen mesajla da.
#[test]
fn incomplete_consent_cannot_continue() {
    let _t = turn();
    for boxes in [vec![], vec![READ], vec![RISK]] {
        let mut p = Portable::start(&Portable::folder("eksik"), &[]);
        let w = p.dialog();
        for b in &boxes {
            click(w, b);
        }
        assert!(!enabled(w, &ACCEPT), "{boxes:?}");
        click(w, &ACCEPT);
        unsafe { SendMessageW(w, WM_COMMAND, IDOK as usize, 0) };
        assert_eq!(p.dialog(), w, "pencere kapandı: {boxes:?}");
        p.untouched();
    }
}

/// Dil değişince metin değişir, önceki işaretler geçmez.
#[test]
fn changing_the_language_clears_the_boxes() {
    let _t = turn();
    let mut p = Portable::start(&Portable::folder("dil"), &[]);
    let w = p.dialog();
    let before = text(w);
    click(w, &READ);
    click(w, &RISK);
    assert!(enabled(w, &ACCEPT));
    click(w, &["English", "Türkçe"]);
    assert_ne!(text(w), before);
    assert!(!enabled(w, &ACCEPT));
}

/// 5: ret, programı hiçbir iz bırakmadan kapatır ve kendini silmez.
#[test]
fn rejecting_leaves_nothing_behind() {
    let _t = turn();
    let before = autostart();
    for close in [false, true] {
        let mut p = Portable::start(&Portable::folder("ret"), &[]);
        let w = p.dialog();
        click(w, &READ);
        click(w, &RISK);
        if close {
            unsafe { PostMessageW(w, WM_CLOSE, 0, 0) };
        } else {
            click(w, &REJECT);
        }
        assert_eq!(p.exit_code(), REJECTED);
        assert_eq!(fs::read_dir(p.dir.join("veri")).unwrap().count(), 0);
        assert_eq!(fs::read_dir(&p.dir).unwrap().count(), 2, "yalnızca program ve veri klasörü");
        assert_eq!(autostart(), before);
    }
}

/// 9: sözleşme sürümü ya da metni değişince yeniden sorulur.
#[test]
fn a_changed_agreement_is_asked_again() {
    let _t = turn();
    let old = [
        Record { eula_version: "0.9".into(), ..Record::new(Lang::Tr) },
        Record { eula_sha256: "0".repeat(64), ..Record::new(Lang::Tr) },
    ];
    for r in old {
        let dir = Portable::folder("surum");
        consent::store(&consent::path(Some(&dir.join("veri"))).unwrap(), &r).unwrap();
        let mut p = Portable::start(&dir, &["--gizli"]);
        p.dialog();
        assert!(!listens(p.child.id()));
    }
}

/// 11: komut satırı, yanına konan dosya ya da bozuk kayıt onayın yerine geçmez.
#[test]
fn consent_cannot_be_bypassed() {
    let _t = turn();
    let args =
        ["--gizli", "--devral", "--kabul", "--accept", "--accept-eula", "/SILENT", "/VERYSILENT"];
    let mut p = Portable::start(&Portable::folder("arg"), &args);
    p.dialog();
    p.untouched();
    drop(p);

    let dir = Portable::folder("yan");
    consent::store(&dir.join(consent::FILE), &Record::new(Lang::Tr)).unwrap();
    fs::write(dir.join("easypeek.toml"), "accepted = true\nenabled = true\n").unwrap();
    let mut p = Portable::start(&dir, &["--gizli"]);
    p.dialog();
    p.untouched();
    drop(p);

    let dir = Portable::folder("bozuk");
    fs::create_dir_all(dir.join("veri/EasyPeek")).unwrap();
    let text = format!("eula_version = \"{EULA_VERSION}\"\nmechanism = 1\n");
    fs::write(dir.join("veri/EasyPeek").join(consent::FILE), text).unwrap();
    let mut p = Portable::start(&dir, &["--gizli"]);
    p.dialog();
    assert!(!listens(p.child.id()));
}

fn modules(pid: u32) -> Vec<PathBuf> {
    let mut e: MODULEENTRY32W = unsafe { std::mem::zeroed() };
    e.dwSize = size_of::<MODULEENTRY32W>() as u32;
    let list = snapshot(TH32CS_SNAPMODULE, pid, e, Module32FirstW, Module32NextW);
    list.iter().map(|m| PathBuf::from(name(&m.szExePath))).collect()
}

/// Programın yanına konan DLL'ler yüklenmez. Sahte dosyalar zararsızdır: programın
/// ilk çalışmada yüklediği her Windows DLL'inin kopyası. Sonra hangi klasörden
/// yüklendiklerine bakılır.
#[test]
fn dlls_next_to_the_program_are_ignored() {
    let _t = turn();
    let dir = Portable::folder("dll");
    consent::store(&consent::path(Some(&dir.join("veri"))).unwrap(), &Record::new(Lang::Tr))
        .unwrap();
    // Ekran kartı olmayan test makinesinde pencere açılmaz; orada yalnızca gizli başlatılır.
    let args: &[&str] = if std::env::var("CI").is_ok() { &["--gizli"] } else { &[] };
    let load = || {
        let p = Portable::start(&dir, args);
        p.running();
        std::thread::sleep(Duration::from_secs(2));
        let m = modules(p.child.id());
        // Klasör ikinci deneme için kalsın.
        let mut p = std::mem::ManuallyDrop::new(p);
        p.child.kill().unwrap();
        p.child.wait().unwrap();
        m
    };
    let mut planted = 0;
    for dll in
        load().iter().filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll")))
    {
        planted += fs::copy(dll, dir.join(dll.file_name().unwrap())).is_ok() as u32;
    }
    assert!(planted > 20, "yalnızca {planted} deneme dosyası kopyalandı");
    let folder = dir.file_name().unwrap().to_string_lossy().to_lowercase();
    let bad: Vec<_> = load()
        .into_iter()
        .map(|p| p.to_string_lossy().to_lowercase())
        .filter(|p| p.contains(&folder) && p.ends_with(".dll"))
        .collect();
    println!("{planted} sahte DLL denendi, yüklenen: {bad:?}");
    let _ = fs::remove_dir_all(&dir);
    assert!(bad.is_empty(), "program klasöründen yüklendi: {bad:?}");
}

// ---- Kurulum programı ----

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{A6B0B1F2-6B0C-4C5B-9B52-6D1B1E7E5A41}_is1";
const NEXT: [&str; 2] = ["Kur$", "Install$"];
const TASKS: [&str; 2] = ["Sonraki$", "Next$"];
const FINISH: [&str; 2] = ["Bitti$", "Finish$"];
const CANCEL: [&str; 2] = ["İptal$", "Cancel$"];

fn kill(pid: u32) {
    unsafe {
        let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
        TerminateProcess(h, 1);
        CloseHandle(h);
    }
}

struct Setup(Child);

fn given(var: &str) -> PathBuf {
    PathBuf::from(std::env::var(var).unwrap_or_else(|_| panic!("{var} gerekli")))
}

/// Kurulumun bilgisayarda bırakabileceği her şey.
#[derive(Debug, PartialEq)]
struct Trace {
    program: Vec<(String, u64)>,
    settings: Vec<(String, String)>,
    shortcut: bool,
    desktop: bool,
    uninstall: Option<String>,
    autostart: Option<String>,
    processes: usize,
    temp: usize,
}

fn known(var: &str) -> PathBuf {
    PathBuf::from(std::env::var(var).unwrap())
}

fn start_menu() -> PathBuf {
    known("APPDATA").join(r"Microsoft\Windows\Start Menu\Programs\EasyPeek.lnk")
}

fn desktop() -> PathBuf {
    known("USERPROFILE").join(r"Desktop\EasyPeek.lnk")
}

/// Kısayolun açtığı dosya.
fn target(link: &Path) -> String {
    let script = format!(
        "(New-Object -ComObject WScript.Shell).CreateShortcut('{}').TargetPath",
        link.display()
    );
    let out =
        Command::new("powershell").args(["-NoProfile", "-Command", &script]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_lowercase()
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut f: Vec<_> =
        fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    f.sort();
    f
}

fn trace() -> Trace {
    let short = |p: &Path| p.file_name().unwrap().to_string_lossy().into_owned();
    Trace {
        program: files(&known("LOCALAPPDATA").join("Programs/EasyPeek"))
            .iter()
            .map(|p| (short(p), p.metadata().unwrap().len()))
            .collect(),
        settings: files(&known("APPDATA").join("EasyPeek"))
            .iter()
            .map(|p| (short(p), fs::read_to_string(p).unwrap()))
            .collect(),
        shortcut: start_menu().exists(),
        desktop: desktop().exists(),
        uninstall: registry(UNINSTALL, "UninstallString"),
        autostart: autostart(),
        processes: processes()
            .iter()
            .filter(|p| name(&p.szExeFile).to_lowercase().starts_with("easypeek"))
            .count(),
        temp: files(&std::env::temp_dir()).iter().filter(|p| short(p).starts_with("is-")).count(),
    }
}

/// Adında EasyPeek geçen hizmet, sürücü ya da zamanlanmış görev.
fn background_items() -> Vec<String> {
    let list = |exe: &str, args: &[&str]| {
        let out = Command::new(exe).args(args).output().unwrap();
        assert!(out.status.success() && out.stdout.len() > 1000, "{exe} listeyi vermedi");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let all = list("sc", &["query", "type=", "all", "state=", "all", "bufsize=", "262144"])
        + &list("schtasks", &["/query", "/fo", "csv", "/nh"]);
    all.lines().filter(|l| l.to_lowercase().contains("easypeek")).map(String::from).collect()
}

fn untouched(clean: &Trace, what: &str) {
    assert_eq!(&trace(), clean, "{what}");
    assert!(background_items().is_empty(), "{what}: {:?}", background_items());
}

impl Setup {
    fn start(args: &[&str]) -> Self {
        Self::run(&given("EASYPEEK_KURULUM"), args)
    }
    fn run(exe: &Path, args: &[&str]) -> Self {
        assert!(std::env::var("CI").is_ok(), "yalnızca boş bir test makinesinde çalıştır");
        // Dil sorusu açılmasın; onay sayfası bundan etkilenmez.
        Setup(Command::new(exe).arg("/LANG=tr").args(args).spawn().unwrap())
    }
    /// Kurulum programı kendini geçici bir alt süreçte çalıştırır.
    fn pids(&self) -> Vec<u32> {
        let mut out = vec![self.0.id()];
        let all = processes();
        for _ in 0..3 {
            for p in &all {
                if out.contains(&p.th32ParentProcessID) && !out.contains(&p.th32ProcessID) {
                    out.push(p.th32ProcessID);
                }
            }
        }
        out
    }
    fn page(&self, button: &[&str]) -> HWND {
        wait(&format!("{button:?} sayfası"), || {
            windows_of(&self.pids()).into_iter().find(|h| child(*h, button).is_some())
        })
    }
    fn end(&mut self) -> i32 {
        let code = wait("kurulumun kapanması", || self.0.try_wait().unwrap()).code().unwrap();
        // Alt süreç geçici klasörünü ana süreçten hemen sonra siler.
        std::thread::sleep(Duration::from_millis(500));
        code
    }
    fn message_ok(&self) {
        let w = wait("bilgi kutusu", || {
            windows_of(&self.pids())
                .into_iter()
                .find(|h| child(*h, &["Tamam", "OK"]).is_some() && child(*h, &REJECT).is_none())
        });
        click(w, &["Tamam", "OK"]);
    }
    fn reject(&mut self) {
        let w = self.page(&REJECT);
        click(w, &REJECT);
        self.message_ok();
        assert_ne!(self.end(), 0);
    }
    fn install(&mut self) {
        let w = self.page(&ACCEPT);
        click(w, &READ);
        click(w, &RISK);
        assert!(enabled(w, &ACCEPT));
        click(w, &ACCEPT);
        // Seçenek sayfası v0.1.2 ile geldi; eski kurulum onu göstermez.
        let w = self.page(&[TASKS, NEXT].concat());
        if child(w, &TASKS).is_some() {
            click(w, &TASKS);
        }
        click(self.page(&NEXT), &NEXT);
        let w = self.page(&FINISH);
        click(w, &FINISH);
        assert_eq!(self.end(), 0);
        // Son sayfadaki "çalıştır" kutusu işaretli gelir; açılan programı kapat.
        let pid = wait("kurulan programın açılması", || {
            let all = processes();
            all.iter().find(|p| name(&p.szExeFile) == "EasyPeek.exe").map(|p| p.th32ProcessID)
        });
        wait("yeniden sorulmadan çalışması", || listens(pid).then_some(()));
        kill(pid);
        wait("programın kapanması", || (trace().processes == 0).then_some(()));
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        for pid in self.pids() {
            kill(pid);
        }
        let _ = self.0.wait();
    }
}

/// 1-6, 8, 10, 12 ve kaldırma. Tek test, çünkü her adım öncekinin bıraktığı duruma bakar.
#[test]
#[ignore = "gerçekten kurulum yapar; EASYPEEK_KURULUM ve boş bir makine ister"]
fn the_installer_needs_consent_and_leaves_no_trace_without_it() {
    let _t = turn();
    let clean = trace();
    let empty = clean.program.is_empty() && clean.settings.is_empty() && !clean.shortcut;
    assert!(empty && clean.uninstall.is_none(), "makine boş değil: {clean:?}");

    // 2, 3, 4: eksik onay.
    for boxes in [vec![], vec![READ], vec![RISK]] {
        let mut s = Setup::start(&[]);
        let w = s.page(&ACCEPT);
        for b in &boxes {
            click(w, b);
        }
        assert!(!enabled(w, &ACCEPT), "{boxes:?}");
        click(w, &ACCEPT);
        assert!(child(w, &REJECT).is_some(), "sayfa geçildi: {boxes:?}");
        // 5: ret.
        s.reject();
        untouched(&clean, &format!("{boxes:?}"));
    }

    // 6: kabulden sonra yarıda iptal.
    let mut s = Setup::start(&[]);
    let w = s.page(&ACCEPT);
    click(w, &READ);
    click(w, &RISK);
    click(w, &ACCEPT);
    click(s.page(&TASKS), &TASKS);
    let w = s.page(&NEXT);
    wait("iptal düğmesi", || child(w, &CANCEL));
    click(w, &CANCEL);
    let ask = wait("iptal sorusu", || {
        windows_of(&s.pids()).into_iter().find(|h| child(*h, &["Evet", "Yes"]).is_some())
    });
    click(ask, &["Evet", "Yes"]);
    assert_ne!(s.end(), 0);
    untouched(&clean, "yarıda iptal");

    // 10: sessiz kurulum parametreleri.
    for args in [
        vec!["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"],
        vec!["/SILENT", "/SUPPRESSMSGBOXES", "/SP-", "/NOCANCEL"],
        vec!["/VERYSILENT", "/SUPPRESSMSGBOXES", "/CURRENTUSER", "/ACCEPT", "/KABUL=1"],
    ] {
        assert_ne!(Setup::start(&args).end(), 0, "{args:?}");
        untouched(&clean, &format!("{args:?}"));
    }

    // 1: iki kutu ve kabul.
    Setup::start(&[]).install();
    let first = trace();
    assert!(first.program.iter().any(|(n, _)| n == "EasyPeek.exe"));
    assert!(first.shortcut && first.desktop && first.uninstall.is_some());
    let exe = known("LOCALAPPDATA").join(r"Programs\EasyPeek\EasyPeek.exe");
    for link in [start_menu(), desktop()] {
        assert_eq!(target(&link), exe.to_string_lossy().to_lowercase());
    }
    assert_eq!((&first.autostart, first.processes, first.temp), (&None, 0, clean.temp));
    assert!(background_items().is_empty(), "{:?}", background_items());
    let record = consent::path(Some(&known("APPDATA"))).unwrap();
    assert!(consent::given(&record), "kurulumun yazdığı onay geçerli değil: {first:?}");

    // Kurulan program yeniden sormaz. Eski yeri gösteren başlangıç kaydını da düzeltir.
    let app = known("LOCALAPPDATA").join(r"Programs\EasyPeek\EasyPeek.exe");
    set_autostart(r#""C:\eski yer\EasyPeek.exe" --gizli"#);
    let mut run = Command::new(&app).arg("--gizli").spawn().unwrap();
    wait("kurulan programın çalışması", || listens(run.id()).then_some(()));
    let command = format!("\"{}\" --gizli", app.display());
    wait("başlangıç kaydının düzelmesi", || (autostart()? == command).then_some(()));
    run.kill().unwrap();
    run.wait().unwrap();

    // 12: güncellemede ret; program, ayarlar ve eski onay aynen kalır.
    fs::write(record.with_file_name("easypeek.toml"), "games = [\"oyun.exe\"]\n").unwrap();
    let before = trace();
    Setup::start(&[]).reject();
    assert_eq!(trace(), before, "güncelleme reddedildi");

    // 8: aynı sürüm yeniden kurulur; ayarlar kalır.
    Setup::start(&[]).install();
    let again = trace();
    assert!(again.settings.contains(&("easypeek.toml".into(), "games = [\"oyun.exe\"]\n".into())));
    assert!(consent::given(&record));
    assert!(again.shortcut && again.desktop);
    assert_eq!(again.autostart.as_ref(), Some(&command), "programda açılan ayar kapandı");

    the_options_do_what_they_say(&command);

    // Kaldırma: program, onay ve başlangıç kaydı gider, ayarlar sessiz kaldırmada durur.
    let un = first.uninstall.unwrap().trim_matches('"').to_string();
    Command::new(un).args(["/VERYSILENT", "/SUPPRESSMSGBOXES"]).status().unwrap();
    wait("kaldırma", || trace().program.is_empty().then_some(()));
    let after = trace();
    assert!(!after.shortcut && !after.desktop && after.uninstall.is_none());
    assert_eq!(after.autostart, None);
    assert_eq!(after.settings.len(), 1, "{after:?}");

    updates_from_the_previous_release();
}

/// Kısayol ve başlangıç seçenekleri. Kutular her kurulumda şu anki durumu gösterir, bu yüzden
/// hiçbir şeye dokunmadan "Sonraki" demek hiçbir şeyi değiştirmez.
fn the_options_do_what_they_say(command: &str) {
    let state = || {
        let t = trace();
        (t.desktop, t.shortcut, t.autostart)
    };
    let on = Some(command.to_string());

    Setup::start(&["/MERGETASKS=!masaustu,!menu,!acilis"]).install();
    assert_eq!(state(), (false, false, None), "hepsi kapatıldı");
    Setup::start(&[]).install();
    assert_eq!(state(), (false, false, None), "kapatılanlar kendiliğinden geri geldi");

    Setup::start(&["/MERGETASKS=masaustu_yok,menu_yok,acilis_yok"]).install();
    assert_eq!(state(), (true, true, on.clone()), "hepsi açıldı");
    Setup::start(&[]).install();
    assert_eq!(state(), (true, true, on.clone()), "açılanlar kendiliğinden gitti");

    // Kullanıcının sildiği kısayol güncellemeyle geri gelmez, diğerleri kalır.
    fs::remove_file(desktop()).unwrap();
    Setup::start(&[]).install();
    assert_eq!(state(), (false, true, on));
    Setup::start(&["/MERGETASKS=masaustu_yok"]).install();

    // Masaüstü kısayolu ve Windows'un açılışta çalıştıracağı komut gerçekten programı açar.
    let (exe, arg) = command.strip_prefix('"').unwrap().split_once("\" ").unwrap();
    let mut run = Command::new(exe).arg(arg).spawn().unwrap();
    wait("açılış komutu", || listens(run.id()).then_some(()));
    run.kill().unwrap();
    run.wait().unwrap();
    wait("programın kapanması", || (trace().processes == 0).then_some(()));
    Command::new("explorer").arg(desktop()).status().unwrap();
    let pid = wait("masaüstü kısayolu", || {
        processes().iter().find(|p| name(&p.szExeFile) == "EasyPeek.exe").map(|p| p.th32ProcessID)
    });
    wait("kısayolla açılan program", || listens(pid).then_some(()));
    kill(pid);
    wait("programın kapanması", || (trace().processes == 0).then_some(()));
}

/// Yayınlanmış eski sürümden gerçek güncelleme: program yenilenir, ayarlar harfi harfine
/// kalır, yandaki eski kurulum dosyaları silinir, başka hiçbir dosyaya dokunulmaz.
fn updates_from_the_previous_release() {
    let (old, new) = (given("EASYPEEK_ESKI_KURULUM"), given("EASYPEEK_KURULUM"));
    let dir = Portable::folder("indirilenler");
    let put = |from: &Path, to: &str| {
        fs::copy(from, dir.join(to)).unwrap();
        dir.join(to)
    };
    let first = put(&old, "EasyPeek-Kurulum-x64.exe");
    Setup::run(&first, &[]).install();
    let app = known("LOCALAPPDATA").join(r"Programs\EasyPeek\EasyPeek.exe");
    let before = fs::read(&app).unwrap();
    let settings = known("APPDATA").join(r"EasyPeek\easypeek.toml");
    let mine = "close_to_tray = false\ngames = [\"oyun.exe\"]\n\n[[pairs]]\na = 30\nb = 32\nmode = \"neutral\"\n";
    fs::write(&settings, mine).unwrap();

    put(&old, "EasyPeek-Kurulum-x64(1).exe");
    for other in ["EasyPeek-Kurulum-x64 yedek.exe", "EasyPeek-Kurulum-x64 (a).exe", "baska.exe"] {
        put(&old, other);
    }
    put(&new, "EasyPeek-Kurulum-x64 (3).exe");
    fs::write(dir.join("EasyPeek-Kurulum-x64 (4).exe"), "sürümü yok").unwrap();
    let latest = put(&new, "EasyPeek-Kurulum-x64 (2).exe");
    let all = files(&dir);

    // Reddedilirse eski kurulum dosyaları da durur.
    Setup::run(&latest, &[]).reject();
    assert_eq!(files(&dir), all);

    // Kutunun işareti kaldırılırsa hiçbir dosya silinmez.
    Setup::run(&latest, &["/MERGETASKS=!eskiler"]).install();
    assert_eq!(files(&dir), all);
    assert_ne!(fs::read(&app).unwrap(), before, "program yenilenmedi");
    let t = trace();
    assert!(t.desktop && t.shortcut && t.autostart.is_none(), "{t:?}");
    assert_eq!(fs::read_to_string(&settings).unwrap(), mine);

    Setup::run(&latest, &[]).install();
    let gone = [first, dir.join("EasyPeek-Kurulum-x64(1).exe")];
    let left: Vec<_> = all.into_iter().filter(|p| !gone.contains(p)).collect();
    assert_eq!(files(&dir), left);
    assert_eq!(fs::read_to_string(&settings).unwrap(), mine);
    assert!(consent::given(&settings.with_file_name(consent::FILE)));
}
