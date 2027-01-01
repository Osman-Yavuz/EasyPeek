# Yanlış alarm modeli

Klavye dinleyen, tuş gönderen, yeni ve imzasız bir program, davranışıyla casus yazılıma benzer. Amaç tespitten kaçmak değil, programın ne yaptığını açıkça görünür kılmaktır.

| Davranış | Neden şüpheli | Neden gerekli / ne yaptık | Kod |
| --- | --- | --- | --- |
| Klavye kancası | Tuş kaydediciler de kullanır | Yalnızca gerektiğinde kurulur; tuşlar yazılmaz ve gönderilmez | [`hook.rs`](../../src/hook.rs) |
| `SendInput` | Otomasyon araçları da kullanır | Yalnızca basılı tuttuğun tuşlar | [`hook.rs`](../../src/hook.rs) |
| Çalışan pencereleri listeleme | Keşif davranışı | Yalnızca "Oyun ekle" denince; yalnızca dosya adı | `running_programs` ([`win.rs`](../../src/win.rs)) |
| `Run` kaydı | Kalıcılık yöntemi | Yalnızca kullanıcı isterse, tek değer | `set_autostart` ([`win.rs`](../../src/win.rs)) |
| Kendini yönetici olarak açma | Yetki yükseltme | **Kaldırıldı** | |
| Program klasöründen DLL yükleme | DLL yan yükleme | **Kapatıldı** | [`build.rs`](../../build.rs), [`main.rs`](../../src/main.rs) |
| LTO, sembol silme, paketleyici | Gizleme izlenimi | Kapalı; paketleyici kullanılmaz | [`Cargo.toml`](../../Cargo.toml) |
| Açılışta ağ bağlantısı | Uzaktan komut alma | Yalnızca `github.com`'a tek istek; cevaptan yalnızca sürüm numarası okunur, hiçbir şey indirilmez ya da çalıştırılmaz. Kapatılabilir. | [`update.rs`](../../src/update.rs) |
| Kurulumun dosya silmesi | İz silme | Yalnızca aynı klasördeki daha eski EasyPeek kurulum dosyaları; adları ekranda yazar, kutusu kaldırılabilir | `FindOldSetups` ([`EasyPeek.iss`](../../installer/EasyPeek.iss)) |

Sürücü, hizmet, zamanlanmış görev, kendini güncelleme ve başka süreçlerin belleğine erişim yoktur.

## Tarama sonuçları

Bunlar bu sürümden önceki derlemelere aittir (31 Aralık 2026). Temiz sonuç güvenlik kanıtı değildir.

| Derleme | VirusTotal | Yerel Defender |
| --- | --- | --- |
| İlk (LTO açık, semboller silinmiş) | 2/70: Microsoft `Wacatac.B!ml`, SecureAge | temiz |
| Şeffaf derleme (şu anki ayarlar) | 1/70: Microsoft `Wacatac.B!ml` | temiz |

`!ml` soneki, adı bilinen bir zararlıyla eşleşmeyi değil makine öğrenmesi tahminini gösterir. Güncel derleme ve kurulum dosyası henüz VirusTotal'da taranmadı: site insan doğrulaması istiyor, bunu depo sahibi yapmalı.

## Her sürümde yapılacaklar

1. Taslak sürümün dosyalarını VirusTotal'da tara, sonucu sürüm açıklamasına olduğu gibi yaz.
2. Uyarı veren üretici Microsoft ise dosyayı [geliştirici olarak bildir](https://www.microsoft.com/en-us/wdsi/filesubmission).
3. Cevap gelene kadar uyarıyı belgelerde açıkça belirt.

**Kullanıcıya hiçbir zaman antivirüsünü kapatması ya da istisna eklemesi söylenmez.**

## Kalan riskler

- İmzasız dosya için SmartScreen uyarısı sürer. Ayrıntı: [RELEASE_TRUST.md](RELEASE_TRUST.md).
- Her yeni sürüm yeni bir dosyadır ve itibarı sıfırdan başlar.
