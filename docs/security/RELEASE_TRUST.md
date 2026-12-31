# Yayın güveni

İndirdiğin dosyanın bu depodaki koddan derlendiğini nasıl doğrularsın ve bunun sınırı ne.

| Önlem | Durum | Nerede |
| --- | --- | --- |
| Derleme yalnızca GitHub Actions'ta | Var | [`release.yml`](../../.github/workflows/release.yml) |
| Derleme ve testler yazma yetkisi olmadan çalışır; yazan iş depodaki kodu çalıştırmaz | Var | `derle` ve `yayinla` işleri |
| Köken belgesi (attestation) | Var, ilk sürümle birlikte üretilecek | `actions/attest` |
| SHA-256 özetleri | Var | `SHA256SUMS.txt` |
| Bileşen listesi (SBOM, SPDX) | Var | `EasyPeek.spdx.json` |
| Bağımlılıkların açık, lisans ve kaynak denetimi | Var, her itişte ve haftalık | [`deny.toml`](../../deny.toml) |
| Actions tam SHA ile sabit | Var, depo ayarı zorunlu tutar | `.github/workflows` |
| Kurulum derleyicisi (Inno Setup) sabit sürüm ve özet | Var | [`derle.ps1`](../../installer/derle.ps1) |
| Sürüm etiketi ve dosyaları sonradan değiştirilemez | Var | GitHub kuralları |
| Sözleşme alanları boşken sürüm çıkmaz | Var | `release.yml` |
| Authenticode imzası | **Yok** | [CODE_SIGNING.md](../../CODE_SIGNING.md) |

## Kendin doğrula

```powershell
gh attestation verify EasyPeek-Kurulum-x64.exe -R Osman-Yavuz/EasyPeek
```

```powershell
Get-FileHash EasyPeek-Kurulum-x64.exe
```

## Yeniden üretilebilirlik

Derleme saati dosyaya yazılmaz (`/Brepro`). 1 Ocak 2027'de aynı bilgisayarda, iki ayrı boş klasörde yapılan derlemeler bayt bayt aynı çıktı. Farklı bir bilgisayarda aynı sonucun çıktığı denenmedi; derleyici ve Windows SDK sürümü de aynı olmalıdır. Kurulum dosyası için böyle bir iddia yoktur.

## İmza seçenekleri

| Seçenek | Durum |
| --- | --- |
| SignPath Foundation | Açık kaynağa ücretsiz. Başvuru gerekiyor, en uygun yol. |
| OV sertifikası | Yılda yaklaşık 150-300 dolar, kimlik doğrulaması ister. |
| EV sertifikası | Artık SmartScreen'i kendiliğinden geçirmiyor. |
| Azure Artifact Signing | Bireyler için yalnızca ABD ve Kanada. |
| Microsoft Store (MSIX) | Mağaza kendisi imzalar. Klavye kancasının incelemeden geçeceği belirsiz. |

## Kalan riskler

- İmza olmadan Windows yayıncıyı tanımaz. Köken belgesi bunun yerini tutmaz.
- GitHub hesabı ele geçirilirse sahte sürüm çıkarılabilir. İki adımlı doğrulama açık olmalıdır.
- Doğrulama yalnızca dosyanın kaynağını gösterir, kodun hatasız olduğunu değil.
