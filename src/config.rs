//! Ayarlar ve "bu programda çalışsın mı" kuralı.

use crate::engine::{Key, Mode, Pair};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    EverywhereExcept,
    OnlyIn,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub enabled: bool,
    pub close_to_tray: bool,
    pub scope: Scope,
    /// Hariç tutulan programlar (EverywhereExcept).
    pub except: Vec<String>,
    /// Yalnızca bunlarda çalışır (OnlyIn).
    pub only: Vec<String>,
    pub pairs: Vec<Pair>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: true,
            close_to_tray: true,
            scope: Scope::EverywhereExcept,
            // Valve, Ağustos 2024'ten beri resmi sunucularda bu özelliği yasaklıyor.
            except: vec!["cs2.exe".into()],
            only: vec![],
            pairs: vec![
                Pair { a: 0x1E, b: 0x20, mode: Mode::LastWins },
                Pair { a: 0x11, b: 0x1F, mode: Mode::LastWins },
            ],
        }
    }
}

impl Config {
    pub fn runs_in(&self, exe: Option<&str>) -> bool {
        // Program okunamıyorsa riske girme: kapalı kal.
        let Some(exe) = exe.filter(|_| self.enabled) else { return false };
        let has = |list: &[String]| list.iter().any(|e| e.eq_ignore_ascii_case(exe));
        match self.scope {
            Scope::EverywhereExcept => !has(&self.except),
            Scope::OnlyIn => has(&self.only),
        }
    }
    /// Tuş başka bir yerde kullanılıyorsa atama yapılmaz.
    pub fn set_key(&mut self, pair: usize, side: usize, key: Key) -> bool {
        let taken = self.pairs.iter().enumerate().any(|(i, p)| {
            key != 0
                && ((p.a == key && (i, 0) != (pair, side))
                    || (p.b == key && (i, 1) != (pair, side)))
        });
        if taken || pair >= self.pairs.len() {
            return false;
        }
        let p = &mut self.pairs[pair];
        *(if side == 0 { &mut p.a } else { &mut p.b }) = key;
        true
    }
    pub fn parse(text: &str) -> Result<Config, String> {
        let c: Config = toml::from_str(text).map_err(|e| e.message().to_string())?;
        let mut seen = std::collections::HashSet::new();
        // 0, eklenmiş ama henüz atanmamış tuş demektir.
        if c.pairs.iter().flat_map(|p| [p.a, p.b]).any(|k| k != 0 && !seen.insert(k)) {
            return Err("Aynı tuş iki kez kullanılmış".into());
        }
        Ok(c)
    }
    pub fn load(path: &Path) -> Result<Config, String> {
        match std::fs::read_to_string(path) {
            Ok(t) => Self::parse(&t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cs2_is_excluded_by_default_whatever_the_case() {
        let c = Config::default();
        assert!(!c.runs_in(Some("CS2.exe")));
        assert!(c.runs_in(Some("notepad.exe")));
    }

    #[test]
    fn only_in_runs_just_for_listed_programs() {
        let c = Config { scope: Scope::OnlyIn, only: vec!["game.exe".into()], ..Config::default() };
        assert!(c.runs_in(Some("Game.exe")));
        assert!(!c.runs_in(Some("notepad.exe")));
    }

    #[test]
    fn stays_off_when_disabled_or_program_unknown() {
        let off = Config { enabled: false, ..Config::default() };
        assert!(!off.runs_in(Some("notepad.exe")));
        assert!(!Config::default().runs_in(None));
    }

    #[test]
    fn a_key_can_belong_to_only_one_place() {
        let mut c = Config::default();
        assert!(!c.set_key(0, 0, 0x20));
        assert!(!c.set_key(0, 0, 0x11));
        assert!(c.set_key(0, 0, 0x10));
        assert!(c.set_key(0, 0, 0x10));
        assert_eq!(c.pairs[0].a, 0x10);
    }

    #[test]
    fn round_trips_through_toml() {
        let mut c = Config::default();
        c.pairs[1].mode = Mode::Neutral;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), Ok(c));
    }

    #[test]
    fn missing_fields_use_defaults_and_duplicate_keys_are_rejected() {
        assert_eq!(Config::parse(""), Ok(Config::default()));
        let dup = "[[pairs]]\na = 30\nb = 30\nmode = \"neutral\"\n";
        assert!(Config::parse(dup).is_err());
    }
}
