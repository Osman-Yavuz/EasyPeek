# Gizlilik açıklaması

Bu açıklama sözleşmenin parçası değildir ve senden onay istemez; yalnızca bilgi verir.

- **EasyPeek bize hiçbir bilgi göndermez.** Hesap istemez, kullanım istatistiği toplamaz. Bize ait bir sunucu yoktur.
- **Tek bağlantı GitHub'adır.** Program her açılışta `github.com` adresine "son sürüm hangisi?" diye sorar. İstekte yalnızca programın adı (`EasyPeek`) vardır; sürümün, ayarların, oyun listen ve tuşların gönderilmez, çerez kullanılmaz. GitHub, her web sitesi gibi, IP adresini görür ve [kendi gizlilik kurallarını](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement) uygular.
- **Kapatabilirsin.** Pencerede "Açılışta yeni sürüm var mı diye GitHub'a bak" kutusunun işaretini kaldır. EasyPeek'i yönetici olarak açarsan da sorulmaz.
- **Bastığın tuşlar kaydedilmez.** Klavye yalnızca listendeki bir oyun ya da EasyPeek penceresi öndeyken dinlenir; tuşlar bellekte işlenir, diske yazılmaz.

## Bilgisayarında tutulanlar

| Nerede | Ne |
| --- | --- |
| `%APPDATA%\EasyPeek\kabul.toml` | Kabul ettiğin sözleşmenin sürümü ve SHA-256 özeti, kabul tarihi (UTC), EasyPeek sürümü, onay ekranının sürümü. Ad, IP ya da bilgisayar kimliği yoktur. |
| `%APPDATA%\EasyPeek\easypeek.toml` | Tuş çiftlerin, oyun listen, pencere ve güncelleme ayarın. |
| `easypeek.bozuk.toml` (aynı klasörde) | Yalnızca ayar dosyan okunamazsa: eski dosyanın kendisi. |
| `HKCU\...\Run` içindeki `EasyPeek` değeri | Yalnızca kurulumda ya da programda "Windows açılınca başlat" dersen. |

Bu dosyaları istediğin zaman silebilirsin. `kabul.toml` silinirse sözleşme yeniden sorulur.

"İndir" dediğinde ya da GitHub'dan başka bir indirme yaptığında ya da issue açtığında GitHub'ın kendi gizlilik kuralları geçerlidir.

*In English: EasyPeek does not record keystrokes and sends the publisher nothing. At each start it asks github.com for the latest version number; the request carries only the program name, and GitHub sees your IP address. You can turn this off in the program window. EasyPeek keeps your settings and a small acceptance record (agreement version and hash, UTC date, program version) only on your own computer.*
