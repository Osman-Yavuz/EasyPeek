# Onay akışı

Sözleşme kabul edilmeden EasyPeek kurulmaz ve çalışmaz.

## Kurulum programı

1. Dil seçilir.
2. İlk sayfada sözleşmenin tamamı ve risk bildirimi görünür. İki ayrı kutu boş gelir. İkisi de işaretlenene kadar devam düğmesi kapalıdır.
3. **Kabul:** dosyalar ancak bundan sonra kopyalanır. Kurulum bitince onay kaydı yazılır.
4. **Ret:** kullanıcıya bilgi verilir ve kurulum kapanır. Dosya, kısayol, kayıt defteri değeri, ayar klasörü ya da arka plan süreci oluşmaz. Kurulum programının kendi geçici klasörü silinir. İndirdiğin kurulum dosyasına dokunulmaz.
5. **Güncellemede ret:** kurulu sürüm, ayarlar ve eski onay kaydı olduğu gibi kalır.

`/SILENT` ve `/VERYSILENT` kurulumu reddedilir. Onayı komut satırından veren bir seçenek yoktur. Onay, dosyalar kopyalanmadan hemen önce ikinci kez denetlenir.

Kod: [`installer/EasyPeek.iss`](../../installer/EasyPeek.iss)

## Taşınabilir sürüm

İlk açılışta aynı metin, iki kutu ve iki düğme görünür. Kabulden önce ayar okunmaz, klavye kancası kurulmaz, simge çıkmaz ve hiçbir şey yazılmaz. Ret, programı kapatır; `EasyPeek.exe` kendini silmez.

Kod: `agreed` ([`src/main.rs`](../../src/main.rs)), [`src/consent.rs`](../../src/consent.rs), [`src/consent_window.rs`](../../src/consent_window.rs)

## Onay kaydı

`%APPDATA%\EasyPeek\kabul.toml`:

```toml
eula_version = "1.0"
eula_sha256 = "..."
accepted_utc = "2027-01-01T09:30:00Z"
easypeek_version = "0.1.0"
mechanism = 1
```

Kişisel bilgi içermez ve bilgisayardan çıkmaz. Kayıt, programın yanına konulan bir dosyadan okunmaz; yoksa zip dosyasını paylaşan biri başkasının yerine onaylamış olurdu.

**Ne zaman yeniden sorulur:** sözleşme sürümü, metnin tek bir harfi ya da onay ekranının sürümü değişince; kayıt silinir ya da bozulursa. Her açılışta sorulmaz. Kurulum programı ise her çalıştırılışında sorar.

## Metin tek kaynaktan gelir

`EULA.tr.md` ve `EULA.en.md` hem programa hem kurulum programına derleme sırasında konur. Kabul ettiğin metnin özetini kendin karşılaştırabilirsin:

```powershell
Get-FileHash EULA.tr.md
```

Her sürümün açıklamasında o sürümün sözleşmesine bağlantı, sözleşme sürümü ve SHA-256 özeti bulunur.

## Sınırı

Kod açıktır ve onay kaydı kullanıcının kendi bilgisayarındadır. Kaydı elle yazan ya da programı değiştirip derleyen biri ekranı atlayabilir. Bunu teknik olarak önlemenin yolu yoktur; böyle bir durumda onaya değil, kişinin bilerek atladığı bir ekrana bakılır.

## Testler

[`tests/onay.rs`](../../tests/onay.rs) gerçek programı ve gerçek kurulum dosyasını çalıştırır; dosyalara, kayıt defterine, başlangıç kaydına, hizmetlere, sürücülere, zamanlanmış görevlere, süreçlere ve thread'lere bakar. Her değişiklikte GitHub'ın boş Windows makinesinde koşar.

| # | Durum | Taşınabilir | Kurulum |
| --- | --- | --- | --- |
| 1 | İki kutu işaretli, kabul | ✓ | ✓ |
| 2 | Hiçbiri işaretli değil | ✓ | ✓ |
| 3 | Yalnızca ilki | ✓ | ✓ |
| 4 | Yalnızca ikincisi | ✓ | ✓ |
| 5 | Ret | ✓ | ✓ |
| 6 | Kabulden sonra yarıda iptal | | ✓ |
| 7 | İkinci açılışta sorulmaması | ✓ | ✓ |
| 8 | Aynı sözleşmeyle yeniden kurulum | | ✓ |
| 9 | Sözleşme sürümü ya da metni değişmiş | ✓ | |
| 10 | Sessiz kurulum parametreleri | | ✓ |
| 11 | Taşınabilir onayı atlatma denemesi | ✓ | |
| 12 | Güncellemede ret | | ✓ |
