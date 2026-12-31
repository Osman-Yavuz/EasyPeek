# Güvenlik denetimi

Tarih: 1 Ocak 2027. Kapsam: bütün kaynak kod, derleme betikleri, kurulum programı, iş akışları, bağımlılıklar, Git geçmişi ve depo ayarları. Denetimi projenin geliştirilmesinde kullanılan yapay zekâ aracı yaptı; bağımsız bir kuruluş incelemedi. **Hiçbir denetim bir programın yüzde yüz güvenli olduğunu göstermez.**

## Mimari ve saldırı yüzeyi

Tek süreç, yönetici yetkisi yok. Girdiler: klavye olayları, ayar ve onay dosyaları, komut satırı (`--gizli`), öndeki programın dosya adı, aynı oturumdaki programların pencere mesajları.

| Alan | Durum |
| --- | --- |
| Ağ, SSRF, TLS, kimlik doğrulama, kendini güncelleme | NOT APPLICABLE: ağ kodu yok, çalışırken 0 bağlantı ölçüldü |
| Komut çalıştırma, argüman ekleme | NOT APPLICABLE: program başka süreç başlatmaz |
| DLL arama yolu | Açık bulundu, aşağıda G-1 |
| Yetki yükseltme, bağlantı izleme, yarış | Açık bulundu, G-2 |
| Dosya okuma ve ayrıştırma, hizmet dışı bırakma | Açık bulundu, G-3 |
| Klavye girdisinin yanlış yerde işlenmesi | Açık bulundu, G-4 |
| Bellek güvenliği | Açık bulundu, G-5 |
| Süreçler arası iletişim | Adlandırılmış olay ve mutex; veri taşımaz. Aşağıda kalan riskler |
| Geçici dosyalar | `easypeek.yeni.toml`, G-2 ile birlikte düzeltildi |
| Tedarik zinciri ve yayın | G-6, G-7 |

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
- **Test:** Kod incelemesi; otomatik test yok, çünkü yayın derlemesi yazılımla üretilen tuşu almaz.
- **Durum: FIXED BUT NOT FULLY VERIFIED**

### G-5 Onay penceresinde tanımsız davranış olasılığı — düşük

- **Neden:** Bu denetimde yazılan pencere kodu, Windows'un iç içe çağrısında aynı veriye iki değiştirilebilir erişim oluşturabiliyordu. İkinci incelemede bulundu, bir hata üretmedi. Sömürülebilir bir yolu bulunmadığı için puan verilmedi.
- **Düzeltme:** Alanlar `Cell` oldu ([`src/consent_window.rs`](../../src/consent_window.rs)).
- **Test:** Kod incelemesi; pencerenin bütün senaryoları değişiklikten sonra yeniden geçti.
- **Durum: FIXED AND VERIFIED**

### G-6 Yayın işinin gereksiz yazma yetkisi — orta (süreç ayarı, CVSS verilmedi)

- **Neden:** Bağımlılıkların derleme betikleri, depoya yazabilen ve köken belgesi imzalayabilen bir işte çalışıyordu.
- **Düzeltme:** Derleme okuma yetkisiyle, yayın ayrı bir işte ve depo sahibinin onayıyla ([`release.yml`](../../.github/workflows/release.yml)).
- **Test:** Paketleme adımları bir deneme dalında çalıştırıldı. Gerçek sürüm etiketi açılmadığı için yayın işi denenmedi.
- **Durum: FIXED BUT NOT FULLY VERIFIED**

### G-7 Korumasız dal ve etiketler — orta (depo ayarı, CVSS verilmedi)

- **Neden:** `main` silinebilir ya da geçmişi değiştirilebilirdi, etiketler korunmuyordu.
- **Düzeltme:** Aşağıdaki GitHub ayarları.
- **Test:** Ayarlar API'den geri okundu. Yıkıcı deneme yapılmadı.
- **Durum: FIXED AND VERIFIED**

## Bağımlılıklar

- 327 paket kilit dosyasında; Windows derlemesine bunların yaklaşık yarısı girer.
- `cargo-deny`: Windows hedefi için bilinen açık yok, lisans ve kaynak kuralları geçiyor.
- RUSTSEC-2026-0370, 0371 ve 0372 (`zvariant`, `zbus_names`, `zvariant_derive`: bakımı bırakılmış) kilit dosyasında görünür ama yalnızca Linux içindir, Windows programına girmez. **NOT APPLICABLE**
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
