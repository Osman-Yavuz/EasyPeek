# EasyPeek

Her klavyeye snap tap (SOCD) özelliği kazandıran, Rust ile yazılmış küçük bir Windows programı.

A basılıyken D'ye bastığında oyun yalnızca D'yi görür. D'yi bırakınca, A hâlâ basılıysa A geri gelir.

![EasyPeek penceresi: A ve D tuşlarının canlı izi](docs/ekran.png)

*In English: EasyPeek adds snap tap / SOCD cleaning to any keyboard on Windows. The interface is in Turkish.*

## Kullanmadan önce

- **Her oyun izin vermez.** Counter-Strike 2 resmi sunucularında yasak ve maçtan atılırsın. Birçok oyun ise makroları yasaklıyor, snap tap için bir şey söylemiyor. Oyununa [ban rehberinden](docs/ban-rehberi.md) bak.
- **Ban garantisi yok.** Kararı oyunun yapımcısı verir. EasyPeek tespitten kaçmak için hiçbir şey yapmaz.
- **Hile koruması engelleyebilir.** Bazı korumalar yazılımla gönderilen tuşları almaz. O oyunda EasyPeek kullanılamaz.

## Kurulum

1. [Releases](https://github.com/Osman-Yavuz/EasyPeek/releases) sayfasından zip dosyasını indir ve bir klasöre çıkar.
2. `EasyPeek.exe` dosyasını aç. Başka bir şey kurman gerekmez.
3. Oyununu aç, EasyPeek'e dön ve "Oyun ekle" ile listene al. EasyPeek yalnızca listendeki oyunlarda çalışır.

Windows 10 ve 11 (64 bit) içindir.

**Ayarların kalıcıdır.** `%APPDATA%\EasyPeek\easypeek.toml` dosyasında durur; programı kapatman, taşıman ya da güncellemen onları silmez. Ayarları programla birlikte taşımak istersen (USB bellek gibi) `EasyPeek.exe` dosyasının yanına boş bir `easypeek.toml` koy.

**Kaldırmak için** "Windows açılınca başlat" ayarını kapat, sağ alttaki simgeden çık, programın klasörünü ve `%APPDATA%\EasyPeek` klasörünü sil.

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
- **Kayıt yok:** Bastığın tuşlar diske yazılmaz. Yazılan tek şey ayar dosyan `easypeek.toml` (bozulursa bir kopyası `easypeek.bozuk.toml` adıyla saklanır). "Windows açılınca başlat" dersen bir kayıt defteri değeri eklenir.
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

Testler:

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
- [Güvenlik açığı bildirme](SECURITY.md)
- [Değişiklikler](CHANGELOG.md)

## Lisans

[MIT](LICENSE). Kullanılan kütüphanelerin lisansları: [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
