# Güvenlik

## Açık bildirme

Güvenlik açığını herkese açık issue olarak yazma. Depodaki **Security > Report a vulnerability** bölümünden özel olarak bildir.

Yalnızca en son sürüm desteklenir.

## Programın yapabildikleri

- Klavye olaylarını düşük seviyeli bir Windows kancasıyla (`WH_KEYBOARD_LL`) görür. Yalnızca seçtiğin tuşlara müdahale eder.
- Seçtiğin tuşları `SendInput` ile gönderir.
- Öndeki programın dosya adını ve yönetici yetkisiyle çalışıp çalışmadığını okur.
- Kendi klasörüne `easypeek.toml` yazar. İstersen Windows başlangıcına kendini ekler.

Oyunların belleğine veya dosyalarına erişmez, sürücü kurmaz, kendi kodunda ağ bağlantısı açmaz.
