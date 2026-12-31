//! Gerçek Windows girdi yolunda test. Açık pencereyi etkilememek için F13/F14 kullanır.
//! Çalıştırma: cargo test --features accept-injected --test e2e
#![cfg(feature = "accept-injected")]

use easypeek::config::Config;
use easypeek::engine::{Mode, Pair};
use easypeek::hook::{self, Cmd};
use std::time::{Duration, Instant};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

const A: u16 = 0x64;
const B: u16 = 0x65;

fn press(scan: u16, down: bool) {
    let mut i: INPUT = unsafe { std::mem::zeroed() };
    i.r#type = INPUT_KEYBOARD;
    let up = if down { 0 } else { KEYEVENTF_KEYUP };
    i.Anonymous.ki = KEYBDINPUT {
        wVk: 0,
        wScan: scan,
        dwFlags: KEYEVENTF_SCANCODE | up,
        time: 0,
        dwExtraInfo: 0,
    };
    assert_eq!(unsafe { SendInput(1, &i, size_of::<INPUT>() as i32) }, 1, "girdi gönderilemedi");
}

fn seen() -> [bool; 2] {
    [VK_F13, VK_F14].map(|vk| unsafe { GetAsyncKeyState(vk as i32) } < 0)
}

/// Windows'un gördüğü durum beklenene ulaşana kadar geçen süre.
fn expect(want: [bool; 2], what: &str) -> Duration {
    let t = Instant::now();
    while seen() != want {
        assert!(
            t.elapsed() < Duration::from_secs(1),
            "{what}: beklenen {want:?}, görülen {:?}",
            seen()
        );
        std::hint::spin_loop();
    }
    t.elapsed()
}

#[test]
fn windows_sees_the_resolved_keys() {
    let mut c = Config {
        enabled: true,
        // Hangi pencere önde olursa olsun etkin olsun.
        games: easypeek::win::foreground()
            .exe
            .into_iter()
            .chain(easypeek::win::running_programs())
            .collect(),
        pairs: vec![Pair { a: A, b: B, mode: Mode::LastWins }],
        ..Config::default()
    };
    let (h, _events) = hook::start(c.clone());

    press(A, true);
    expect([true, false], "tek tuş");
    press(B, true);
    expect([false, true], "son basılan kazanır");
    press(B, false);
    expect([true, false], "basılı kalana dön");
    press(A, false);
    expect([false, false], "hepsi bırakıldı");

    c.pairs[0].mode = Mode::Neutral;
    h.send(Cmd::Config(c.clone()));
    std::thread::sleep(Duration::from_millis(100));
    press(A, true);
    press(B, true);
    expect([false, false], "ikisi birden: dur");
    press(B, false);
    press(A, false);
    expect([false, false], "nötr sonrası temiz");

    h.send(Cmd::Toggle);
    std::thread::sleep(Duration::from_millis(100));
    press(A, true);
    press(B, true);
    expect([true, true], "kapalıyken karışmaz");
    press(A, false);
    press(B, false);
    expect([false, false], "kapalıyken temiz");

    // Listede olmayan programda hiç karışmaz; oyun listeye dönünce yeniden çalışır.
    h.send(Cmd::Config(Config { games: vec![], ..c.clone() }));
    std::thread::sleep(Duration::from_millis(100));
    press(A, true);
    press(B, true);
    expect([true, true], "listede değilken karışmaz");
    press(A, false);
    press(B, false);
    expect([false, false], "listede değilken temiz");

    // Gecikme ve hızlı basışta takılma.
    c.pairs[0].mode = Mode::LastWins;
    h.send(Cmd::Config(c));
    std::thread::sleep(Duration::from_millis(100));
    let mut times = vec![];
    for _ in 0..500 {
        press(A, true);
        let t = Instant::now();
        press(B, true);
        expect([false, true], "hızlı geçiş");
        times.push(t.elapsed());
        press(A, false);
        press(B, false);
        expect([false, false], "takılı tuş kalmadı");
    }
    times.sort();
    println!(
        "geçiş süresi: ortanca {:?}, p99 {:?}, en kötü {:?}",
        times[250], times[495], times[499]
    );
}
