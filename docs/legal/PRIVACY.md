# Gizlilik açıklaması

Bu açıklama sözleşmenin parçası değildir ve senden onay istemez; yalnızca bilgi verir.

- **EasyPeek hiçbir bilgiyi dışarı göndermez.** Ağ bağlantısı kurmaz, hesap istemez, kullanım istatistiği toplamaz.
- **Bastığın tuşlar kaydedilmez.** Klavye yalnızca listendeki bir oyun ya da EasyPeek penceresi öndeyken dinlenir; tuşlar bellekte işlenir, diske yazılmaz.

## Bilgisayarında tutulanlar

| Nerede | Ne |
| --- | --- |
| `%APPDATA%\EasyPeek\kabul.toml` | Kabul ettiğin sözleşmenin sürümü ve SHA-256 özeti, kabul tarihi (UTC), EasyPeek sürümü, onay ekranının sürümü. Ad, IP ya da bilgisayar kimliği yoktur. |
| `%APPDATA%\EasyPeek\easypeek.toml` | Tuş çiftlerin, oyun listen ve pencere ayarın. |
| `easypeek.bozuk.toml` (aynı klasörde) | Yalnızca ayar dosyan okunamazsa: eski dosyanın kendisi. |
| `HKCU\...\Run` içindeki `EasyPeek` değeri | Yalnızca "Windows açılınca başlat" dersen. |

Bu dosyaları istediğin zaman silebilirsin. `kabul.toml` silinirse sözleşme yeniden sorulur.

GitHub'dan indirme yaptığında ya da issue açtığında GitHub'ın kendi gizlilik kuralları geçerlidir.

*In English: EasyPeek sends nothing anywhere and does not record keystrokes. It keeps your settings and a small acceptance record (agreement version and hash, UTC date, program version) only on your own computer.*
