# Güvenlik

## Açık bildirme

Güvenlik açığını herkese açık issue olarak yazma. Depodaki **Security > Report a vulnerability** bölümünden özel olarak bildir.

Yalnızca en son sürüm desteklenir.

## Antivirüs uyarısı görürsen

Klavye dinleyen, yeni ve imzasız programlar bazı antivirüslerde yanlış alarm verebilir. Önce dosyanın buradan geldiğini doğrula:

```powershell
gh attestation verify EasyPeek-windows-x64.zip -R Osman-Yavuz/EasyPeek
```

Doğrulama geçmezse dosyayı çalıştırma, sil ve bildir. Geçerse antivirüsün adını ve verdiği tehdit adını issue olarak yaz. Antivirüsünü kapatma.

## Programın yapabildikleri

- Klavye olaylarını düşük seviyeli bir Windows kancasıyla (`WH_KEYBOARD_LL`) görür. Kanca yalnızca listendeki bir oyun ya da EasyPeek penceresi öndeyken kurulur ve yalnızca seçtiğin tuşlara müdahale eder.
- Seçtiğin tuşları `SendInput` ile gönderir.
- Öndeki programın dosya adını ve yönetici yetkisiyle çalışıp çalışmadığını okur.
- Ayarlarını `%APPDATA%\EasyPeek\easypeek.toml` dosyasına yazar (yanında bir `easypeek.toml` varsa oraya). İstersen Windows başlangıcına kendini ekler.

Oyunların belleğine veya dosyalarına erişmez, sürücü kurmaz, kendi kodunda ağ bağlantısı açmaz.
