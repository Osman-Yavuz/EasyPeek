//! Sözleşme onayı. Geçerli bir onay yoksa programın hiçbir parçası çalışmaz:
//! ayar okunmaz, klavye kancası kurulmaz, simge çıkmaz.

use crate::{config, win};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FILE: &str = "kabul.toml";
/// Metinlerin içindeki "Sözleşme sürümü" ile aynı olmalı.
pub const EULA_VERSION: &str = "1.0";
/// Onay ekranının kendisi önemli ölçüde değişirse artırılır.
const MECHANISM: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Tr,
    En,
}

impl Lang {
    /// Metin programa gömülüdür: yanına konan bir dosya onu değiştiremez.
    pub fn eula(self) -> &'static str {
        match self {
            Lang::Tr => include_str!("../EULA.tr.md"),
            Lang::En => include_str!("../EULA.en.md"),
        }
    }
}

/// Kişisel bilgi, bilgisayar kimliği ya da IP içermez ve hiçbir yere gönderilmez.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub eula_version: String,
    pub eula_sha256: String,
    pub accepted_utc: String,
    pub easypeek_version: String,
    pub mechanism: u32,
}

impl Record {
    pub fn new(lang: Lang) -> Self {
        Record {
            eula_version: EULA_VERSION.into(),
            eula_sha256: win::sha256(lang.eula().as_bytes()),
            accepted_utc: win::utc_now(),
            easypeek_version: env!("CARGO_PKG_VERSION").into(),
            mechanism: MECHANISM,
        }
    }

    /// Metnin tek harfi değişse bile özet tutmaz ve yeniden sorulur.
    pub fn valid(&self) -> bool {
        self.eula_version == EULA_VERSION
            && self.mechanism == MECHANISM
            && [Lang::Tr, Lang::En]
                .iter()
                .any(|l| self.eula_sha256 == win::sha256(l.eula().as_bytes()))
    }
}

/// Taşınabilir kullanımda bile kullanıcının kendi klasöründedir. Programın yanında
/// dursaydı, dosyayı paylaşan biri başkasının yerine onaylamış olurdu.
pub fn path(appdata: Option<&Path>) -> Option<PathBuf> {
    appdata.map(|d| d.join("EasyPeek").join(FILE))
}

pub fn given(path: &Path) -> bool {
    config::read_small(path)
        .ok()
        .and_then(|t| toml::from_str::<Record>(&t).ok())
        .is_some_and(|r| r.valid())
}

pub fn store(path: &Path, record: &Record) -> std::io::Result<()> {
    let text = toml::to_string(record).map_err(std::io::Error::other)?;
    config::write_safely(path, &text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("easypeek-onay-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        path(Some(&d)).unwrap()
    }

    #[test]
    fn both_texts_carry_the_version() {
        assert!(Lang::Tr.eula().contains(&format!("Sözleşme sürümü: {EULA_VERSION}\n")));
        assert!(Lang::En.eula().contains(&format!("Agreement version: {EULA_VERSION}\n")));
    }

    #[test]
    fn both_texts_have_the_same_clauses() {
        let clauses = |l: Lang| -> Vec<String> {
            let first =
                |l: &str| l.trim_start_matches("## ").split(' ').next().unwrap().to_string();
            l.eula()
                .lines()
                .map(first)
                .filter(|w| w.starts_with(|c: char| c.is_ascii_digit()) && w.ends_with('.'))
                .collect()
        };
        assert_eq!(clauses(Lang::Tr), clauses(Lang::En));
        assert!(clauses(Lang::Tr).len() > 40);
    }

    #[test]
    fn acceptance_is_remembered_and_holds_nothing_personal() {
        for lang in [Lang::Tr, Lang::En] {
            let p = file(&format!("{lang:?}"));
            assert!(!given(&p));
            store(&p, &Record::new(lang)).unwrap();
            assert!(given(&p));
            let text = std::fs::read_to_string(&p).unwrap();
            let keys: Vec<_> = text.lines().filter_map(|l| l.split(" =").next()).collect();
            assert_eq!(
                keys,
                ["eula_version", "eula_sha256", "accepted_utc", "easypeek_version", "mechanism"]
            );
        }
    }

    #[test]
    fn old_changed_or_broken_acceptance_does_not_count() {
        let p = file("eski");
        let bad = [
            Record { eula_version: "0.9".into(), ..Record::new(Lang::Tr) },
            Record { eula_sha256: win::sha256(b"baska metin"), ..Record::new(Lang::Tr) },
            Record { mechanism: 0, ..Record::new(Lang::Tr) },
        ];
        for r in bad {
            store(&p, &r).unwrap();
            assert!(!given(&p), "{r:?}");
        }
        std::fs::write(&p, "accepted = true").unwrap();
        assert!(!given(&p));
    }

    #[test]
    fn hash_and_date_have_the_documented_form() {
        assert_eq!(
            win::sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let d = win::utc_now();
        assert!(d.len() == 20 && d.ends_with('Z') && d.as_bytes()[10] == b'T', "{d}");
    }
}
