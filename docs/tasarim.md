# Nasıl çalışıyor ve neden böyle

## Parçalar

| Dosya | Görevi |
| --- | --- |
| `src/engine.rs` | Karar verir. Windows'u bilmez, bu yüzden tamamı test edilebilir. |
| `src/hook.rs` | Klavye kancası. Motorla birlikte kendi thread'inde yaşar. |
| `src/config.rs` | Ayarlar ve hangi programda çalışılacağı. |
| `src/ui.rs` | Pencere ve bildirim alanı simgesi. |
| `src/win.rs` | Küçük Windows yardımcıları. |

## Kararlar

Benzer projelerin ([SnapKey](https://github.com/cafali/SnapKey), [hitboxer](https://github.com/valignatev/hitboxer), [Free-Snap-Tap](https://github.com/wasiejen/Free-Snap-Tap)) hata kayıtları okundu. Kod kopyalanmadı.

| Orada yaşanan sorun | Buradaki çözüm |
| --- | --- |
| Tuş takılı kalıyor (SnapKey 49, 52, 61) | Oyuna giden tuşlar her zaman basılı tuşların alt kümesidir. Rastgele dizilerle test edilir. Pencere ya da masaüstü değişince durum temizlenir. |
| Ok tuşları numpad gibi algılanıyor (SnapKey 97) | Uzatılmış tuş biti hem okunur hem gönderilir. |
| Klavye düzeni değişince harfler karışıyor (SnapKey 95) | Tuşlar harfle değil tarama koduyla tanınır. |
| Hile koruması açıkken WASD hiç çalışmıyor (Free-Snap-Tap 74) | Tek tuş basılıyken gerçek olay aynen geçer. Gönderim başarısız olursa gerçek tuşlara dönülür. |
| Gecikme ve ekran takılması (hitboxer 67, 71) | Tuş yolunda kilit yok. Oyundayken arayüz çizilmez. |

Diğerleri:

- **Bırak, sonra bas.** İki olay tek `SendInput` çağrısında gider; Windows araya başka girdi sokmaz ([SendInput](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-sendinput)).
- **Kanca tazelenir.** Windows 7'den beri zaman aşımına uğrayan kanca haber verilmeden silinebilir ([LowLevelKeyboardProc](https://learn.microsoft.com/windows/win32/winmsg/lowlevelkeyboardproc)). Her pencere değişiminde yenisi kurulur.
- **Raw input kaydı silinir.** winit klavyeyi raw input ile dinlediğinde, EasyPeek penceresi öndeyken kendi kancası çağrılmıyordu. Bu, geliştirme sırasında ölçülerek bulundu.
- **Bilinmeyen programda kapalı.** Öndeki program okunamıyorsa EasyPeek duraklar.

## Bilinen sınırlar

- Yönetici yetkisiyle çalışan bir oyuna ulaşmak için EasyPeek'in de yönetici olarak açılması gerekir. Bu Windows'un kuralıdır.
- Gönderilen tuşlar Windows tarafından "yazılımla üretildi" diye işaretlenir. Oyunlar bunu görebilir. Gizlenmeye çalışılmaz.
- Başka programların ürettiği tuşlar (örneğin AutoHotkey) dikkate alınmaz.
