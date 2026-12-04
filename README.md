# Siphon

<img src="app-icon.png" width="96" alt="Siphon icon">

Siphon is a free desktop app that downloads every file from a list of links. Paste the links, import a `.txt` or `.csv`, or drop a list on the window. It runs on Windows and Mac and looks the same on both.

EPUB books are converted to KEPUB (for Kobo e-readers) automatically after they download.

## What it does

- Takes many links at once and removes duplicates.
- Downloads a set number of files at a time, with pause, resume, cancel and retry for one file or all of them.
- Retries on its own when a download fails, and picks up partial downloads after a restart.
- Shows progress, speed and time left for each file and for the whole batch.
- Converts EPUB to KEPUB with [kepubify](https://github.com/pgaskin/kepubify).
- Light and dark themes. Updates itself from GitHub Releases.

Version 1 handles direct file links only. Links to web pages (video sites, file hosts with a download button) and anything behind a login are not supported.

## Installing

Get it from the [download page](https://tshives26.github.io/Siphon/), which offers the right file for your computer. Every version is also on the [Releases page](https://github.com/tshives26/Siphon/releases/latest): Windows needs the file ending in `-setup.exe`, Mac the one ending in `.dmg`.

**Windows:** the installer is not signed yet, so Windows shows a "Windows protected your PC" screen the first time. Choose **More info**, then **Run anyway**.

**Mac:** open the `.dmg` and drag Siphon to Applications.

## Privacy

Siphon collects nothing. Apart from the downloads you ask for, its only outside contact is the update check to GitHub, which you can turn off in Settings.

## Building it yourself

You need Git, Node.js (LTS), pnpm and Rust. On Windows you also need the Microsoft C++ Build Tools with "Desktop development with C++".

```
pnpm install
pnpm kepubify      # downloads the kepubify helper programs
pnpm tauri dev     # run the app
pnpm tauri build   # build the installer
```

`pnpm dev` on its own opens the interface in a browser with a pretend download engine, which is handy for working on the look.

Tests: `pnpm test` for the interface, `cargo test` inside `src-tauri` for the core.

The full plan for the project is in [BUILD.md](BUILD.md).

## Licence

MIT. See [LICENSE](LICENSE). Third-party credits are listed in the app under Settings, About.
