# HushWatt

A small tray app for Windows 11 that switches between **Performance**, **Balanced** and **Quiet**, with separate choices for plugged in and on battery.

[Türkçe](README.tr.md)

> Early version, tested on one laptop so far (HP ZBook Studio 15.6 G8, i9-11950H).

![HushWatt window: Balanced is chosen, and a note says energy saver is on](site/app-en.png)

## Why

I wanted one thing on an HP laptop: change the power mode in one click and see that it worked. The HP tools I tried were old or didn't respond, and Windows 11 keeps the setting inside the Settings app.

Two findings shaped the app:

- **The mode you pick isn't always the mode that runs.** With energy saver on, even when plugged in, Windows keeps your choice but runs its efficiency mode. HushWatt says so instead of showing the wrong mode.
- **"Best power efficiency" isn't a quiet mode by itself.** On the test laptop, plugged in and under full load, it drew as much power as "Best performance" and got just as hot. So Quiet also limits the processor's speed.

## What the modes do

| Mode | Windows power mode | CPU speed limit |
|---|---|---|
| Performance | Best performance | none |
| Balanced | Balanced | none |
| Quiet | Best power efficiency | about 1.3 times the base clock, 2.3 to 3.6 GHz at the default setting (adjustable) |

Measured plugged in, all cores loaded:

| | CPU power | CPU temperature | Speed |
|---|---|---|---|
| Performance | 51 W | 97 °C | 100% |
| Balanced | 46 W | 97 °C | 98% |
| Best power efficiency without a limit | 50 W | 97 °C | 101% |
| Limited to 3.4 GHz (Balanced) | 24 W | 72 °C | 79% |
| Quiet (efficiency and 3.4 GHz, one run) | 27 W | 65 °C | 76% |

Fan noise and battery use haven't been measured.

**Quiet doesn't help while the graphics card is busy.** On the same laptop, plugged in, a synthetic load kept the RTX A3000 at its 65 W limit and at about 78 °C in both Balanced and Quiet (3.0 GHz), with the same graphics speed. For games, a frame rate limit is the better tool.

## Install

Download [HushWatt-Setup.exe](https://github.com/MelihC6n/hushwatt/releases/latest) and run it. It installs for your account only, without administrator rights, adds a Start menu entry, starts with Windows (you can turn that off) and opens its window once so you can see it worked. Running a newer setup file updates it and keeps your settings. Remove it under Settings > Apps > Installed apps.

The file isn't code-signed yet, so Windows SmartScreen may show a warning.

For scripts: `HushWatt-Setup.exe --silent` and `hushwatt.exe --uninstall --silent`. A silent first install doesn't turn on starting with Windows. A silent update starts HushWatt again if it was running, except from an elevated prompt.

## Features

- Window from the tray icon, right-click menu, and `Ctrl+Alt+Shift+P` to cycle modes
- Settings behind the gear: Quiet speed limit, start with Windows, on-screen message, shortcut, language
- On-screen message on every change, hidden during full-screen games and presentations
- Follows changes made in Windows Settings and the Windows text size
- Right-click menu with everything the window does, including the other power source, and a link to newer versions. HushWatt doesn't look for updates itself
- English and Turkish. German, Spanish, Brazilian Portuguese and French need review by native speakers
- No administrator rights, driver, background service, network access or polling. About 470 KB, 2.2 MB private memory, 0 ms CPU time in a 20-second idle test

## What it changes on your PC

- The Windows power mode for each power source, through the documented Windows functions.
- In Quiet, the "maximum processor frequency" value of the active power plan. The original is saved first in `%LOCALAPPDATA%\HushWatt\restore.txt` and put back when you leave Quiet, exit the app or sign out.

If the app was ended by force, start it again or run `hushwatt.exe --restore`, which also closes a running copy. If `restore.txt` was deleted while Quiet was on, this removes the limit by hand:

```
powercfg /setacvalueindex SCHEME_CURRENT SUB_PROCESSOR 75b0ae3f-bce0-45a7-8c89-c9611c25e100 0
powercfg /setdcvalueindex SCHEME_CURRENT SUB_PROCESSOR 75b0ae3f-bce0-45a7-8c89-c9611c25e100 0
powercfg /setactive SCHEME_CURRENT
```

## Limits

- Needs a Windows 11 version with separate power modes for AC and battery.
- On processors with mixed core types, Quiet only sets the Windows mode for now. The menu says so.
- The speed limit is a request to Windows. It was checked on one Intel laptop; the range for other processors is reasoned, not measured, and some systems may not follow it.
- Made for laptops. On a desktop the Windows modes may make little difference; the Quiet speed limit is the part that acts. Windows on Arm is untested.
- It doesn't control fans directly.
- The speed limit belongs to the whole PC. Two signed-in users who both run HushWatt with different limits can restore the wrong value.
- The window doesn't follow Windows contrast themes yet; the right-click menu does.
- The window isn't readable by Narrator yet. The right-click menu offers the same actions as a standard Windows menu.

## Alternatives

[power-mode-tray](https://github.com/9enki/power-mode-tray) is a similar tray switcher. [hp-thermal](https://github.com/bgonz808/hp-thermal) uses HP's firmware profiles. HP Power Manager may offer its own modes on supported models.

## Build

```
cargo test
cargo build --release
powershell -ExecutionPolicy Bypass -File tests/smoke.ps1 -Exe target/release/hushwatt.exe
copy target\release\hushwatt.exe HushWatt-Setup.exe
```

The setup file is the same program under another name. Building needs the Windows SDK for the icon. `smoke.ps1` installs, updates and removes the program; with HushWatt installed, use a separate copy (below) and add `-App HushWattTest`. To redraw the icon, run `cargo run --example icon -- <folder>` and `node tools/make-icon.mjs <folder>`. Set `HUSHWATT_APP=HushWattTest` while building to get a copy that doesn't touch an installed one.

`hushwatt.exe --status | Out-String` in PowerShell prints the version, the chosen modes and the speed limit. If HushWatt stops on an internal error, it lifts the limit and leaves `crash.txt` in `%LOCALAPPDATA%\HushWatt`. `--quit` closes a running copy.

## Help and feedback

Report a [bug or a result from your device](https://github.com/MelihC6n/hushwatt/issues/new/choose), or ask in [Discussions](https://github.com/MelihC6n/hushwatt/discussions). See [CONTRIBUTING](CONTRIBUTING.md) for translations and code.

## License

MIT. Not affiliated with HP. HP and ZBook are trademarks of their owner and appear only to describe the test device.
