# Code signing policy

## Şu anki durum

EasyPeek'in `.exe` dosyası **kod imzalama sertifikasıyla imzalı değil**. Sürümler GitHub Actions üzerinde derlenir, GitHub'ın derleme köken belgesi (attestation) ve SHA-256 özetleriyle yayınlanır. Bunlar dosyanın bu depodan derlendiğini kanıtlar, ama Windows SmartScreen'in tanıdığı bir yayıncı imzası değildir.

## Planlanan

Açık kaynak projelere ücretsiz imza veren [SignPath Foundation](https://signpath.org/) programına başvurulması planlanıyor. Başvuru onaylanmadan bu sayfa ve README imzalı olduğunu söylemez.

## Kurallar

- Yalnızca bu deponun kaynak kodundan, GitHub Actions üzerinde derlenen dosyalar yayınlanır.
- Yayınları depo sahibi ([@Osman-Yavuz](https://github.com/Osman-Yavuz)) onaylar.

## Privacy

Bu program hiçbir bilgiyi başka bir sisteme göndermez. This program will not transfer any information to other networked systems.
