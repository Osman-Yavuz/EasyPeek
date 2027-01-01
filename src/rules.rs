//! Oyunların snap tap ve makro hakkında yayınladığı kurallar.
//! Kaynaklar ve tarihler: docs/ban-rehberi.md. Bu liste hukuki güvence değildir.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Yapımcının yazılı kuralı izin vermiyor. EasyPeek burada hiç çalışmaz.
    Forbidden,
    /// Makro ya da girdi değiştirme yasak, ama bu özellik için açık bir cevap yok.
    Unclear,
    /// Kuralını bilmediğimiz her oyun. Cevap olmaması izin sayılmaz.
    Unknown,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Rule {
    /// Dosya adının küçük harfli başlangıcı; oyunların birden çok .exe'si olabiliyor.
    prefix: &'static str,
    pub level: Level,
    pub text: &'static str,
}

const fn rule(prefix: &'static str, level: Level, text: &'static str) -> Rule {
    Rule { prefix, level, text }
}

use Level::{Forbidden, Unclear, Unknown};
pub const RULES: &[Rule] = &[
    rule(
        "cs2.",
        Forbidden,
        "Valve resmi sunucularda yasaklıyor ve maçtan atıyor. ESL turnuvalarında da yasak.",
    ),
    rule(
        "osu!",
        Forbidden,
        "Kurallar, parmağının yaptığından farklı girdi gönderilmesini yasaklıyor. Hesabın kapanabilir.",
    ),
    rule(
        "valorant",
        Forbidden,
        "Riot kullanım koşulları, izin vermediği betik ve otomasyon programlarını yasaklıyor.",
    ),
    rule(
        "league of legends",
        Forbidden,
        "Riot kullanım koşulları, izin vermediği betik ve otomasyon programlarını yasaklıyor.",
    ),
    rule(
        "2xko",
        Forbidden,
        "Riot kullanım koşulları, izin vermediği betik ve otomasyon programlarını yasaklıyor.",
    ),
    rule(
        "rainbowsix",
        Unclear,
        "Ubisoft makroları yasaklıyor, snap tap için ise resmi bir karar açıklamadı.",
    ),
    rule("r5apex", Unclear, "EA, girdiyi değiştirerek avantaj sağlamayı hile sayıyor."),
    rule(
        "fortniteclient",
        Unclear,
        "Epic, yarışmalarda oyun içi hareketleri otomatikleştirmeyi yasaklıyor.",
    ),
    rule("marvel-win64", Unclear, "NetEase makrolara kalıcı bana varan ceza veriyor."),
    rule(
        "tslgame",
        Unclear,
        "KRAFTON, izin vermediği program ve donanımların kullanımını yasaklıyor.",
    ),
    rule(
        "cod.",
        Unclear,
        "Activision, girdiyi değiştiren onaysız araçlara kalıcı ban verebiliyor.",
    ),
    rule(
        "discovery",
        Unclear,
        "Embark, arka planda çalışan makro programlarının şüpheli görünebileceğini söylüyor.",
    ),
    rule(
        "overwatch",
        Unclear,
        "Blizzard resmi bir karar açıklamadı. Oyunu otomatikleştirmek yasak.",
    ),
];

const GENERAL: Rule = rule(
    "",
    Unknown,
    "EasyPeek bu oyunun kurallarını bilmiyor. Birçok çevrimiçi oyun makroları yasaklıyor ve hesabını kapatabilir. Önce oyunun kurallarına bak.",
);

pub fn forbidden(exe: &str) -> bool {
    lookup(exe).level == Forbidden
}

/// Listede olmayan oyun için genel uyarıyı döndürür.
pub fn lookup(exe: &str) -> &'static Rule {
    let exe = exe.to_lowercase();
    RULES.iter().find(|r| exe.starts_with(r.prefix)).unwrap_or(&GENERAL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_executable_of_a_game() {
        assert_eq!(lookup("CS2.exe").level, Forbidden);
        for exe in ["r5apex.exe", "r5apex_dx12.exe", "RainbowSix_Vulkan.exe", "TslGame.exe"] {
            assert_eq!(lookup(exe).level, Unclear, "{exe}");
        }
    }

    #[test]
    fn riot_games_are_forbidden() {
        for exe in ["VALORANT-Win64-Shipping.exe", "valorant.exe", "League of Legends.exe"] {
            assert!(forbidden(exe), "{exe}");
        }
    }

    #[test]
    fn games_we_do_not_know_get_the_general_warning() {
        for exe in ["RobloxPlayerBeta.exe", "bilinmeyen-oyun.exe", "cs2demo.exe", ""] {
            let rule = lookup(exe);
            assert_eq!(rule.level, Unknown, "{exe}");
            assert!(rule.text.contains("kurallar"), "{exe}");
            assert!(!forbidden(exe), "{exe}");
        }
    }
}
