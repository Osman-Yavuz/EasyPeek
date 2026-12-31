//! Oyunların snap tap ve makro hakkında yayınladığı kurallar.
//! Kaynaklar ve tarihler: docs/ban-rehberi.md. Bu liste hukuki güvence değildir.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Snap tap'i ya da tam olarak yaptığı işi yasaklıyor.
    Forbidden,
    /// Makro veya girdi otomasyonunu yasaklıyor, snap tap'in adını anmıyor.
    Risky,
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

use Level::{Forbidden, Risky};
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
        "rainbowsix",
        Risky,
        "Ubisoft makroları yasaklıyor, snap tap için ise resmi bir karar açıklamadı.",
    ),
    rule("r5apex", Risky, "EA, girdiyi değiştirerek avantaj sağlamayı hile sayıyor."),
    rule(
        "fortniteclient",
        Risky,
        "Epic, yarışmalarda oyun içi hareketleri otomatikleştirmeyi yasaklıyor.",
    ),
    rule("marvel-win64", Risky, "NetEase makrolara kalıcı bana varan ceza veriyor."),
    rule(
        "tslgame",
        Risky,
        "KRAFTON, izin vermediği program ve donanımların kullanımını yasaklıyor.",
    ),
    rule("cod.", Risky, "Activision, girdiyi değiştiren onaysız araçlara kalıcı ban verebiliyor."),
    rule(
        "discovery",
        Risky,
        "Embark, arka planda çalışan makro programlarının şüpheli görünebileceğini söylüyor.",
    ),
    rule(
        "valorant",
        Risky,
        "Riot normal maçlar için bir şey açıklamadı. İzin yalnızca resmi VCT maçlarında var, makrolar orada da yasak.",
    ),
    rule("overwatch", Risky, "Blizzard resmi bir karar açıklamadı. Oyunu otomatikleştirmek yasak."),
];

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
        for exe in [
            "r5apex.exe",
            "r5apex_dx12.exe",
            "RainbowSix_Vulkan.exe",
            "VALORANT-Win64-Shipping.exe",
        ] {
            assert_eq!(lookup(exe).map(|r| r.level), Some(Risky), "{exe}");
        }
    }

    #[test]
    fn unknown_programs_have_no_rule() {
        for exe in ["notepad.exe", "cs2demo.exe", "code.exe"] {
            assert_eq!(lookup(exe), None, "{exe}");
        }
    }
}
