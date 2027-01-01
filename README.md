# EasyPeek

Her klavyeye snap tap (SOCD) özelliği kazandıran, Rust ile yazılmış küçük bir Windows programı.

A basılıyken D'ye bastığında oyun yalnızca D'yi görür. D'yi bırakınca, A hâlâ basılıysa A geri gelir.

<p align="center">
  <a href="https://github.com/Osman-Yavuz/EasyPeek/releases/latest/download/EasyPeek-Kurulum-x64.exe"><img src="docs/indir.svg" alt="Kurulum programını indir (.exe)" width="400"></a>
</p>

<p align="center"><b>Kurmadan önce bil:</b> EasyPeek kullanmak oyun hesabının kapatılmasına yol açabilir. <a href="#yasal-bilgi-ve-riskler">Riskleri oku.</a></p>

## İndirme ve kurulum

### Kurulum programı ile (tavsiye edilir)

1. [EasyPeek kurulum programını](https://github.com/Osman-Yavuz/EasyPeek/releases/latest/download/EasyPeek-Kurulum-x64.exe) indir ve aç. Yönetici yetkisi istemez.
2. Windows "Kişisel bilgisayarınızı korudu" derse nedeni programın imzasız olmasıdır. Dosyayı yukarıdaki düğmeden indirdiysen "Ek bilgi", sonra "Yine de çalıştır" de. Emin değilsen önce [dosyayı doğrula](#windows-uyarısı-ve-virüs-taraması).
3. Sözleşmeyi ve riskleri oku, iki kutuyu işaretle. Kabul etmezsen hiçbir şey kurulmaz.
4. Seçenekleri belirle: masaüstüne kısayol, Başlat menüsüne kısayol, Windows açılınca başlatma.
5. EasyPeek'i ve oyununu aç. EasyPeek'te "Oyun ekle" ile oyununu listeye al. Kuralları izin vermeyen oyunlar eklenemez, diğerlerinde önce ban riski uyarısı çıkar.
6. Soldaki düğmeyle ya da `Ctrl+Alt+F8` ile aç. Güvenlik için her açılışta kapalı başlar.

### Kurulumsuz (taşınabilir)

[Zip dosyasını](https://github.com/Osman-Yavuz/EasyPeek/releases/latest/download/EasyPeek-windows-x64.zip) indir, bir klasöre çıkar ve `EasyPeek.exe` dosyasını aç. Sözleşme ilk açılışta sorulur. Sonrası yukarıdaki 5. ve 6. adımla aynıdır.

![EasyPeek penceresi: A ve D tuşlarının canlı izi](docs/ekran.png)

*In English: EasyPeek adds snap tap / SOCD cleaning to any keyboard on Windows. The interface is in Turkish.*

## Yasal bilgi ve riskler

**Kurmadan önce oku. EasyPeek kullanmak oyun hesabının geçici ya da kalıcı olarak kapatılmasına yol açabilir.**

- **Her oyun izin vermez.** Counter-Strike 2 resmi sunucularında yasak ve maçtan atılırsın. Birçok oyun ise makroları yasaklıyor, snap tap için bir şey söylemiyor. Oyununa [ban rehberinden](docs/ban-rehberi.md) bak.
- **Ban garantisi yok.** Kararı oyunun yapımcısı verir. EasyPeek tespitten kaçmak için hiçbir şey yapmaz.
- **Sözleşme zorunlu.** Kurulumda ve ilk açılışta sözleşme ile riskleri ayrı ayrı kabul etmen istenir. Kabul etmezsen hiçbir şey kurulmaz.

Sözleşme: [Türkçe](EULA.tr.md), [English](EULA.en.md). Ayrıca: [risk bildirimi](docs/legal/RISK_DISCLOSURE.md), [gizlilik](docs/legal/PRIVACY.md), [onay nasıl işliyor](docs/legal/ACCEPTANCE_FLOW.md).

Kaynak kod [MIT](LICENSE) lisanslıdır. Sözleşme bu lisansın verdiği hakları kısıtlamaz.

## Windows uyarısı ve virüs taraması

`.exe` dosyaları imzasız olduğu için Windows SmartScreen "bilinmeyen yayıncı" uyarısı gösterebilir. Klavye dinleyen programlar bazı antivirüslerde yanlış alarm da verebilir: önceki bir derlemede VirusTotal'daki 70 motordan yalnızca Microsoft uyarı verdi. Temiz sonuç da tek başına güvenlik kanıtı değildir.

Dosyanın bu depodan geldiğini [GitHub CLI](https://cli.github.com) ile doğrulayabilirsin:

```powershell
gh attestation verify EasyPeek-Kurulum-x64.exe -R Osman-Yavuz/EasyPeek
```

Doğrulama geçmezse dosyayı çalıştırma ve sil. Antivirüsünü kapatma; uyarı görürsen [buradaki adımları](SECURITY.md#antivirüs-uyarısı-görürsen) izle.

## Ayarlar ve kaldırma

Windows 10 ve 11 (64 bit) içindir.

**Ayarların kalıcıdır.** Yalnızca açık/kapalı durumu saklanmaz, program hep kapalı başlar. Ayarlar `%APPDATA%\EasyPeek\easypeek.toml` dosyasında durur; programı kapatman, taşıman ya da güncellemen onları silmez. Ayarları programla birlikte taşımak istersen (USB bellek gibi) `EasyPeek.exe` dosyasının yanına boş bir `easypeek.toml` koy.

**Güncelleme:** Yeni sürüm çıkınca EasyPeek penceresinde bir kutu görünür. "İndir" deyince kurulum dosyası tarayıcında GitHub'dan iner; EasyPeek'ten çık ve dosyayı aç. Kurulum eski programın yerine geçer ve aynı klasördeki eski kurulum dosyalarını siler (istemezsen kutunun işaretini kaldır). Hiçbir şey kendiliğinden inmez ve kurulmaz. Taşınabilir sürümü kullanıyorsan yeni zip dosyasını kendin indir.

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

- **Tek ağ bağlantısı:** Program her açılışta GitHub'a yeni sürüm olup olmadığını sorar. Başka hiçbir yere bağlanmaz, telemetri yoktur. Bu kısmın tamamı [`src/update.rs`](src/update.rs). Pencereden kapatabilirsin.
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
