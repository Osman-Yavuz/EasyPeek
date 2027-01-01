# Nasıl çalışıyor ve neden böyle

## Parçalar

| Dosya | Görevi |
| --- | --- |
| `src/engine.rs` | Karar verir. Windows'u bilmez, bu yüzden tamamı test edilebilir. |
| `src/hook.rs` | Klavye kancası. Motorla birlikte kendi thread'inde yaşar. |
| `src/update.rs` | Açılışta GitHub'dan son sürüm numarasını okur. Programın tek ağ bağlantısı. |
| `src/config.rs` | Ayarlar, güvenli kayıt ve hangi programda çalışılacağı. |
| `src/rules.rs` | Oyunların kuralları. Kaynaklar [ban rehberinde](ban-rehberi.md). |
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
- **Öndeki pencere ayrıca yoklanır.** Windows, işlemci doluyken pencere değişimini bazen hiç bildirmiyor; bu, geliştirme sırasında yük altında ölçülerek bulundu. Yarım saniyede bir öndeki pencere karşılaştırılır, aynıysa hiçbir şey yapılmaz.
- **Raw input kaydı silinir.** winit klavyeyi raw input ile dinlediğinde, EasyPeek penceresi öndeyken kendi kancası çağrılmıyordu. Bu, geliştirme sırasında ölçülerek bulundu.
- **Kanca gerekmedikçe yok.** Yalnızca listedeki bir oyun ya da kendi penceremiz öndeyken kurulur. Öndeki program okunamıyorsa kurulmaz.
- **Ayar kaydı yarıda kalmaz.** Yeni dosya önce yanına yazılır, sonra eskisinin yerine konur.
- **Grafik gerekene kadar yüklenmez.** Gizli başlarken pencere hiç kurulmaz; ana thread yalnızca ileti bekler.
- **Klavye thread'i yavaşlatılmaz.** Windows 11 penceresiz programları tasarruf moduna alabilir ([SetThreadInformation](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-setthreadinformation)). Yalnızca bu thread bunun dışında tutulur.
- **Yönetici yetkisi istenmez.** Manifestte `asInvoker` yazar. Kullanıcı yine de yönetici olarak açarsa ayarlar yazılmaz: normal yetkiyle değiştirilebilen bir klasöre yüksek yetkiyle yazmak başka bir programa kapı açar.
- **DLL'ler yalnızca System32'den aranır.** Program "İndirilenler" klasöründen açılabilir; oraya konan sahte bir DLL çalışmamalı. `opengl32.dll` kendi bağımlılığını eski yolla aradığı için gecikmeli yüklenir. Bu, testle bulundu.
- **Her açılışta kapalı.** Açık kalmış bir ayar, kuralı değişen bir oyunda fark edilmeden çalışmasın.
- **Onay penceresi düz Windows denetimleriyle.** Ekran kartı sürücüsü olmayan bilgisayarda da açılır ve onaydan önce hiçbir şey yüklenmemiş olur.
- **C çalışma zamanı içeride.** VC++ paketi kurulu olmayan bilgisayarda da açılır.

## Ölçümler

Tek bir bilgisayarda (Windows 11, AMD ekran kartı) ölçüldü, seninki farklı olabilir.

| Ölçüm | Sonuç |
| --- | --- |
| Gizli başlangıçta bellek | 12 MB |
| Pencere açıkken bellek | 85-140 MB, çoğu ekran kartı sürücüsünün |
| Pencere bir kez açılıp kapatıldıktan sonra | 60-110 MB; sürücü belleği program kapanana kadar geri vermiyor |
| Arka planda işlemci | %0 |
| Tuş geçişi | ortanca 0,55-0,65 ms, %99'u 1,3 ms altında (500 deneme, test derlemesi) |

## Bilinen sınırlar

- Yönetici yetkisiyle çalışan bir oyuna ulaşmak için EasyPeek'i de elle yönetici olarak açman gerekir. Bu Windows'un kuralıdır. Doğrusu, oyunu yönetici olmadan açmaktır.
- Gönderilen tuşlar Windows tarafından "yazılımla üretildi" diye işaretlenir. Oyunlar bunu görebilir. Gizlenmeye çalışılmaz.
- Başka programların ürettiği tuşlar (örneğin AutoHotkey) dikkate alınmaz.
