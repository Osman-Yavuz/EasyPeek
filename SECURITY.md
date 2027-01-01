# Güvenlik

## Açık bildirme

Güvenlik açığını herkese açık issue olarak yazma. [Buradan özel olarak bildir](https://github.com/Osman-Yavuz/EasyPeek/security/advisories/new).

Yalnızca en son sürüm desteklenir.

Açığı, düzeltme yayınlanana kadar gizli tut. Düzeltmeden sonra ayrıntılar bir güvenlik duyurusuyla açıklanır.

*In English: please report a vulnerability privately through [this form](https://github.com/Osman-Yavuz/EasyPeek/security/advisories/new), not as a public issue. Keep it private until a fix is released; public disclosure follows in a security advisory. Only the latest version is supported.*

## Antivirüs uyarısı görürsen

Klavye dinleyen, yeni ve imzasız programlar bazı antivirüslerde yanlış alarm verebilir. Önce dosyanın buradan geldiğini doğrula:

```powershell
gh attestation verify EasyPeek-Kurulum-x64.exe -R Osman-Yavuz/EasyPeek
```

Doğrulama geçmezse dosyayı çalıştırma, sil ve bildir. Geçerse antivirüsün adını ve verdiği tehdit adını issue olarak yaz. Antivirüsünü kapatma.

## Programın yapabildikleri

- Klavye olaylarını düşük seviyeli bir Windows kancasıyla (`WH_KEYBOARD_LL`) görür. Kanca yalnızca listendeki bir oyun ya da EasyPeek penceresi öndeyken kurulur ve yalnızca seçtiğin tuşlara müdahale eder.
- Seçtiğin tuşları `SendInput` ile gönderir.
- Öndeki programın dosya adını ve yönetici yetkisiyle çalışıp çalışmadığını okur.
- Ayarlarını `%APPDATA%\EasyPeek\easypeek.toml` dosyasına yazar (yanında bir `easypeek.toml` varsa oraya). İstersen Windows başlangıcına kendini ekler.
- Sözleşme onayını `%APPDATA%\EasyPeek\kabul.toml` dosyasına yazar.

Bunların hiçbiri sözleşmeyi kabul etmenden önce olmaz.

Oyunların belleğine veya dosyalarına erişmez, sürücü kurmaz, açılışta GitHub'a son sürümü sormak dışında ağ bağlantısı açmaz, güncellemeyi kendiliğinden indirmez, kendini yönetici yetkisiyle yeniden başlatmaz. Sen yönetici olarak açarsan ayar dosyalarına yazmaz.

Son denetim: [docs/security/AUDIT.md](docs/security/AUDIT.md)
