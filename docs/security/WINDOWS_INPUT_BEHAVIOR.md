# Windows girdi davranışı

EasyPeek'in klavyeyle ne yaptığı, kod yerleri ve ölçümleriyle. Kaynaklar 1 Ocak 2027'de okundu.

| Davranış | Teknik neden | Kod | Kaynak |
| --- | --- | --- | --- |
| `WH_KEYBOARD_LL` kancası yalnızca listedeki oyun ya da kendi penceresi öndeyken kurulur, diğer zamanlarda kaldırılır. | Bir tuşu oyuna varmadan durdurmanın sürücüsüz tek belgelenmiş yolu | `sync_hook`, `on_key` ([`hook.rs`](../../src/hook.rs)) | [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc) |
| Tuşlar `SendInput` ile, tarama koduyla gönderilir. | Oyunlar çoğunlukla tarama kodunu okur | `inject` ([`hook.rs`](../../src/hook.rs)) | [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) |
| Başka programların ürettiği tuşlara dokunulmaz. | `LLKHF_INJECTED` işareti ve kendi imzamız | `on_key` | [KBDLLHOOKSTRUCT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-kbdllhookstruct) |
| Yönetici yetkili oyuna ulaşılamaz ve kullanıcıya söylenir. | Windows, düşük yetkiliden yükseğe girdiyi engeller (UIPI) | `foreground` ([`win.rs`](../../src/win.rs)) | SendInput sayfası |
| Gönderim engellenirse gerçek tuş olduğu gibi geçer. | Oyuncu tuşsuz kalmasın | `injection_failed` ([`engine.rs`](../../src/engine.rs)) | |
| Tuş atama yalnızca kendi penceresi öndeyken yapılır, pencere değişince iptal olur. | Başka programda basılan tuş yakalanmasın | `refresh_foreground` ([`hook.rs`](../../src/hook.rs)) | |

Windows, zaman aşımına uğrayan kancayı haber vermeden kaldırabilir. Bu yüzden her pencere değişiminde yenisi kurulur ve tuşların gerçek durumu yeniden okunur.

## Ölçümler

1 Ocak 2027, tek bir Windows 11 (26300) bilgisayar:

| Ölçüm | Sonuç |
| --- | --- |
| Basıştan Windows'un yeni durumu görmesine kadar geçen süre (500 hızlı geçiş) | ortanca 0,65 ms, %99'u 1,22 ms altında, en kötü 1,64 ms |
| Takılı kalan tuş | 0 |
| Gizli başlangıç | 11 MB bellek, işlemci %0,00 |
| Pencere açıkken | 97 MB bellek |
| Pencere kapatılınca, simgede | 60 MB bellek, işlemci %0,00 |
| Ağ bağlantısı | 0 (v0.1.1 ve öncesi). v0.1.2'den beri açılışta GitHub'a tek sürüm sorusu gider. |

Tuşlar testte yazılımla üretildi (`accept-injected` test derlemesi, F13/F14). Yayınlanan sürümde bu özellik kapalıdır.

## Kalan riskler ve denenmeyenler

- Gerçek oyunda ve fiziksel klavyeyle otomatik ölçüm yapılmadı.
- Aynı tuşlara müdahale eden başka bir program açıksa sonuç kancaların sırasına bağlıdır.
- Uygulamanın yönetici olarak açıldığı durum (ayarların yazılmaması) gerçek bir UAC onayıyla denenmedi.
