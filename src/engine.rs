//! Karşıt tuş (SOCD) motoru. İşletim sistemini bilmez; yalnızca karar verir.
//!
//! Değişmez kural: `out` her zaman `held` kümesinin alt kümesidir. Yani oyuna,
//! fiziksel olarak basılı olmayan bir tuş asla basılı gösterilmez.

use serde::{Deserialize, Serialize};

/// Tarama kodu; uzatılmış tuşlarda (ok tuşları gibi) `EXTENDED` biti eklidir.
pub type Key = u16;
pub const EXTENDED: Key = 0x100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    LastWins,
    FirstWins,
    Neutral,
    PreferA,
    PreferB,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pair {
    pub a: Key,
    pub b: Key,
    pub mode: Mode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub key: Key,
    pub down: bool,
}

/// `pass`: gerçek olay oyuna aynen gitsin mi. `send`: yerine gönderilecekler.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub pass: bool,
    pub send: Vec<Stroke>,
}

struct Slot {
    keys: [Key; 2],
    mode: Mode,
    held: [bool; 2],
    out: [bool; 2],
    /// En son basılan taraf.
    last: usize,
}

impl Slot {
    fn wanted(&self) -> [bool; 2] {
        if self.held != [true, true] {
            return self.held;
        }
        let winner = match self.mode {
            Mode::LastWins => self.last,
            Mode::FirstWins => 1 - self.last,
            Mode::PreferA => 0,
            Mode::PreferB => 1,
            Mode::Neutral => return [false, false],
        };
        [winner == 0, winner == 1]
    }
}

#[derive(Default)]
pub struct Engine {
    slots: Vec<Slot>,
    active: bool,
}

impl Engine {
    pub fn new(pairs: &[Pair]) -> Self {
        let slot = |p: &Pair| Slot {
            keys: [p.a, p.b],
            mode: p.mode,
            held: [false; 2],
            out: [false; 2],
            last: 0,
        };
        Engine { slots: pairs.iter().map(slot).collect(), active: false }
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    pub fn on_event(&mut self, key: Key, down: bool) -> Decision {
        let pass = Decision { pass: true, send: vec![] };
        let found = self
            .slots
            .iter_mut()
            .find_map(|s| s.keys.iter().position(|k| *k == key).map(|side| (s, side)));
        let Some((slot, side)) = found else { return pass };

        if down && !slot.held[side] {
            slot.last = side;
        }
        slot.held[side] = down;
        if !self.active {
            slot.out[side] = down;
            return pass;
        }

        let wanted = slot.wanted();
        let mut send: Vec<Stroke> = (0..2)
            .filter(|&i| slot.out[i] != wanted[i])
            .map(|i| Stroke { key: slot.keys[i], down: wanted[i] })
            .collect();
        // Önce bırak, sonra bas: oyun iki tuşu aynı anda basılı görmesin.
        send.sort_by_key(|s| s.down);
        slot.out = wanted;

        match send.as_slice() {
            // Fazladan bir "bırakıldı" zararsızdır; bastırılmış tuşun tekrarı değildir.
            [] => Decision { pass: !down || wanted[side], send },
            [only] if *only == (Stroke { key, down }) => pass,
            _ => Decision { pass: false, send },
        }
    }

    /// Kaçırılmış bırakma olaylarını temizler (pencere değişimi, kilit ekranı).
    /// Bastırılmış tuşların gerçek durumu sorulamadığı için onlar unutulur.
    pub fn resync(&mut self, is_down: impl Fn(Key) -> bool) {
        for s in &mut self.slots {
            for i in 0..2 {
                s.out[i] = s.out[i] && is_down(s.keys[i]);
            }
            s.held = s.out;
        }
    }

    /// Gönderim engellendiyse gerçek tuşlara dön.
    pub fn injection_failed(&mut self) {
        for s in &mut self.slots {
            s.out = s.held;
        }
    }

    /// Çiftin (fiziksel, oyuna giden) durumu.
    pub fn state(&self, pair: usize) -> ([bool; 2], [bool; 2]) {
        self.slots.get(pair).map_or(([false; 2], [false; 2]), |s| (s.held, s.out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Key = 0x1E;
    const D: Key = 0x20;
    const W: Key = 0x11;
    const S: Key = 0x1F;

    /// Motoru sahte bir işletim sistemine bağlar: oyunun gördüğü tuşları tutar.
    struct Rig {
        engine: Engine,
        game: Vec<Key>,
    }
    impl Rig {
        fn new(mode: Mode) -> Self {
            let pairs = [Pair { a: A, b: D, mode }, Pair { a: W, b: S, mode }];
            let mut engine = Engine::new(&pairs);
            engine.set_active(true);
            Rig { engine, game: vec![] }
        }
        fn ev(&mut self, key: Key, down: bool) -> Decision {
            let d = self.engine.on_event(key, down);
            let real = d.pass.then_some(Stroke { key, down });
            for s in d.send.iter().copied().chain(real) {
                self.game.retain(|k| *k != s.key);
                if s.down {
                    self.game.push(s.key);
                }
            }
            self.game.sort();
            d
        }
        fn down(&mut self, k: Key) -> Decision {
            self.ev(k, true)
        }
        fn up(&mut self, k: Key) -> Decision {
            self.ev(k, false)
        }
    }

    #[test]
    fn last_wins_releases_the_older_key_before_pressing_the_newer() {
        let mut r = Rig::new(Mode::LastWins);
        r.down(A);
        let d = r.down(D);
        assert_eq!(
            d,
            Decision {
                pass: false,
                send: vec![Stroke { key: A, down: false }, Stroke { key: D, down: true }],
            }
        );
        assert_eq!(r.game, [D]);
    }

    #[test]
    fn last_wins_returns_to_the_key_still_held() {
        let mut r = Rig::new(Mode::LastWins);
        r.down(A);
        r.down(D);
        r.up(D);
        assert_eq!(r.game, [A]);
        r.up(A);
        assert!(r.game.is_empty());
    }

    #[test]
    fn releasing_the_suppressed_key_leaves_the_winner_alone() {
        let mut r = Rig::new(Mode::LastWins);
        r.down(A);
        r.down(D);
        r.up(A);
        assert_eq!(r.game, [D]);
        r.up(D);
        assert!(r.game.is_empty());
    }

    #[test]
    fn auto_repeat_does_not_make_the_older_key_win() {
        let mut r = Rig::new(Mode::LastWins);
        r.down(A);
        r.down(D);
        r.down(A);
        assert_eq!(r.game, [D]);
        assert_eq!(r.down(D), Decision { pass: true, send: vec![] });
    }

    #[test]
    fn first_wins_ignores_the_second_until_the_first_is_released() {
        let mut r = Rig::new(Mode::FirstWins);
        r.down(A);
        r.down(D);
        assert_eq!(r.game, [A]);
        r.up(A);
        assert_eq!(r.game, [D]);
    }

    #[test]
    fn neutral_sends_nothing_while_both_are_held() {
        let mut r = Rig::new(Mode::Neutral);
        r.down(A);
        r.down(D);
        assert!(r.game.is_empty());
        r.up(D);
        assert_eq!(r.game, [A]);
    }

    #[test]
    fn preferred_key_wins_in_either_order() {
        for (mode, winner) in [(Mode::PreferA, A), (Mode::PreferB, D)] {
            for order in [[A, D], [D, A]] {
                let mut r = Rig::new(mode);
                r.down(order[0]);
                r.down(order[1]);
                assert_eq!(r.game, [winner], "{mode:?} {order:?}");
            }
        }
    }

    #[test]
    fn single_and_unrelated_keys_are_never_touched() {
        let mut r = Rig::new(Mode::LastWins);
        let untouched = Decision { pass: true, send: vec![] };
        for k in [A, 0x39] {
            assert_eq!(r.down(k), untouched);
            assert_eq!(r.up(k), untouched);
        }
    }

    #[test]
    fn pairs_do_not_affect_each_other() {
        let mut r = Rig::new(Mode::LastWins);
        r.down(W);
        r.down(A);
        r.down(D);
        assert_eq!(r.game, [W, D]);
    }

    #[test]
    fn inactive_engine_passes_everything() {
        let mut r = Rig::new(Mode::LastWins);
        r.engine.set_active(false);
        r.down(A);
        r.down(D);
        assert_eq!(r.game, [A, D]);
    }

    #[test]
    fn deactivating_mid_hold_leaves_no_stuck_key() {
        let mut r = Rig::new(Mode::LastWins);
        r.down(A);
        r.down(D);
        r.engine.set_active(false);
        r.up(D);
        r.up(A);
        assert!(r.game.is_empty());
    }

    #[test]
    fn a_missed_release_does_not_come_back_as_a_ghost_press() {
        let mut r = Rig::new(Mode::LastWins);
        r.down(A);
        r.down(D);
        // A kilit ekranında bırakıldı; olayını hiç görmedik.
        r.engine.resync(|k| k == D);
        r.up(D);
        assert!(r.game.is_empty());
    }

    #[test]
    fn blocked_injection_falls_back_to_the_real_keys() {
        let mut r = Rig::new(Mode::LastWins);
        r.down(A);
        r.engine.on_event(D, true);
        r.engine.injection_failed();
        assert_eq!(r.engine.state(0), ([true; 2], [true; 2]));
    }

    /// Rastgele diziler: oyundaki tuşlar hep basılı olanların alt kümesi ve
    /// etkinken bir çiftin iki tuşu asla birlikte basılı değil.
    #[test]
    fn invariants_hold_for_random_sequences() {
        for mode in [Mode::LastWins, Mode::FirstWins, Mode::Neutral, Mode::PreferA, Mode::PreferB] {
            let mut r = Rig::new(mode);
            let mut held = std::collections::HashSet::new();
            let mut x: u32 = 0x9E37_79B9;
            for _ in 0..50_000 {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                let k = [A, D, W, S][(x % 4) as usize];
                let down = x & 0x100 != 0;
                if down {
                    held.insert(k);
                } else {
                    held.remove(&k);
                }
                r.ev(k, down);
                assert!(r.game.iter().all(|k| held.contains(k)), "{mode:?}");
                assert!(!(r.game.contains(&A) && r.game.contains(&D)), "{mode:?}");
                if held.contains(&A) != held.contains(&D) {
                    assert!(r.game.contains(&A) || r.game.contains(&D), "{mode:?}");
                }
            }
        }
    }
}
