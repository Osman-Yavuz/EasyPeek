# Güvenlik denetimi

Tarih: 1 Ocak 2027. Kapsam: bütün kaynak kod, derleme betikleri, kurulum programı, iş akışları, bağımlılıklar, Git geçmişi ve depo ayarları. Bu, projenin kendi iç denetimidir; bağımsız bir kuruluş incelemedi. **Hiçbir denetim bir programın yüzde yüz güvenli olduğunu göstermez.**

## Mimari ve saldırı yüzeyi

Tek süreç, yönetici yetkisi yok. Girdiler: klavye olayları, ayar ve onay dosyaları, komut satırı (`--gizli`), öndeki programın dosya adı, aynı oturumdaki programların pencere mesajları.

| # | Alan | Sonuç |
| --- | --- | --- |
| 1 | Uzaktan kod çalıştırma | v0.1.1'e kadar ağ kodu yoktu (0 bağlantı ölçüldü). v0.1.2'den beri açılışta GitHub'a tek istek var: cevap 256 karakterle sınırlı, yalnızca `1.2.3` biçimindeki sürüm okunur, hiçbir şey indirilmez ya da çalıştırılmaz ([`update.rs`](../../src/update.rs)) |
| 2 | Komut ve argüman ekleme | NOT APPLICABLE: program başka süreç başlatmaz; tek argüman `--gizli` |
| 3 | DLL arama yolu | G-1 |
| 4 | Yol geçişi | Açık bulunmadı: dosya adları sabittir, dışarıdan yol alınmaz |
| 5 | İzinsiz dosya okuma ve yazma | G-2 |
| 6 | Güvensiz ayrıştırma | Açık bulunmadı: TOML yalnızca düz veri türlerine okunur. Boyut sınırı G-3 |
| 7 | Bellek güvenliği | G-5 |
| 8 | Güvensiz süreç başlatma | NOT APPLICABLE |
| 9 | Yerel yetki yükseltme | G-2 |
| 10 | Kimlik doğrulamasız ağ arayüzü | NOT APPLICABLE |
| 11 | SSRF, izinsiz ağ erişimi | Adres programda sabit, yönlendirme izlenmez, kullanıcı kapatabilir |
| 12 | Süreçler arası iletişim, adlandırılmış kanal | Kanal yok. Veri taşımayan bir mutex ve bir olay var, bkz. kalan riskler |
| 13 | Yarış durumu, TOCTOU | G-2 |
| 14 | Sembolik bağlantı, reparse point | G-2 |
| 15 | Bağımlılık ve tedarik zinciri | G-6, bağımlılık bölümü |
| 16 | Kurulum ve güncelleme | Kendini güncelleme yok. v0.1.2'den beri yalnızca yeni sürüm haber verilir; indirme adresi programda sabittir, cevaptan yalnızca sürüm numarası okunur. Kurulum programı G-1 ile denendi |
| 17 | Geçici dosyalar | G-2 |
| 18 | Hassas bilgi sızması | Açık bulunmadı: tuşlar yazılmaz; geçmişte ve yayın paketinde kişisel yol ya da anahtar yok |
| 19 | Kimlik doğrulama, yetki atlatma | NOT APPLICABLE: hesap yok. Sözleşme ekranı denemeleri `tests/onay.rs` içinde |
| 20 | TLS ve sertifika | NOT APPLICABLE |
| 21 | Güvensiz girdi işleme | G-4 |
| 22 | Hizmet dışı bırakma | G-3 |
| 23 | Ayar ve izin zayıflıkları | G-7 |
| 24 | Kalıcılık | Yalnızca kullanıcı isterse tek `Run` değeri; kaldırınca silinir (test edildi) |

## Bulunan açıklar

CVSS 3.1 değerleri tahmindir.

### G-1 Program klasöründen DLL yükleme — yüksek (7,8)

`AV:L/AC:L/PR:N/UI:R/S:U/C:H/I:H/A:H`

- **Neden:** Windows, bilinen DLL'ler dışındakileri önce programın kendi klasöründe arar. "İndirilenler" klasörüne düşen sahte bir `dwmapi.dll`, EasyPeek açılınca çalışırdı. Zararsız kopyalarla 10 DLL'in yüklendiği görüldü.
- **Düzeltme:** `/DEPENDENTLOADFLAG:0x800`, `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` ve `opengl32.dll` için gecikmeli yükleme ([`build.rs`](../../build.rs), [`src/win.rs`](../../src/win.rs), [`src/main.rs`](../../src/main.rs)). Sonuncusu gerekliydi: ilk iki önlemden sonra test, `opengl32.dll` üzerinden `glu32.dll`'in hâlâ yüklendiğini gösterdi.
- **Test:** `dlls_next_to_the_program_are_ignored`, programın yüklediği bütün DLL'lerin kopyasını yanına koyar. 55 kopyadan hiçbiri yüklenmedi. Kurulum dosyasında aynı deneme 83 kopyayla yapıldı, hiçbiri yüklenmedi.
- **Durum: FIXED AND VERIFIED**

### G-2 Yönetici olarak yeniden açma ve yüksek yetkiyle yazma — orta (6,7)

`AV:L/AC:H/PR:L/UI:R/S:U/C:H/I:H/A:H`

- **Neden:** Program, kullanıcının yazabildiği bir klasördeki kendi dosyasını yönetici yetkisiyle başlatabiliyordu. Yetkiliyken `%APPDATA%` altına yazıyor ve geçici dosyada önceden konmuş bağlantıyı izliyordu.
- **Düzeltme:** Özellik kaldırıldı. Kullanıcı elle yönetici olarak açarsa dosya ve kayıt defteri yazılmaz. Geçici dosya hep yeni oluşturulur, bağlantı izlenmez ([`src/config.rs`](../../src/config.rs), `run_as_admin` [`src/win.rs`](../../src/win.rs)).
- **Test:** `a_planted_link_cannot_redirect_the_write` geçti. Gerçek bir UAC onayıyla açma denenmedi.
- **Durum: FIXED BUT NOT FULLY VERIFIED**

### G-3 Sınırsız dosya okuma — düşük (2,8)

`AV:L/AC:L/PR:L/UI:R/S:U/C:N/I:N/A:L`

- **Neden:** Dev bir ayar dosyası belleği doldurabilirdi.
- **Düzeltme:** 64 KB sınırı (`read_small`, [`src/config.rs`](../../src/config.rs)).
- **Test:** `a_huge_file_is_refused`
- **Durum: FIXED AND VERIFIED**

### G-4 Tuş atamanın başka programda sürmesi — düşük (2,2)

`AV:L/AC:H/PR:L/UI:R/S:U/C:N/I:N/A:L`

- **Neden:** Tuş atarken listedeki bir oyuna geçilirse orada basılan ilk tuş atama sayılıyordu.
- **Düzeltme:** Pencere değişince atama iptal edilir (`refresh_foreground`, [`src/hook.rs`](../../src/hook.rs)).
- **Test:** `leaving_the_window_cancels_key_capture`. Düzeltme geri alınınca test başarısız oluyor, düzeltmeyle geçiyor.
- **Durum: FIXED AND VERIFIED**

### G-5 Onay penceresinde tanımsız davranış olasılığı — düşük

- **Neden:** Bu denetimde yazılan pencere kodu, Windows'un iç içe çağrısında aynı veriye iki değiştirilebilir erişim oluşturabiliyordu. İkinci incelemede bulundu, bir hata üretmedi. Sömürülebilir bir yolu bulunmadığı için puan verilmedi.
- **Düzeltme:** Alanlar `Cell` oldu ([`src/consent_window.rs`](../../src/consent_window.rs)).
- **Test:** Kod incelemesi; pencerenin bütün senaryoları değişiklikten sonra yeniden geçti.
- **Durum: FIXED AND VERIFIED**

### G-6 Yayın işinin gereksiz yazma yetkisi — orta (süreç ayarı, CVSS verilmedi)

- **Neden:** Bağımlılıkların derleme betikleri, depoya yazabilen ve köken belgesi imzalayabilen bir işte çalışıyordu.
- **Düzeltme:** Derleme okuma yetkisiyle, yayın ayrı bir işte ve depo sahibinin onayıyla ([`release.yml`](../../.github/workflows/release.yml)).
- **Test:** v0.1.0 bu yolla yayınlandı. Derleme işi yazma yetkisi olmadan çalıştı, yayın işi depo sahibinin onayını bekledi, köken belgesi doğrulandı.
- **Durum: FIXED AND VERIFIED**

### G-7 Korumasız dal ve etiketler — orta (depo ayarı, CVSS verilmedi)

- **Neden:** `main` silinebilir ya da geçmişi değiştirilebilirdi, etiketler korunmuyordu.
- **Düzeltme:** Aşağıdaki GitHub ayarları.
- **Test:** Ayarlar API'den geri okundu. Yıkıcı deneme yapılmadı.
- **Durum: FIXED AND VERIFIED**

## Testler ve sonuçları

| Test | Sonuç |
| --- | --- |
| Birim testleri | 34 geçti |
| Taşınabilir sürümde onay ve DLL testleri | 7 geçti |
| Gerçek kurulum: eksik onay, ret, yarıda iptal, sessiz kurulum, kurulum, güncellemede ret, yeniden kurulum, kaldırma | Geçti (GitHub'ın boş Windows makinesi) |
| Gerçek Windows girdi yolu, 500 hızlı geçiş | Geçti; takılı tuş yok, ortanca 0,6 ms |
| Yayın dosyasının bellek, işlemci, ağ ölçümü | 11 MB gizli, 60 MB simgede, boşta %0-0,5 işlemci, 0 bağlantı |
| `clippy`, `rustfmt`, CodeQL, `cargo-deny` | Uyarı ya da açık yok |
| Yerel Defender taraması | Program ve kurulum dosyasında tehdit bulunmadı |

Çalışma sırasında başarısız olup düzeltilenler:

- İlk DLL önlemlerinden sonra `glu32.dll` hâlâ yükleniyordu; gecikmeli yükleme eklendi.
- Kurulum testi iki kez başarısız oldu. İlki testin yanlış düğmeyi aramasıydı. İkincisi gerçek bir hataydı: onay sayfasından sonra "İptal" düğmesinin yazısı bozuk çıkıyordu.

## İkinci inceleme

Düzeltmelerden sonra kaynak kod, kurulum betiği, iş akışları ve GitHub ayarları ilk listeye bakılmadan yeniden okundu. G-5 bu sırada bulundu. Kurulum dosyası sahte DLL'lerle ayrıca denendi. Kritik ya da yüksek önemde açık kalan bir bulgu yok.

## Bağımlılıklar

- 327 paket kilit dosyasında; Windows derlemesine bunların yaklaşık yarısı girer.
- `cargo-deny`: Windows hedefi için bilinen açık yok, lisans ve kaynak kuralları geçiyor.
- RUSTSEC-2026-0370, 0371 ve 0372 (`zvariant`, `zbus_names`, `zvariant_derive`: bakımı bırakılmış) kilit dosyasında görünür ama yalnızca Linux içindir, Windows programına girmez. **NOT APPLICABLE**
- RUSTSEC-2026-0752 (`zbus`, hizmet kilitlenmesi, 31 Aralık 2026) da yalnızca Linux içindir. Yine de kilit dosyası düzeltilmiş 5.19.3 sürümüne geçirildi; Windows derlemesine giren kütüphaneler değişmedi. **NOT APPLICABLE**
- Git geçmişinin tamamında bilinen anahtar ve parola biçimleri arandı, bulunmadı.

## GitHub ayarları

| Ayar | Değer |
| --- | --- |
| Görünürlük | Herkese açık. Girişsiz sayfa, zip ve klon denendi, çalışıyor. |
| Yazabilenler | Yalnızca depo sahibi. Başka ortak, davet, dağıtım anahtarı, webhook yok. |
| Pull request | Kapalı. API'den açma denemesi 404 verdi. |
| Dallar | Oluşturma, güncelleme, silme, zorla gönderme yalnızca yönetici |
| `main` | Silme ve zorla gönderme yönetici dahil herkese kapalı |
| Etiketler | Yalnızca yönetici açar; değiştirme ve silme herkese kapalı |
| Sürümler | Yayınlandıktan sonra değiştirilemez |
| Actions | Varsayılan yetki salt okunur; tam SHA zorunlu; yalnızca GitHub'ın ve adı verilen iki eylem |
| Yayın ortamı | Yalnızca `v*` etiketleri, depo sahibinin onayıyla |
| Uyarılar | Gizli bilgi taraması, gönderim engeli, Dependabot uyarıları ve özel açık bildirimi açık |

Pull request kapalı olduğu için Dependabot güncelleme isteği açamaz. Onun yerine uyarılar ve haftalık denetim var; güncellemeyi depo sahibi elle yapar.

## Kalan riskler

- Aynı kullanıcı hesabında çalışan kötü bir program EasyPeek'in dosyalarını değiştirebilir, onay penceresine tıklayabilir ya da adlandırılmış mutex'i önceden alıp açılmasını engelleyebilir. Aynı yetkideki programlara karşı Windows bir sınır sunmaz.
- Dosya imzasız. Ayrıntı: [RELEASE_TRUST.md](RELEASE_TRUST.md).
- DLL koruması tek bir bilgisayarda (AMD ekran kartı) ve GitHub'ın Windows makinesinde denendi.
- Gerçek oyunlarla ve hile korumalarıyla deneme yapılmadı.
- `accept-injected` test özelliği açık derlenen bir kopya, başka programların ürettiği tuşları da kabul eder. Yayın derlemesinde kapalıdır.

## Yalnızca depo sahibinin yapabilecekleri

- GitHub hesabında iki adımlı doğrulamayı ve kurulu GitHub Apps listesini kontrol etmek. Denetim bu iki bilgiye erişemedi.
- Yayın dosyalarını VirusTotal'da taratmak; site insan doğrulaması istiyor.
- Kod imzası için SignPath'e başvurmak.
- Sözleşmeyi bir hukukçuya inceletmek.

## Son değerlendirme

Bu incelemede, yetkisiz birinin EasyPeek üzerinden bilgisayara uzaktan erişmesini, kod çalıştırmasını ya da yetki yükseltmesini sağlayan bilinen bir yol kalmadı. Programın ağ kodu olmaması en büyük saldırı alanını ortadan kaldırıyor. Tam doğrulanamayan bir konu var: gerçek bir UAC onayıyla yönetici olarak açma (G-2). Bu sonuç bugünkü kod içindir; kesin güvenlik sözü değildir.
