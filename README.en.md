# System-Ping Open Source

[Deutsche Fassung: README.md](README.md)

A small network latency monitor for Windows, Linux and macOS: ping several targets at an interval,
keep a history per target, live chart, statistics, status list, alerts and CSV export.

Built as a clean-room re-implementation: the interface follows screenshots of a commercial tool,
the code is entirely independent (Rust + [egui/eframe]).

The interface is bilingual: **German and English**, switchable in the settings under “Language”
(or once per run with `--lang en`). Every text comes from a single table (`app/src/i18n.rs`) and
the choice is saved together with the other options.

![The chart view: live curve per target in the light look](app/shots/en-chart.png)

## Download

The [latest release](https://github.com/ajoe/System-Ping/releases/latest) has a ready file for each
of the three systems. GitHub Actions builds them — one runner per operating system, since a program
file for one system cannot be produced on another — for every tag: `v0.9.1` gives the files below
(`.github/workflows/release.yml`).

| File | |
| --- | --- |
| `System-Ping-<version>-macos-arm64.zip` | `System-Ping.app` for Apple Silicon: double click, no terminal window |
| `system-ping-<version>-macos-arm64.tar.gz` | the same program file without a bundle, for the command line (`--help`) |
| `System-Ping-<version>-windows-x64.zip` | `System-Ping.exe` (file icon and version info inside the file) and `icon.ico` |
| `system-ping-<version>-linux-x64.tar.gz` | the program file for the command line (x86_64) |
| `System-Ping-<version>-windows-x64.exe` | Windows installer for the current user (no UAC): `%LOCALAPPDATA%\Programs\System-Ping` with a PATH entry and a Start menu shortcut; uninstall keeps the state files |
| `system-ping_<version>-1_amd64.deb` | Debian/Ubuntu package with a `.desktop` entry and icon |
| `system-ping-<version>-1.x86_64.rpm` | RPM package (Fedora, RHEL, openSUSE) with a `.desktop` entry and icon |
| `System-Ping-<version>-macos-arm64.dmg` | macOS disc image with `System-Ping.app` |
| `SHA256SUMS.txt` | checksums of every file |

**macOS** files are ad-hoc signed rather than notarised by Apple, so a file downloaded from the net
carries the system's quarantine flag. Move the app to `/Applications` before the first start —
launched from the Downloads folder, a quarantined app gets relocated to a random read-only place —
and if the system refuses to open it, use right click → Open or
`xattr -dr com.apple.quarantine /Applications/System-Ping.app`. The same applies to the bare binary
from a browser download (`xattr -d com.apple.quarantine <file>`); files fetched with `curl` are
unaffected.

**Windows** needs the Visual C++ runtime, which a current Windows has anyway; the `.exe` is portable
and keeps its state folder next to itself. The `.exe` installer sets up the same app for the current
user — no UAC, folder in `%LOCALAPPDATA%\Programs\System-Ping` with a PATH entry and a Start menu
shortcut — and keeps the state files on uninstall.

**Linux** is built on Ubuntu 24.04 against the system libraries (X11 and Wayland bindings load at
run time, OpenGL through EGL/GLX). A desktop install has those; otherwise
`sudo apt install libegl1 libgl1 libx11-6 libxcursor1 libxi6 libxinerama1 libxrandr2
libxkbcommon0 libxkbcommon-x11-0`. The `.deb` and the `.rpm` bring the `.desktop` entry and the
icon along; the tar.gz is the bare command-line variant: make it executable and run it. There is no
AppImage.

None of this touches data: state and history stay in the system's state folder (see [“State and
files”](docs/DEVELOPMENT.en.md#state-and-files)).

For the newest build of `main` rather than the newest version: the current Mac bundle sits on the
pre-release page [`releases/tag/dev`](https://github.com/ajoe/System-Ping/releases/tag/dev) — no
version in the file name, replaced by every push, and therefore without a checksums file.

## Building

The source builds with [Cargo](https://doc.rust-lang.org/cargo/) and the system's Rust toolchain
(`rustup`). The whole building story — the X11/Wayland packages under Linux, the icons of the
program files per system, the macOS bundle and the CI gates with their tests — is in the
[development docs](docs/DEVELOPMENT.en.md#building).

## Using it

The program is called `system-ping` (`system-ping.exe` on Windows). The examples below are written
the Windows way; on Linux and macOS read `./target/release/system-ping` in their place.

```
system-ping.exe                        open the window
system-ping.exe --help                 overview of all arguments (alias: -h)
system-ping.exe --lang <de|en>         interface language for this run, without saving it
system-ping.exe --export-csv <file>    export the stored history as CSV and exit
system-ping.exe --screenshot <file.png> [view]   render a picture of the interface, as the test asks for it (alias: --shot)
system-ping.exe --shot <png> [view]    render a picture of the interface (chart|stats|events|settings|edit)
system-ping.exe --theme <light|dark>   override the look for this session
system-ping.exe --collect <seconds>    open the window briefly, measure, print numbers, exit
```

`--help` answers in the language of the run: German without `--lang`, English with `--lang en`.
This is the program's own output, not a transcription:

```
System-Ping Open Source — latency monitor

Without arguments the window opens with the last state (targets, settings, window size).
Measurements are written to the state folder automatically every 8 s.

Arguments:
  --help, -h              show this overview and exit
  --lang <de|en>          interface language for this run, without saving it
  --theme <light|dark>    force the look for this run, without saving it
  --collect <seconds>     measure in the window, report and exit (self test)
  --export-csv [file]     write the stored measurements as CSV and exit
                          (without a file name: default folder, timestamp in the name)
  --shot <file.png> [view]
                          render a picture of the interface and exit; views: chart,
                          events, stats, settings, edit, plus a horizon such as 24h

Environment variables:
  SYSTEM_PING_STATE_DIR   force the state folder (files, protocol, default export)
  SYSTEM_PING_MAX_FRAMES  abort the frame loop after n pictures (test runs only)
```

The picture can also show a different time window without touching the saved settings:
`--shot day.png 24h` (also “12 h”, “30 min”, “90 s”). The view and the window come directly after
the file, so `--shot pic.png stats 6h --theme dark`; an option word such as `--theme` otherwise
ends the list of views — or the picture would land on the chart.

The window starts measuring **on its own** — “▶ Start all” is already active from the first
frame; “■ Stop all” (or the single button per target, or the space bar) holds it.
`--collect` is the way to check the measurement without looking at the screen:

```
$ app\target\release\system-ping.exe --collect 10
collect: Gateway          192.168.178.1       samples=5 replies=5 last=1.0 ms
collect: DNS (Google)     8.8.8.8             samples=5 replies=5 last=13.0 ms
collect: DNS (Cloudflare) 1.1.1.1             samples=5 replies=5 last=10.0 ms
collect: 15 measurements in this time, 15 of them replies
```

The run saves its result, so `--export-csv` shows exactly those values right afterwards.

Targets are created in the settings panel (name + host). The default gateway is guessed from the
system's own routing table on the first start (`route print`/`ipconfig`, `ip route show`,
`route -n get default`). A **click** on a target in the left list opens the inline
editor: name, address, category and whether it is measured. Enter or “✓ Save” commits, Escape or
“✗ Cancel” discards. The editor also shows the target's details (measurements, mean, min/max,
losses in the visible time window). A second click on the same target leaves the editor standing
together with what was typed; only cancel, Escape, save or clicking another row close it — and a
pending edit is saved first. **Remove** sits in the editor's top left (“remove”), i.e. at the
target one is working on — no longer in the top right at the selected entry.

Adding a target happens in the bar above the list — two fields, Enter as confirmation. Deleting
the history is now **“Clear measurements”** under Data and expressly affects all targets. Under
**“Info”** stand the version and the git commit this build was made from — in a bug report, that
answers which program exactly is meant.

Every target gets its own line colour automatically, from a palette of eight; in the chart, the
legend, the list on the left and the sparklines it is always the same one. The colour button in the
editor changes it: choose a colour, or take the automatic one back with “Auto”. What you choose is
stored as a palette number and survives a restart; a target that was chosen by hand gives its
colour back to the automatic ones. When there are more targets than colours, colours are reused.
The small disc in front of the name is unaffected — it still shows the state
(green/yellow/orange/red).

**Your own order:** grab a row in the left list and hold it (left click, keep the button down),
then drag it up or down. The list rearranges itself under the pointer straight away, the dragged
row is drawn faded, the cursor shows the grabbing hand, and a grip of six dots on the left edge
marks the row. Letting go decides the final place — above another row's middle you land in front
of it, below its middle behind it, and in the gap between two rows exactly at that boundary. The
order is the one written to the state file, so it survives a restart. A target whose editor is
open cannot be dragged: the form has priority, and a drop onto it is deliberately refused — other-
wise it would hit one of the form's fields. Whether a press on a row is a click or a pull is egui's
own call, not ours: the hand may wander up to six points from where it pressed and still count as a
click, so dragging never opens an editor by accident and a click that slips a little never moves
the list. `app/tests/drag_order.rs` checks both cases with two *different* points for press and
release; one of them (`a_drag_released_far_from_where_it_began_...`) exists because pressing and
releasing at the same point is exactly what let this gesture ship broken once.

## Language

Every text of the interface comes from one single table (`app/src/i18n.rs`) — how the table is
built and what is deliberately not translated is in the
[development docs](docs/DEVELOPMENT.en.md#language-one-table-two-languages).

## Text

Every text follows one rule: black in the light look, white in the dark one; only the accents
and the selected text are deliberately coloured. How the rule is enforced inside egui
(`theme::apply`, the icon fonts and the monospace font Hack) and why symbols in the strings
have a quirk of their own is in the
[development docs](docs/DEVELOPMENT.en.md#text-always-the-same-black-or-white).

## Seeing what you want to measure

Whether a target is in the chart, the legend, the event list and the statistics is decided in one
place: it has to pass the text filter above (which searches name, address **and** category) and its
category has to be on.

* **Categories as switches.** The second row of the header holds one button per category in use
  (“Gateway”, “Local network”, “DNS”, …). Switched off, it hides every target of that category in
  all views — measuring continues, only the presentation is missing. The “all” button brings
  everything back; the choice is saved.
* **Single targets by clicking the legend.** Clicking a target's name in the legend at the top of
  the chart hides exactly that one target, a second click brings it back. Hidden targets stay in
  the legend — written weakly and with a hollow colour blob instead of a full disc — otherwise
  there would be no way back; the “◉” button at the right end of the same row switches the same
  target back on. They are missing from chart, status list and statistics table, and the totals
  row does not count them.
* **Nothing in the selection** is not an empty screen: the chart says what causes it (text filter,
  all targets hidden, category off), the statistics table writes “No target in the selection”.

## Paging and zooming the chart

Besides “◀ back”/“forward ▶” and the jump buttons to outliers (⚑), the chart itself can be driven:

* **Mouse wheel over the chart** zooms into the time window and back out again, centred on the spot
  under the pointer. The result is always one of the presets from the list above (5 s to 24 h), so
  the axis stays a name the combo box can show too. Zooming leaves “live”.
* **Double-click in the chart** goes back to the end: the window is set to “live”.

## How the chart paints: lines or dots

Two buttons sit at the right edge of the chart's heading, **“Lines”** and **“Dots”**. They answer
two different questions, which is why there are both:

* **Lines** (the default) connects each target's measurements into one curve. It shows *how* the
  latency develops — a slow climb, a step after a reboot.
* **Dots** paints every measurement as a dot of its own, and its size says how far the value stands
  from the **average of that target** — measured against the target's own spread. Values near the
  average stay specks; individually they are not interesting, the average has already said what
  they mean. What lies far out, above or below, is painted larger and in the colour the statistics
  use for an outlier.

Behind this: the problem with a connection is its outliers, and those are rare. In a curve that is
made mostly of the boring values between them, they disappear — as dots of different sizes they
stand out on their own. The same number the measurements table and the orange rings use decides
which ones: more than three standard deviations above the average of the target's own series. The
mode is saved together with the other settings.

## Keyboard

The shortcuts are printed on the view buttons and listed in the settings under “Keyboard”. They
only fire when no input field is active and no modifier key is held — otherwise they would do
exactly the wrong thing in a text field.

| Key | Effect |
| --- | --- |
| `1` `2` `3` `4` | chart · status list · statistics · settings |
| `space` | measure all targets or pause |
| `←` / `→` | page back / forward in the time window (a quarter of the window) |
| `Esc` | cancel an open editor, otherwise back to the current window (“live”) |
| `Enter` | add a new target while an address field has the focus |
| mouse wheel | over the chart: enlarge / shrink the time window |
| double-click | on an outage row: the chart jumps to that time |

## Measuring: interval and time window

The distance between two probes is not a free number but a step from `0.25 · 0.5 · 1 · 2 · 5 ·
10 s`. The bar above holds the only control at runtime, and the settings show the same value as a
readable line — two sliders for one thing were just an opportunity to contradict each other. A
stored or typed value lands on the nearest step.

The chart's time window is a preset (5 s to 24 h), not a slider; the log slider has moved out of
the header and now sits there as a preset list up to 24 h, where it belongs.

Minimising does not interrupt the measuring. Scheduling the probes and collecting their results
happens in `App::logic`, and `eframe` calls that method even when it is not painting the window —
so a minimised window keeps measuring just as a visible one does. What arrives in the meantime
carries the time of the program clock and fills the chart without a hole as soon as the window is
back on screen; only the painting waits for the window. `app/tests/minimised.rs` drives the app
the way a minimised window is driven — `logic` in a loop, `ui` never — and checks that the curve
stays unbroken.

## Statistics table

* **Sorting** by clicking a column header (↑/↓ show the direction). The first click sorts
  descending — “the worst first” —, the second turns it around. Only the order of the list is
  sorted: every target keeps its id and with it its colour.
* The **“Total” row** sums only the targets currently in the selection (text filter, category
  switches, hidden targets). Median and p95 come from **all replies together**, not as the mean of
  the medians — otherwise the row would state a latency no single target ever measured. A target
  without a reply does not pull the minimum to 0; with no reply at all, the minimum reads “—”.
* The table scrolls horizontally when not all columns fit the width.

## A chart over 24 hours

From two hours on, the axes are labelled with the time of day, otherwise with minutes and seconds.

So that a day is not a hole in the chart, the number of measurements a target keeps grows
automatically with the window: “Max. samples per target” therefore stands at **auto** (0). At 24 h
and one second apart that is about 260,000 values per target (roughly 6 MiB); whoever types a
number gets it, anything below 1,024 is raised to that floor. The sparklines in the left list cut
off at the p95 boundary of their own series (at least 40 ms), otherwise a single outlier would
flatten every other curve into a straight line.

## Event list

Every row carries the time `[HH:MM:SS]` (the same computation as in the CSV export), and the top
line reads “N of M” — only what belongs in the protocol is kept, but everything is counted. The
**“outages only”** switch hides recoveries and informational lines; a **double-click** on an outage
row jumps the chart to that moment. In the chart the list is embedded as a compact version below
the curve; in its own view it fills the whole space and starts at the oldest entry.

## Status bar

The counter “saved N s ago” says when the state file was last written (autosave runs every 8 s); a
separate “Save” button would be a third way for something that happens automatically anyway.
`Runtime` switches to `H:MM:SS` from one hour on. The **“CSV”** button exports straight into the
state folder and opens it; “⌂ Data” in the header does nothing else than show that folder window.

Two kinds of sentences share this one line: what a click reported (“3 → 1” after a move, “target
saved”, which path an export is writing) and what announced itself (a measurement, a protocol file
that can no longer be written, a save that did not go through, the autostart answer from the
registry). Whatever the user did last
wins — and stays winning, not just for one frame. The automatic warning is not thrown away in the
process: it comes back as soon as nothing newer is in the way, because it is still true; a protocol
file that gets retried every 30 s must not be allowed to bury an action for half a minute. The
reason this needed a rule at all: while nothing was being measured the bar kept its previous text,
so a click with measuring stopped looked like no click at all. `app/tests/fixes.rs` checks this.

## State and files

The file `system-ping-state.json` (options, history, window place, language) is read part by
part and written atomically; where the state folder sits per system and what the CSV export
writes is in the [development docs](docs/DEVELOPMENT.en.md#state-and-files).

## What is still missing

Three fields are stored in the state file but deliberately have no button because nothing is behind
them: sound on outage/recovery, tray icon, start minimised. The values are kept in case one of the
features arrives later.

## Pictures

`app/shots/` holds one current screen per language (German dark, English light), produced with
`--shot`; the commands for that are in the
[development docs](docs/DEVELOPMENT.en.md#pictures).

## Folders

The sources sit in the `app/` crate, the icons in `assets/`, the Windows installer in
`installer/`, the GitHub Actions files in `.github/workflows/`. What every folder holds is in
the [development docs](docs/DEVELOPMENT.en.md#folders).
