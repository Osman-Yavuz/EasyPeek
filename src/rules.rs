//! Oyunların snap tap ve makro hakkında yayınladığı kurallar.
//! Kaynaklar ve tarihler: docs/ban-rehberi.md. Bu liste hukuki güvence değildir.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Yapımcının yazılı kuralı bu işi yasaklıyor. EasyPeek burada hiç çalışmaz.
    Forbidden,
    /// Makro ya da girdi değiştirme yasak, ama bu özellik için açık bir cevap yok.
    Unclear,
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

use Level::{Forbidden, Unclear};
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

pub fn forbidden(exe: &str) -> bool {
    lookup(exe).is_some_and(|r| r.level == Forbidden)
}

pub fn lookup(exe: &str) -> Option<&'static Rule> {
    let exe = exe.to_lowercase();
    RULES.iter().find(|r| exe.starts_with(r.prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_executable_of_a_game() {
        assert_eq!(lookup("CS2.exe").map(|r| r.level), Some(Forbidden));
        for exe in ["r5apex.exe", "r5apex_dx12.exe", "RainbowSix_Vulkan.exe", "TslGame.exe"] {
            assert_eq!(lookup(exe).map(|r| r.level), Some(Unclear), "{exe}");
        }
    }

    #[test]
    fn riot_games_are_forbidden() {
        for exe in ["VALORANT-Win64-Shipping.exe", "valorant.exe", "League of Legends.exe"] {
            assert!(forbidden(exe), "{exe}");
        }
    }

    #[test]
    fn unknown_programs_have_no_rule() {
        for exe in ["notepad.exe", "cs2demo.exe", "code.exe"] {
            assert_eq!(lookup(exe), None, "{exe}");
        }
    }
}
