# Siphon build doc

Last updated: 2026-12-03

Siphon is a free desktop app that downloads every file from a list of links you paste or import. It runs on Windows and Mac from one codebase and looks the same on both. EPUB files are converted to KEPUB (for Kobo e-readers) automatically after download.

**How to use this doc.** Put it in the root of the project folder as `BUILD.md`. Work through the phases in order and tick each box as it is finished. If you build with Claude Code, tell it: "Read BUILD.md, do the next unticked phase, tick the boxes you complete, and stop at the end of the phase."

---

## 1. Decisions

| Topic | Decision | Status |
| --- | --- | --- |
| Name | Siphon | Decided |
| Platforms | Windows and Mac, one codebase | Decided |
| Build machine | Windows first; Mac build comes from GitHub's automated build | Decided |
| Framework | Tauri 2 (web interface, Rust core) | Recommended; nothing chosen against it |
| Look | "Bolder" mockup: floating cards on near-black, lime as the only colour | Decided |
| Status colours | None. State is shown by brightness, icons and wording | Decided |
| Theme | Light, Dark, Auto (follow system). Remembered. Default Auto | Decided |
| Logo | The 3D lime "S tube" icon, used everywhere. No flat version | Decided |
| KEPUB conversion | Bundle kepubify and run it invisibly | Decided |
| Original EPUB after conversion | Deleted on success, kept on failure | Decided |
| Link types in version 1 | Direct file links only | Decided |
| YouTube and streaming sites | Not in version 1. Optional later phase | Decided |
| Distribution | Public GitHub repository, free, MIT licence | Decided in principle |
| Install | Windows setup `.exe`; Mac `.dmg` | Decided |
| Auto-update | Yes, from GitHub Releases | Decided |
| Mac signing | Apple developer account (already held) | Decided |
| Windows signing | Ship unsigned at first | Decided |

**Still open**

- The icon is a softer green than the app's lime accent (`#C8F931`). Either regenerate the icon in the brighter lime, or change the accent to match the icon.
- Is KEPUB conversion on by default? This doc assumes **on**.
- Check that no existing app or trademark called "Siphon" conflicts before publishing.
- Confirm kepubify's licence (believed MIT) on its GitHub page before shipping.

---

## 2. Scope

**In version 1**

- Paste many links at once, import a `.txt` or `.csv`, or drag and drop a list onto the window.
- A queue with a set number of simultaneous downloads.
- Per-file progress, speed and time left; overall batch progress.
- Pause, resume, cancel and retry, per file and for everything.
- Automatic retry on failure.
- Resume of partial downloads after a crash or restart.
- Choice of save folder.
- Automatic EPUB to KEPUB conversion.
- Light and dark themes.
- Auto-update.

**Out of version 1**

- Links that lead to a web page instead of a file (YouTube, file hosts with a download button).
- Anything behind a login.
- Browser extension, scheduling, torrents, cloud sync.

---

## 3. Tech stack

The interface is a web page inside a native window. A Rust core does the downloading and talks to the interface through commands and events.

| Layer | Choice |
| --- | --- |
| App shell | Tauri 2 |
| Interface | React, TypeScript, Vite |
| Styling | Plain CSS with variables (the tokens in section 5) |
| Interface state | Zustand |
| Download engine | Rust: tokio, reqwest with streaming |
| Saved queue and history | SQLite through rusqlite (bundled) |
| Settings | tauri-plugin-store |
| Dialogs, notifications | tauri-plugin-dialog, tauri-plugin-notification |
| Running kepubify | tauri-plugin-shell (sidecar) |
| Auto-update | tauri-plugin-updater |
| Fonts | Geist and Geist Mono, bundled as files in the app |
| Automated builds | GitHub Actions with tauri-action |

Library and plugin names are from memory of Tauri 2. Check each against the current Tauri documentation when installing.

### Needed on the Windows machine

- Git
- Node.js (current LTS) and pnpm
- Rust through rustup, with the MSVC toolchain
- Microsoft C++ Build Tools ("Desktop development with C++")
- WebView2 runtime (already present on Windows 10 and 11)

### Folder layout

```
siphon/
  BUILD.md
  LICENSE
  README.md
  app-icon.png              1024 x 1024 source icon
  src/                      interface
    components/             Rail, PasteBar, BatchCard, FileMap, QueueCard,
                            QueueRow, SegmentMeter, Settings, About, TitleBar
    store/                  queue.ts, settings.ts
    styles/                 tokens.css, base.css
    lib/                    parseLinks.ts, format.ts (sizes, speeds, time)
    assets/fonts/           Geist, Geist Mono
  src-tauri/
    src/
      main.rs
      commands.rs           functions the interface can call
      engine/               scheduler.rs, worker.rs, resume.rs, retry.rs
      convert.rs            runs kepubify
      db.rs
      settings.rs
    binaries/               kepubify, one file per platform
    capabilities/
    tauri.conf.json
  .github/workflows/release.yml
  docs/                     download page (GitHub Pages)
```

### How the two halves talk

Interface calls the core:

`add_links`, `import_file`, `pause`, `resume`, `cancel`, `retry`, `pause_all`, `resume_all`, `retry_failed`, `clear_completed`, `get_queue`, `get_settings`, `set_settings`, `pick_folder`, `reveal_in_folder`

Core sends events to the interface:

- `item_progress`: at most 4 per second per file
- `item_state_changed`
- `batch_summary`: once per second

---

## 4. Screen layout

Reference window: 1180 by 800. Minimum: 900 by 600. The window is frameless with a custom title area.

```
+------+---------------------------------------------------------------+
| o o o|  [link icon]  Paste links, or drop a list...  [Import] [Add]  |  paste bar
| logo +---------------------------------------------------------------+
|      |  ( 32% )   Current batch            Every file in this batch  |
| [=]  |   ring     38 of 120 files          [][][][][][][][][][][][]  |  batch card
| [v]  |            About 16 min left at     [][][][][][][][][][][][]  |
| [!]  |            9.6 MB/s   [Pause all]   done  downloading  queued |
| [f]  +---------------------------------------------------------------+
|      |  All 120  Active 3  Queued 78  Done 38  Attention 1           |  filter pills
|      |  [PDF] report.pdf      48.2 MB  ||||||||||||....  78%  2.1  0:04 |
|      |  [ZIP] archive.zip     2.4 GB   ||..............  12%  5.4  6:32 |  queue card
| [o]  |  [EPUB] guide.epub     18.6 MB  ||||||||||||||||  Converting     |
| [s]  |  ...                                                          |
+------+---------------------------------------------------------------+
  rail
```

### Rail (76 wide, no card, sits on the window background)

Top to bottom:

1. Window buttons. **Mac:** traffic lights here, top left. **Windows:** minimise, maximise and close go at the top right of the window instead, and this spot is empty.
2. The Siphon icon, 46 px.
3. Icon buttons, 44 px, corner radius 13: All files, Completed, Needs attention (small lime dot when the count is above zero), Open download folder.
4. Spacer.
5. Theme switch (toggles light and dark; Auto is chosen in Settings).
6. Settings.

The active rail button has the raised fill and a hairline ring.

### Paste bar (card, 60 tall)

- Link icon, then a text field: "Paste links, or drop a list anywhere". Font 15 px.
- "Import list" button, then the lime "Add links" button.
- Pasting text with links into the field, or pressing Enter, adds them. No keyboard shortcut badge.
- Dropping a `.txt` or `.csv` anywhere on the window imports it.

### Batch card (card, 196 tall)

Three parts, left to right:

1. **Progress ring**, 132 px, 9 px stroke, lime arc on a faint track. Percentage in the centre, 30 px.
2. **Headline block**, 290 wide: label "Current batch"; "38 of 120 files" with the number at 46 px weight 700 and "of 120 files" at 24 px dimmed; one line "About 16 min left at 9.6 MB/s" at 13 px; "Pause all" button.
3. **File map**: label "Every file in this batch"; a grid of 12 px squares, 30 per row, 5 px gaps, one square per file; then a legend with counts.

Speed is deliberately small. Many batches are small files that finish in seconds, so the count and the map are the focus.

File map squares:

| File state | Square |
| --- | --- |
| Done | Solid lime |
| Downloading or converting | Lime outline, 1.5 px |
| Queued or paused | Faint grey fill |
| Needs attention | Bright (text colour) outline, 1.5 px |

For batches over 240 files, shrink the squares (8 px, 3 px gaps) or cap the grid at 8 rows and scroll.

### Queue card (card, fills the rest)

- Top strip, 54 tall: filter pills (All, Active, Queued, Done, Attention), each with a count. Right side: "3 at a time, no speed limit".
- Rows, 54 tall, hairline between rows. Columns: type badge 34 | name and source site (fills) | size 76 | meter 240 | percent 40 | speed 84 | time 52 | action 30. Gap 14, side padding 20.
- The list scrolls inside the card. Use a virtualised list so thousands of rows stay smooth.

**Type badge:** 34 px square, radius 10, the file extension in capitals, mono 10 px.

**Segment meter:** 240 wide, 14 tall, made of 3 px ticks with 3 px gaps (40 ticks). Filled ticks are lime. Fill width is always a multiple of 6 px so ticks line up.

### How each state looks in a row

| State | Meter | Text | Action button |
| --- | --- | --- | --- |
| Downloading | Lime ticks | Lime percent, speed, time | Pause |
| Converting | All ticks lime | "Converting to KEPUB" in lime | None |
| Paused | Grey ticks | Percent, "Paused" | Resume |
| Failed | Replaced by icon and reason, e.g. "Link not found", in bright text weight 500 | Tries count | Retry, the only highlighted row button |
| Queued | Empty ticks | Row dimmed, "Next up" on the first queued row | None |
| Done | Replaced by a tick and "Done" or "Done, converted to KEPUB" | Row dimmed | Show in folder |

Failed rows also get a dashed border on the type badge.

### Other screens

- **Settings** (dialog): save folder, simultaneous downloads, speed limit, retries, name-conflict rule, convert EPUB to KEPUB, theme (Light, Dark, Auto), notify when a batch finishes, check for updates.
- **About** (dialog): icon, version, licence, third-party credits, link to the GitHub page.
- **Empty state:** when the queue is empty, the batch card and queue card are replaced by one centred invitation: the icon, "Paste links to start", and the "Import list" button.

---

## 5. Design tokens

### Colours

| Token | Dark | Light | Used for |
| --- | --- | --- | --- |
| `--bg` | `#08090a` | `#eceee9` | Window background |
| `--card` | `#101213` | `#ffffff` | Cards |
| `--card2` | `#171a1b` | `#f5f6f2` | Buttons, badges, active pill |
| `--line` | `rgba(255,255,255,.06)` | `rgba(0,0,0,.07)` | Card borders, row dividers |
| `--line2` | `rgba(255,255,255,.13)` | `rgba(0,0,0,.15)` | Button borders, rings |
| `--tx` | `#f4f5f2` | `#101211` | Main text |
| `--mu` | `#a3a8a4` | `#555b57` | Secondary text, numbers |
| `--dim` | `#7b817d` | `#696f6b` | Labels, dimmed rows |
| `--tick` | `rgba(255,255,255,.11)` | `rgba(0,0,0,.11)` | Empty ticks, ring track, queued squares |
| `--lime` | `#c8f931` | `#9fd100` | Ticks, ring, squares |
| `--limetx` | `#c8f931` | `#456400` | Lime text |
| `--glow` | `rgba(200,249,49,.22)` | `rgba(159,209,0,.28)` | Glow under the lime button |

The "Add links" button is `#c8f931` with `#121800` text in both themes.

Card shadow, dark: `0 1px 0 rgba(255,255,255,.05) inset, 0 12px 32px rgba(0,0,0,.4)`
Card shadow, light: `0 1px 2px rgba(0,0,0,.04), 0 12px 32px rgba(0,0,0,.07)`

### tokens.css

```css
:root, [data-theme="dark"] {
  --bg:#08090a; --card:#101213; --card2:#171a1b;
  --line:rgba(255,255,255,.06); --line2:rgba(255,255,255,.13);
  --tx:#f4f5f2; --mu:#a3a8a4; --dim:#7b817d;
  --tick:rgba(255,255,255,.11);
  --lime:#c8f931; --limetx:#c8f931; --glow:rgba(200,249,49,.22);
  --lift:0 1px 0 rgba(255,255,255,.05) inset,0 12px 32px rgba(0,0,0,.4);
}
[data-theme="light"] {
  --bg:#eceee9; --card:#ffffff; --card2:#f5f6f2;
  --line:rgba(0,0,0,.07); --line2:rgba(0,0,0,.15);
  --tx:#101211; --mu:#555b57; --dim:#696f6b;
  --tick:rgba(0,0,0,.11);
  --lime:#9fd100; --limetx:#456400; --glow:rgba(159,209,0,.28);
  --lift:0 1px 2px rgba(0,0,0,.04),0 12px 32px rgba(0,0,0,.07);
}
```

Auto theme: read the system setting, set `data-theme` on the root element, and update live when the system changes.

### Key component CSS

```css
.card { background:var(--card); border:1px solid var(--line);
        border-radius:18px; box-shadow:var(--lift); }

.btn  { height:36px; padding:0 14px; border-radius:11px;
        border:1px solid var(--line2); background:var(--card2);
        color:var(--tx); font-size:13.5px; font-weight:500; }
.btn.primary { background:#c8f931; border-color:#c8f931; color:#121800;
               font-weight:600; box-shadow:0 0 24px var(--glow); }

.pill { height:30px; padding:0 12px; border-radius:15px; color:var(--dim); font-size:13px; }
.pill.on { background:var(--card2); color:var(--tx); box-shadow:0 0 0 1px var(--line2); }

.seg  { width:240px; height:14px; position:relative;
        background:repeating-linear-gradient(90deg,var(--tick) 0 3px,transparent 3px 6px); }
.seg i { position:absolute; left:0; top:0; bottom:0;
         background:repeating-linear-gradient(90deg,var(--c,var(--lime)) 0 3px,transparent 3px 6px); }
/* paused: set --c to var(--dim) on the fill */

.cell   { width:12px; height:12px; border-radius:4px; background:var(--tick); }
.cell.done   { background:var(--lime); }
.cell.active { background:transparent; border:1.5px solid var(--lime); }
.cell.failed { background:transparent; border:1.5px solid var(--tx); }
```

### Type

| Use | Font | Size and weight |
| --- | --- | --- |
| Batch number | Geist | 46 px, 700, letter spacing -0.045em |
| "of 120 files" | Geist | 24 px, 400 |
| Ring percentage | Geist | 30 px, 600 |
| Paste field | Geist | 15 px, 400 |
| File name | Geist | 14 px, 500 (400 when dimmed) |
| Buttons | Geist | 13.5 px, 500 |
| Pills, status text | Geist | 13 px |
| Source site, labels | Geist | 12 to 12.5 px |
| Sizes, speeds, times, counts | Geist Mono | 12.5 px |
| Type badge | Geist Mono | 10 px |

### Rules for looking identical on both systems

- Bundle the fonts. Never use system fonts.
- Frameless window with a custom title area.
- Custom scrollbars, buttons and inputs. No native controls inside the window.
- The only intended difference is where the window buttons sit.
- Icons are simple line icons, 1.6 px stroke, rounded ends, 18 px.
- Text contrast must stay at 4.5 to 1 or better in both themes.

### Icon

- Source: the 3D "S tube" image. Export it as a square 1024 by 1024 PNG with a transparent background and save as `app-icon.png`. The current file is 1287 by 1284 and needs squaring.
- Generate every required size with Tauri's icon command (`pnpm tauri icon app-icon.png`).
- Inside the app, use the same image scaled down.

---

## 6. Behaviour

### Adding links

- Pull every `http://` and `https://` address out of whatever text is pasted or imported. Ignore everything else.
- For `.csv`, scan every cell.
- Remove duplicates within the paste and against the current queue.
- Reject other schemes (`file:`, `ftp:`, `javascript:`).
- Show a short result: "118 added, 2 duplicates skipped".

### File names

1. Use the name from the server's `Content-Disposition` header if present.
2. Otherwise the last part of the address, decoded.
3. Otherwise `download` plus an extension guessed from the content type.

Then clean the name: remove `\ / : * ? " < > |` and control characters, trim trailing dots and spaces, avoid Windows reserved names (`CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, `LPT1` to `LPT9`), and cap the length at 200 characters. Never let a name escape the save folder.

Name conflicts follow the setting: **rename** (`file (2).pdf`, default), **skip**, or **overwrite**.

### Download engine

- A scheduler runs up to `max_concurrent` downloads at once (default 3) and starts the next queued file when one finishes.
- Each download streams to `name.ext.part` and is renamed when complete.
- **Resume:** if the server supports ranges and the saved `ETag` or `Last-Modified` still matches, continue from the bytes already on disk. Otherwise start again.
- **Retry:** up to `retries` times (default 3), waiting 2, 8 and 30 seconds. Retry on network errors, timeouts, and server replies 408, 429 and 5xx. Do not retry other 4xx replies.
- **Failure wording** shown to the user: "Link not found" (404), "Access denied" (401, 403), "Server error", "Connection lost", "Disk full", "Could not convert".
- **Speed limit:** optional overall cap shared across active downloads.
- **Speed and time left:** averaged over the last 5 seconds.
- On quit, active downloads are marked paused. On launch, the queue is restored and nothing restarts until the user resumes, unless "resume on launch" is on.
- Connection timeout 30 seconds; stall timeout 60 seconds with no data.

### File states

`queued` → `downloading` → (`converting`) → `done`

Side paths: `paused`, `failed`, `cancelled`.

### KEPUB conversion

- kepubify ships inside the app as a helper program and runs with no window.
- Trigger: a finished download whose name ends in `.epub` but not `.kepub.epub`, when the setting is on.
- Result: `book.kepub.epub` in the same folder.
- On success: delete the original `.epub`, mark the row "Done, converted to KEPUB".
- On failure: keep the original, mark the row failed with "Could not convert", offer Retry.
- At most 2 conversions at once.
- Helper files go in `src-tauri/binaries/`, named with the platform suffix Tauri expects, for example `kepubify-x86_64-pc-windows-msvc.exe`, `kepubify-aarch64-apple-darwin`, `kepubify-x86_64-apple-darwin`. Download them from kepubify's GitHub releases page and check its `--help` output for the exact options.

### Notifications

One system notification when a batch finishes: "120 files downloaded" or "119 downloaded, 1 needs attention".

---

## 7. Data

### Settings

| Key | Default | Notes |
| --- | --- | --- |
| `download_dir` | The system Downloads folder, in a `Siphon` subfolder | |
| `max_concurrent` | 3 | 1 to 8 |
| `speed_limit_kbps` | 0 | 0 means no limit |
| `retries` | 3 | 0 to 10 |
| `on_conflict` | `rename` | `rename`, `skip`, `overwrite` |
| `convert_epub` | true | Assumed; see open questions |
| `theme` | `auto` | `light`, `dark`, `auto` |
| `notify_on_complete` | true | |
| `resume_on_launch` | false | |
| `check_updates` | true | |

### Database (SQLite, in the app's data folder)

```sql
CREATE TABLE batches (
  id           INTEGER PRIMARY KEY,
  created_at   TEXT NOT NULL,
  label        TEXT
);

CREATE TABLE items (
  id            INTEGER PRIMARY KEY,
  batch_id      INTEGER NOT NULL REFERENCES batches(id),
  url           TEXT NOT NULL,
  source_host   TEXT NOT NULL,
  file_name     TEXT,
  dest_path     TEXT,
  state         TEXT NOT NULL,      -- queued, downloading, paused, converting, done, failed, cancelled
  bytes_total   INTEGER,
  bytes_done    INTEGER NOT NULL DEFAULT 0,
  etag          TEXT,
  last_modified TEXT,
  attempts      INTEGER NOT NULL DEFAULT 0,
  error         TEXT,
  converted     INTEGER NOT NULL DEFAULT 0,
  position      INTEGER NOT NULL,   -- order in the queue
  created_at    TEXT NOT NULL,
  finished_at   TEXT
);

CREATE INDEX items_state ON items(state);
CREATE INDEX items_batch ON items(batch_id);
```

Write progress to the database at most once a second per file, and always on a state change.

---

## 8. Distribution

- **Repository:** public on GitHub, with `LICENSE` (MIT) and a `README`.
- **Releases:** each version is a GitHub Release holding the Windows setup `.exe` and the Mac `.dmg`, built automatically by GitHub Actions when a version tag is pushed.
- **Download page:** one page on GitHub Pages that detects the visitor's system and shows a single "Download for Windows" or "Download for Mac" button, with the other as a small link.
- **Auto-update:** on launch, Siphon checks the latest GitHub Release. If newer, it shows "New version available", downloads it, and installs on restart. Updates are signed with Tauri's own update key; keep the private key in GitHub secrets and never in the repository.
- **Mac:** signed and notarized with the Apple developer account, done inside the automated build using secrets. Build a universal app (Apple silicon and Intel).
- **Windows:** unsigned at first. Users see a "Windows protected your PC" screen once and choose "More info", then "Run anyway". Say so on the download page. Signing options later: SignPath Foundation (free for open source), Azure Trusted Signing, or a paid certificate.
- **Credits:** the About screen lists kepubify, Geist, and every code library with its licence. Generate the list automatically at build time.
- **Privacy:** Siphon collects nothing. Its only outside contact, apart from the downloads themselves, is the update check to GitHub. State this in the README.

---

## 9. Phased checklist

### Phase 0: Set up the Windows machine

- [x] Install Git, Node.js LTS, pnpm
- [x] Install Rust with rustup (MSVC toolchain)
- [x] Install Microsoft C++ Build Tools with "Desktop development with C++"
- [x] Create the GitHub repository (public) and clone it
- [x] Add this file as `BUILD.md`, plus `LICENSE` (MIT) and a short `README.md`

### Phase 1: Empty app that opens

- [x] Create the Tauri 2 project with React and TypeScript
- [x] Confirm `pnpm tauri dev` opens a window
- [x] Set the app name, identifier and version
- [x] Add `app-icon.png` (square, 1024) and generate the icon set
- [x] Make the window frameless, with minimum size 900 by 600
- [x] First commit and push

### Phase 2: The look, with fake data

- [x] Bundle Geist and Geist Mono; add `tokens.css` and `base.css`
- [x] Theme switching through `data-theme`, including Auto
- [x] Custom title area: draggable, with working minimise, maximise and close on Windows
- [x] Rail with icon and buttons
- [x] Paste bar
- [x] Batch card: ring, headline, file map with legend
- [x] Queue card: filter pills and rows for every state, with the segment meter
- [x] Custom scrollbar; virtualised list
- [x] Empty state
- [ ] Compare against the mockup in both themes

### Phase 3: Download engine

- [x] Database tables and settings store
- [x] `add_links`: parse, validate, remove duplicates, save
- [x] Single download: stream to `.part`, rename when complete
- [x] File naming, cleaning and conflict rules
- [x] Scheduler with the simultaneous-download limit
- [x] Progress events, speed and time left
- [x] Pause, resume, cancel
- [x] Retry with waits; failure wording
- [x] Resume of partial files using ranges
- [x] Restore the queue on launch
- [x] Optional speed limit
- [x] Unit tests for link parsing, file naming and retry rules

### Phase 4: Connect interface and engine

- [x] Replace fake data with the real queue
- [x] Paste bar and "Add links" call `add_links`; show the "added, skipped" result
- [x] "Import list" and drag and drop of `.txt` and `.csv`
- [x] Row buttons: pause, resume, retry, show in folder
- [x] "Pause all" and "Resume all"
- [x] Filter pills and rail buttons filter the list; counts are live
- [x] Batch card and file map update live
- [x] Clear completed

### Phase 5: KEPUB conversion

- [x] Add kepubify helper files for Windows and Mac, with the right names
- [x] Register the helper in the Tauri configuration and permissions
- [x] Convert after download; `converting` state in the row
- [x] Delete the original on success; keep it and mark failed on failure
- [x] Skip files already ending in `.kepub.epub`
- [x] Setting to turn conversion on or off
- [ ] Run all 28 test EPUBs through it; every one converts without an error
- [ ] Copy two or three converted books to the Kobo as a spot check

### Phase 6: Settings, About and polish

- [x] Settings dialog with every setting in section 7
- [x] About dialog with version, licence and credits
- [x] Generate the third-party credits list at build time
- [x] Notification when a batch finishes
- [x] Keyboard: paste anywhere adds links; Tab reaches every control; visible focus rings
- [x] Friendly messages for no connection, disk full and folder not writable
- [x] Try a batch of 1,000 or more links for smoothness

### Phase 7: Windows release

- [ ] Build the Windows installer locally and install it on a clean user account
- [ ] Generate the update signing key; store the private key as a GitHub secret
- [ ] Add the updater and point it at the GitHub Releases feed
- [x] GitHub Actions workflow that builds on a version tag and publishes a Release
- [ ] Publish version 0.1.0
- [ ] Publish 0.1.1 and confirm 0.1.0 updates itself

### Phase 8: Mac release

- [x] Add the Mac build to the workflow (universal app)
- [ ] Add Apple signing and notarization secrets
- [x] Add kepubify helpers for both Mac chip types
- [ ] Install the `.dmg` on the Mac; confirm no security warning
- [ ] Place window buttons on the left; check fonts, spacing and scrollbars against Windows
- [ ] Confirm auto-update on Mac

### Phase 9: Going public

- [x] Download page on GitHub Pages with system detection
- [ ] README: what it does, screenshots, the Windows warning, privacy line
- [ ] Name and trademark check for "Siphon"
- [ ] Confirm licences of kepubify, Geist and bundled libraries
- [ ] Decide on Windows signing

### Later, optional

- [ ] YouTube and other streaming sites through bundled yt-dlp and ffmpeg, with self-updating yt-dlp
- [ ] Sort into subfolders by site or file type
- [ ] Export failed links as a list
- [ ] Watch the clipboard for links
- [ ] History of past batches

---

## 10. Risks

| Risk | What to do |
| --- | --- |
| Small visual differences between Windows and Mac | Bundle fonts, avoid native controls, compare both early in Phase 8 |
| Windows security warning puts people off | Explain it on the download page; sign later if the app gets users |
| Servers that don't support resume | Fall back to restarting the file; never corrupt a partial |
| Servers that block many downloads at once | Keep the default at 3; consider a per-site limit later |
| An odd EPUB fails to convert | Original is kept and the row asks for attention |
| Update key lost | Existing installs can no longer update. Back the key up somewhere safe |
| Tauri details in this doc are out of date | Check the current Tauri 2 docs for each plugin as it is added |
