# Anti-cheat uyumu

**EasyPeek'in hiçbir hile korumasıyla uyumlu olduğu ya da ban getirmeyeceği söylenemez.** Aşağıdakiler 31 Aralık 2026 ve 1 Ocak 2027'de okunan resmi sayfaların özetidir. Hiçbir hile koruması gerçek oyun ya da hesapla denenmedi.

## Hile koruması sağlayıcıları ne diyor

| Sağlayıcı | Resmi sayfada bulunan | Tarih | Snap tap / SOCD için sonuç |
| --- | --- | --- | --- |
| VAC (Valve) | Entegrasyon belgesi makro, kanca ya da yapay girdiden söz etmiyor. Oyun kuralı ayrı: CS2 resmi sunucularında yasak. ([VAC](https://partner.steamgames.com/doc/features/anticheat/vac_integration), [CS2 duyurusu](https://store.steampowered.com/news/app/730/view/6500469346429600836)) | duyuru 19.08.2024 | 2: CS2'de yasak |
| Riot Vanguard | Çekirdek sürücüsü kullanıyor. [Kullanım koşulları 7.1](https://www.riotgames.com/en/terms-of-service) izinsiz üçüncü taraf programları, betik ve otomasyonu yasaklıyor. [VCT kuralları](https://cdn.sanity.io/files/dsfx7636/news_live/df2d3c161a9878583b3ca7f9c4d95d122bcde8f0.pdf) snap tap'e izin veriyor, makroyu yasaklıyor. | koşullar 01.12.2024 | 4: genel yasak var, özellik için çelişkili |
| FACEIT | Sayfalar otomatik erişimi reddetti (403). Yalnızca arama sonucundaki özet görülebildi: [blog yazısı](https://blog.faceit.com/harsher-punishments-and-multi-year-bans-for-toxicity-clarification-on-keyboard-rules-and-bd8a40f03955) bu özelliklere ESL kurallarına uygun olarak izin verileceğini, [koşullar](https://www.faceit.com/en/terms) ise makro, betik ve otomasyonun yasak olduğunu söylüyor. Yazı, Valve'ın CS2 yasağından önceye ait görünüyor. | blog yaklaşık 08.2024, koşullar tarihsiz | 4: çelişkili, asıl metin doğrulanamadı |
| Easy Anti-Cheat | [Geliştirici belgesi](https://dev.epicgames.com/docs/epic-online-services/trust-and-safety/anti-cheat-interfaces/using-anti-cheat): atma nedenlerinin çoğu yalnızca oyundan çıkarır, hesaba işlem yapmaz; tespitlerin yaptırıma dönüşmesine oyunun yapımcısı karar verir. Makro ya da SOCD için bir açıklama bulunamadı. easy.ac sayfaları erişimi reddetti (403). | belge tarihsiz, 01.01.2027'de okundu | 3: belirsiz |
| BattlEye | [SSS](https://www.battleye.com/support/faq/): ban genelde yalnızca gerçek hileler için; makro aracı gibi programlarda oyundan atabilir. | sayfa tarihsiz | 3: belirsiz |
| EA Javelin | [Rapor](https://www.ea.com/security/news/anticheat-progress-report) makro ve SOCD'den söz etmiyor. | 24.04.2025 | 3: belirsiz |
| RICOCHET | [Tanıtım](https://support.activision.com/articles/ricochet-overview): korunan oyunlarla etkileşen uygulamaları izler ve bildirir. | 20.10.2026 | 3: belirsiz |

## Sınıflar

1. Resmi olarak izinli
2. Resmi olarak yasak
3. Belirsiz
4. Yapımcının doğrulaması gerekiyor

Oyun oyun tablo ve kaynaklar: [ban rehberi](../ban-rehberi.md).

| Özellik | Sınıf |
| --- | --- |
| SOCD / snap tap | Oyuna göre 2, 3 ya da 4. Normal maçlar için açık izin veren bir oyun bulunamadı. |
| Tuş gönderme (`SendInput`) | 3. Windows bunu "yazılımla üretildi" diye işaretler, her hile koruması görebilir. |
| Global klavye kancası | 3. Yasaklayan bir sayfa bulunmadı, izin veren de yok. |
| Makro, zamanlanmış tuş, rastgele gecikme | EasyPeek'te yok. |
| Sanal klavye, sürücü | EasyPeek'te yok. |

## Program buna göre ne yapıyor

| Davranış | Risk | Kod | Test |
| --- | --- | --- | --- |
| Kuralı izin vermeyen oyunlar (CS2, osu!, VALORANT, League of Legends, 2XKO) eklenemez. Ayar dosyasına elle yazılsa da çalışmaz. | Yasak oyunda yanlışlıkla kullanma | `RULES`, `forbidden` ([`rules.rs`](../../src/rules.rs)), `runs_in` ([`config.rs`](../../src/config.rs)) | `a_forbidden_game_never_runs_even_if_written_by_hand` |
| Eklenen her oyunda ban riski gösterilir ve ayrıca onay istenir. Tanınmayan oyunlar da buna dahildir. | Bilmeden risk alma | `games` ([`ui.rs`](../../src/ui.rs)) | Elle denendi |
| Her açılışta kapalı başlar. Diğer ayarlar kalır. | Unutulmuş açık durum | `enabled` ([`config.rs`](../../src/config.rs)) | `it_always_starts_switched_off` |
| Listede olmayan programda klavye dinlenmez. | Gereksiz görünürlük | `sync_hook` ([`hook.rs`](../../src/hook.rs)) | `runs_only_in_listed_games` |
| Durum pencerede ve simgede görünür, `Ctrl+Alt+F8` her yerden kapatır. | Hangi durumda olduğunu bilmeme | `header`, `sync_tray` ([`ui.rs`](../../src/ui.rs)) | Gerçek pencerede denendi |

Riot oyunları temkinli davranılarak engellendi: genel yasak var, normal maçlar için açık bir istisna bulunamadı.

## Kalan riskler

- Oyun dosya adından tanınır. Dosya adı değişirse ya da listede olmayan bir oyun snap tap'i yasaklıyorsa program bunu bilemez.
- Kapalıyken bile, listendeki belirsiz bir oyunu EasyPeek açıkken başlatmak sana ban riski doğurabilir. En güvenlisi programdan çıkmaktır.
- Kurallar haber verilmeden değişir. Liste ancak yeni sürümle güncellenir.
- FACEIT'in asıl metni ve easy.ac sayfaları okunamadı.

Tespitten kaçmaya yarayan hiçbir teknik eklenmez ve bu yöndeki istekler kabul edilmez.
