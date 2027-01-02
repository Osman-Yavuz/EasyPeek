# EasyPeek

**English** | [Türkçe](README.tr.md) | [Website with a live demo](https://osman-yavuz.github.io/EasyPeek/)

Free, open source snap tap (SOCD cleaning) for any keyboard on Windows 10 and 11. A small program written in Rust, with no driver.

Press D while you hold A, and the game sees only D. Let go of D while A is still down, and A comes back.

<p align="center">
  <a href="https://github.com/Osman-Yavuz/EasyPeek/releases/latest/download/EasyPeek-Kurulum-x64.exe"><img src="docs/download.svg" alt="Download the setup program (.exe)" width="400"></a>
</p>

<p align="center"><b>Before you install:</b> using EasyPeek can get your game account banned. <a href="#risks">Read the risks.</a></p>

![EasyPeek window: live trace of the A and D keys](docs/ekran.png)

The program's interface is in Turkish for now. The agreement is also available [in English](EULA.en.md).

## Risks

**Read this first. Using EasyPeek can lead to a temporary or permanent ban of your game account.**

- **Not every game allows it.** It is forbidden on official Counter-Strike 2 servers, where you are kicked from the match. Many games ban macros and say nothing about snap tap. Look your game up in [the guide to game rules](docs/ban-rehberi.md) (Turkish, with sources).
- **Some games cannot be added.** EasyPeek does not work in Counter-Strike 2, osu!, VALORANT, League of Legends and 2XKO. For every other game it shows the ban risk first and asks you to confirm.
- **There is no "ban-safe" promise.** The publisher of the game decides. EasyPeek does nothing to avoid detection, and requests for that are not accepted.
- **You must accept the agreement.** Setup asks you to accept the agreement and the risks separately. Otherwise nothing is installed.

Agreement: [English](EULA.en.md), [Türkçe](EULA.tr.md).

## Install

1. Download [the setup program](https://github.com/Osman-Yavuz/EasyPeek/releases/latest/download/EasyPeek-Kurulum-x64.exe) and open it. It does not need administrator permission.
2. If Windows says "Windows protected your PC", that is because the program is not signed. If you downloaded it from this page, choose "More info", then "Run anyway". If you are not sure, [check the file first](#check-your-download).
3. Read the agreement and the risks, and tick both boxes.
4. Open EasyPeek and your game. Add your game with "Oyun ekle" (Add game).
5. Turn it on with the switch on the left or with `Ctrl+Alt+F8`. For safety it always starts switched off.

There is also a [zip file](https://github.com/Osman-Yavuz/EasyPeek/releases/latest/download/EasyPeek-windows-x64.zip) that needs no installation.

## Rules

| Rule | In the program | When both keys are down |
| --- | --- | --- |
| Last press wins | Son basılan kazanır | The newest key counts (snap tap) |
| Both pressed means stop | İkisi birden basılıysa dur | Neither key is sent (neutral) |
| First press wins | İlk basılan kazanır | The second key waits for the first |
| One key always wins | Hep şu tuş kazanır | The key you choose counts |

You can add as many key pairs as you like. EasyPeek only ever sends keys you are really holding.

## Why you can trust it

This program listens to your keyboard, so look at what you can check:

- **One network connection.** At start it asks GitHub whether there is a new version. Nothing is downloaded by itself and there is no telemetry. All of it is in [`src/update.rs`](src/update.rs), and you can turn it off.
- **No key log.** The keys you press are not written to disk.
- **It listens only when needed.** The keyboard hook is installed only while a game on your list or the EasyPeek window is in front.
- **Short code.** Everything that listens is in [`src/hook.rs`](src/hook.rs); everything that decides is in [`src/engine.rs`](src/engine.rs).
- **Built in public.** GitHub builds the release files from the code in this repository and adds a signed record of their origin.

### Check your download

With [GitHub CLI](https://cli.github.com):

```powershell
gh attestation verify EasyPeek-Kurulum-x64.exe -R Osman-Yavuz/EasyPeek
```

If this fails, delete the file. Programs that listen to the keyboard can cause false alarms in some antivirus programs; one of 70 engines on VirusTotal flagged an earlier build. Do not turn your antivirus off.

## Questions

**What is SOCD?** Simultaneous opposing cardinal directions: pressing left and right at the same time. An SOCD rule decides which key counts.

**Does it add rapid trigger?** No. Rapid trigger needs special switches in the keyboard.

**How do I uninstall it?** Use Windows Settings > Apps.

## Build from source

You need [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```powershell
cargo build --release --locked
```

More documents, in Turkish: [design](docs/tasarim.md), [security](SECURITY.md), [code signing](CODE_SIGNING.md), [changes](CHANGELOG.md).

## Contributing

Please write bugs and ideas as issues. Pull requests are not accepted, but you are free to fork the code.

## Licence

[MIT](LICENSE). Third-party libraries: [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
