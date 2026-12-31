# EasyPeek

Her klavyeye snap tap (SOCD) özelliği kazandıran, Rust ile yazılmış küçük bir Windows programı.

A basılıyken D'ye bastığında oyun yalnızca D'yi görür. D'yi bırakınca, A hâlâ basılıysa A geri gelir.

![EasyPeek penceresi: A ve D tuşlarının canlı izi](docs/ekran.png)

*In English: EasyPeek adds snap tap / SOCD cleaning to any keyboard on Windows. The interface is in Turkish.*

## Yasal bilgi ve riskler

**Kurmadan önce oku. EasyPeek kullanmak oyun hesabının geçici ya da kalıcı olarak kapatılmasına yol açabilir.**

- **Her oyun izin vermez.** Counter-Strike 2 resmi sunucularında yasak ve maçtan atılırsın. Birçok oyun ise makroları yasaklıyor, snap tap için bir şey söylemiyor. Oyununa [ban rehberinden](docs/ban-rehberi.md) bak.
- **Ban garantisi yok.** Kararı oyunun yapımcısı verir. EasyPeek tespitten kaçmak için hiçbir şey yapmaz.
- **Sözleşme zorunlu.** Kurulumda ve ilk açılışta sözleşme ile riskleri ayrı ayrı kabul etmen istenir. Kabul etmezsen hiçbir şey kurulmaz.

Sözleşme: [Türkçe](EULA.tr.md), [English](EULA.en.md). Ayrıca: [risk bildirimi](docs/legal/RISK_DISCLOSURE.md), [gizlilik](docs/legal/PRIVACY.md), [onay nasıl işliyor](docs/legal/ACCEPTANCE_FLOW.md).

Kaynak kod [MIT](LICENSE) lisanslıdır. Sözleşme bu lisansın verdiği hakları kısıtlamaz.

## Kurulum

[Releases](https://github.com/Osman-Yavuz/EasyPeek/releases) sayfasından birini indir. Henüz yayınlanmış sürüm yoksa [kaynaktan derleyebilirsin](#kaynaktan-derleme).

- **Kurulum programı** (`EasyPeek-Kurulum-x64.exe`): Yönetici yetkisi istemez. Sözleşme ekranda okunup kabul edilmeden kurmaz, bu yüzden sessiz kurulum yoktur.
- **Taşınabilir** (`EasyPeek-windows-x64.zip`): Bir klasöre çıkar, `EasyPeek.exe` dosyasını aç.

Sonra:

1. Oyununu aç, EasyPeek'e dön ve "Oyun ekle" ile listene al. EasyPeek yalnızca listendeki oyunlarda çalışır. Kuralları izin vermeyen oyunlar eklenemez.
2. EasyPeek'i soldaki düğmeyle ya da `Ctrl+Alt+F8` ile aç. Güvenlik için her açılışta kapalı başlar.

Windows 10 ve 11 (64 bit) içindir.

**Diğer ayarların kalıcıdır.** `%APPDATA%\EasyPeek\easypeek.toml` dosyasında durur; programı kapatman, taşıman ya da güncellemen onları silmez. Ayarları programla birlikte taşımak istersen (USB bellek gibi) `EasyPeek.exe` dosyasının yanına boş bir `easypeek.toml` koy.

**Kaldırmak için** kurulum programını kullandıysan Windows Ayarlar > Uygulamalar bölümünden kaldır. Taşınabilir sürümde "Windows açılınca başlat" ayarını kapat, sağ alttaki simgeden çık, programın klasörünü ve `%APPDATA%\EasyPeek` klasörünü sil.

## Kurallar

| Kural | İki tuş birden basılıyken |
| --- | --- |
| Son basılan kazanır | Yeni basılan geçerli olur (snap tap) |
| İkisi birden basılıysa dur | Hiçbiri gitmez |
| İlk basılan kazanır | İlk tuş bırakılana kadar ikincisi beklenir |
| Hep şu tuş kazanır | Seçtiğin tuş geçerli olur |

`Ctrl+Alt+F8` her yerden açıp kapatır.

## Neden güvenebilirsin

Bu program klavyeni dinler. Bu yüzden söze değil, kontrol edebileceğin şeylere bak:

- **Ağ yok:** Programın kendi kodunda ağ bağlantısı kuran hiçbir çağrı yok. Güncelleme kontrolü ve telemetri de yok.
- **Kayıt yok:** Bastığın tuşlar diske yazılmaz. Yazılanlar ayar dosyan `easypeek.toml` (bozulursa `easypeek.bozuk.toml` adıyla saklanır) ve sözleşme onayın `kabul.toml`. "Windows açılınca başlat" dersen bir kayıt defteri değeri eklenir.
- **Gerekmedikçe dinlemez:** Klavye kancası yalnızca listendeki bir oyun ya da EasyPeek penceresi öndeyken kurulur. Başka programlarda klavyen hiç dinlenmez.
- **Kısa kod:** Klavyeyi dinleyen kısmın tamamı [`src/hook.rs`](src/hook.rs), karar veren kısım [`src/engine.rs`](src/engine.rs).
- **Derleme kanıtı:** Yayınlanan dosyaları GitHub, bu depodaki koddan derler ve imzalı bir köken belgesi (attestation) üretir. Kendin doğrula:

  ```powershell
  gh attestation verify EasyPeek-windows-x64.zip -R Osman-Yavuz/EasyPeek
  ```

- **Özet değeri:** Her sürümde `SHA256SUMS.txt` bulunur.

  ```powershell
  Get-FileHash EasyPeek-windows-x64.zip
  ```

### Code signing policy

`.exe` dosyası henüz bir kod imzalama sertifikasıyla imzalı değil. Bu nedenle Windows SmartScreen ilk açılışta "bilinmeyen yayıncı" uyarısı gösterebilir. Ayrıntılar: [CODE_SIGNING.md](CODE_SIGNING.md).

## Kaynaktan derleme

[Rust](https://rustup.rs) ve Visual Studio C++ derleme araçları gerekir.

```powershell
cargo build --release --locked
```

Testler (onay pencereleri kendiliğinden açılıp kapanır, EasyPeek açıksa önce kapat):

```powershell
cargo test --locked
```

```powershell
cargo test --locked --features accept-injected --test e2e
```

İkincisi gerçek Windows girdi yolunu F13/F14 tuşlarıyla dener. `accept-injected` yalnızca test içindir, yayınlanan sürümde kapalıdır.

## Belgeler

- [Ban riski ve oyunların kuralları](docs/ban-rehberi.md)
- [Nasıl çalışıyor ve neden böyle](docs/tasarim.md)
- Güvenlik: [açık bildirme](SECURITY.md), [denetim raporu](docs/security/AUDIT.md), [anti-cheat uyumu](docs/security/ANTI_CHEAT_COMPATIBILITY.md), [girdi davranışı](docs/security/WINDOWS_INPUT_BEHAVIOR.md), [yanlış alarmlar](docs/security/FALSE_POSITIVE_THREAT_MODEL.md), [yayın güveni](docs/security/RELEASE_TRUST.md)
- [Hukuki dayanak ve açık konular](docs/legal/LEGAL_COMPLIANCE.md)
- [Değişiklikler](CHANGELOG.md)

## Katkı

Hata ve önerilerini issue olarak yaz. Pull request kabul edilmiyor; kodu çatallayıp (fork) istediğin gibi değiştirebilirsin.

## Lisans

[MIT](LICENSE). Kullanılan kütüphanelerin lisansları: [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
