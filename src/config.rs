//! Ayarlar: nerede çalışılacağı, hangi tuşlar ve dosyaya güvenli kayıt.

use crate::engine::{Key, Mode, Pair};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const FILE: &str = "easypeek.toml";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub enabled: bool,
    pub close_to_tray: bool,
    /// Yalnızca bu programlarda çalışır. Boşsa hiçbir yerde çalışmaz.
    pub games: Vec<String>,
    pub pairs: Vec<Pair>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: true,
            close_to_tray: true,
            games: vec![],
            pairs: vec![
                Pair { a: 0x1E, b: 0x20, mode: Mode::LastWins },
                Pair { a: 0x11, b: 0x1F, mode: Mode::LastWins },
            ],
        }
    }
}

/// Ayar dosyasının yeri. Programın yanında dosya varsa taşınabilir kullanımdır;
/// yoksa Windows'un önerdiği yer: %APPDATA%\EasyPeek.
pub fn location(exe_dir: &Path, appdata: Option<&Path>) -> PathBuf {
    let portable = exe_dir.join(FILE);
    match appdata {
        Some(dir) if !portable.exists() => dir.join("EasyPeek").join(FILE),
        _ => portable,
    }
}

impl Config {
    pub fn lists(&self, exe: &str) -> bool {
        self.games.iter().any(|g| g.eq_ignore_ascii_case(exe))
    }

    /// Program okunamıyorsa riske girme: kapalı kal.
    pub fn runs_in(&self, exe: Option<&str>) -> bool {
        self.enabled && exe.is_some_and(|e| self.lists(e))
    }

    /// Tuş başka bir yerde kullanılıyorsa atama yapılmaz.
    pub fn set_key(&mut self, pair: usize, side: usize, key: Key) -> bool {
        let taken = self.pairs.iter().enumerate().any(|(i, p)| {
            (p.a == key && (i, 0) != (pair, side)) || (p.b == key && (i, 1) != (pair, side))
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
            return Err("aynı tuş iki kez kullanılmış".into());
        }
        Ok(c)
    }

    /// Dosya bozuksa silinmez; `.bozuk` adıyla saklanır ve nedeni döner.
    pub fn load(path: &Path) -> (Config, Option<String>) {
        let error = match fs::read_to_string(path) {
            Ok(text) => match Self::parse(&text) {
                Ok(c) => return (c, None),
                Err(e) => e,
            },
            Err(e) if e.kind() == ErrorKind::NotFound => return (Self::default(), None),
            Err(e) => e.to_string(),
        };
        let _ = fs::copy(path, path.with_extension("bozuk.toml"));
        (Self::default(), Some(error))
    }

    /// Önce yanına yazar, diske işler, sonra yerine koyar: yarıda kesilirse eski dosya kalır.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let write = || -> std::io::Result<()> {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
            let next = path.with_extension("yeni.toml");
            let mut f = fs::File::create(&next)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
            drop(f);
            fs::rename(next, path)
        };
        write().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("easypeek-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn runs_only_in_listed_games() {
        let c = Config { games: vec!["game.exe".into()], ..Config::default() };
        assert!(c.runs_in(Some("Game.exe")));
        assert!(!c.runs_in(Some("notepad.exe")));
        assert!(!c.runs_in(None));
        assert!(!Config { enabled: false, ..c }.runs_in(Some("game.exe")));
    }

    #[test]
    fn a_fresh_install_runs_nowhere() {
        assert!(!Config::default().runs_in(Some("cs2.exe")));
        assert!(!Config::default().runs_in(Some("notepad.exe")));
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
    fn settings_survive_a_restart() {
        let path = folder("kalici").join("alt").join(FILE);
        let mut c = Config { games: vec!["game.exe".into()], ..Config::default() };
        c.pairs[1].mode = Mode::Neutral;
        c.save(&path).unwrap();
        c.enabled = false;
        c.save(&path).unwrap();
        assert_eq!(Config::load(&path), (c, None));
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1, "geçici dosya kaldı");
    }

    #[test]
    fn a_broken_file_is_kept_aside() {
        let path = folder("bozuk").join(FILE);
        fs::write(&path, "enabled = belki").unwrap();
        let (c, error) = Config::load(&path);
        assert_eq!(c, Config::default());
        assert!(error.is_some());
        assert_eq!(
            fs::read_to_string(path.with_extension("bozuk.toml")).unwrap(),
            "enabled = belki"
        );
    }

    #[test]
    fn a_file_next_to_the_program_makes_it_portable() {
        let (exe, data) = (folder("exe"), folder("veri"));
        assert_eq!(location(&exe, Some(&data)), data.join("EasyPeek").join(FILE));
        fs::write(exe.join(FILE), "").unwrap();
        assert_eq!(location(&exe, Some(&data)), exe.join(FILE));
    }

    #[test]
    fn missing_fields_use_defaults_and_duplicate_keys_are_rejected() {
        assert_eq!(Config::parse(""), Ok(Config::default()));
        let dup = "[[pairs]]\na = 30\nb = 30\nmode = \"neutral\"\n";
        assert!(Config::parse(dup).is_err());
    }
}
