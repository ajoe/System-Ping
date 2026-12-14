# System-Ping: development

[Deutsche Fassung: DEVELOPMENT.md](DEVELOPMENT.md) · [Usage and download: README.en.md](../README.en.md)

This file is the developer documentation: building and testing, the platform differences in the
code, the macOS bundle, the internals of texts, colours and fonts, and the state format. What the
interface does and how to operate it is in the [README](../README.en.md).

## Building

The prerequisite is a normal Rust toolchain setup (`rustup`). On Windows that is the MSVC build; on
Linux, besides the compiler you also need the X11/Wayland development packages, because `eframe`
binds directly against the system libraries:

```sh
# Debian/Ubuntu
sudo apt install build-essential pkg-config libgl1-mesa-dev libx11-dev libxcursor-dev \
                 libxi-dev libxinerama-dev libxrandr-dev libwayland-dev libxkbcommon-dev
# Fedora
sudo dnf install gcc mesa-libGL-devel libX11-devel libXcursor-devel libXi-devel \
                 libXinerama-devel libXrandr-devel wayland-devel libxkbcommon-devel
```

macOS only needs the command line tools (`xcode-select --install`). On Windows,
`app/.cargo/config.toml` holds nothing but a suppression filter for a misleading linker warning from
`ring`; the file can be deleted and the project builds unchanged.

```sh
cd app
cargo build --release        # -> app/target/release/system-ping(.exe)
cargo test                   # over 120 tests (unit + integration), no GUI
cargo clippy --all-targets   # clean
./macos/bundle.sh            # macOS only: -> app/target/macos/System-Ping.app (see “macOS: a bundle”)
```

Those same gates run without anyone typing them: `ci.yml` checks every push and pull request on
Windows, Linux and macOS, and each of those jobs builds a program file that paints one frame
(`--shot`) — a binary that cannot get a window is not buildable, however well it compiles. Every one
of those runs builds the Mac bundle too (`System-Ping.app`, see “macOS: a bundle instead of a bare
program”) and uploads it as an artefact of the run, so that shape is tested by a push and not by a
release alone. The newest of those bundles also sits on a standing pre-release page,
[`releases/tag/dev`](https://github.com/ajoe/System-Ping/releases/tag/dev): the same file, replaced
by every push, with no version in its name and no expiry date. `release.yml` does the same for the
release files (see [“Download”](../README.en.md#download)).

Other systems can be checked by hand (type check only, without binding their libraries):

```sh
rustup target add x86_64-apple-darwin x86_64-unknown-linux-gnu
cargo check --target x86_64-unknown-linux-gnu --profile test --lib   # no warnings
```

The tests need no internet: they ping `127.0.0.1` with the system's own `ping`. A machine that
drops ICMP to its own loopback (some firewalls, some build environments) cannot run the one test
that lets the live loop actually measure — it says so in its output and skips itself.

## What differs per platform

Everything a given OS does differently is fenced off in `app/src/platform/` — the rest of the app
never asks which system it is on:

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| state folder | next to the `.exe` (portable) | `$XDG_DATA_HOME/system-ping`, else `~/.local/share/system-ping` | `~/Library/Application Support/system-ping` |
| ping call | `ping -n 1 -w <ms>` | `ping -c 1 -W <s>` | `ping -c 1 -W <ms>` |
| gateway guess | `route print`, else `ipconfig` | `ip route show`, else `netstat -rn` | `route -n get default`, else `netstat -rn` |
| autostart | `HKCU\...\Run` | not offered | not offered |
| file icon | embedded in the `.exe` | `.desktop` entry in the `.deb`/`.rpm` | `.icns` in a bundle (`app/macos/bundle.sh`) |

Missing features answer `false`/`None` instead of pretending: on Linux and macOS the autostart
button in the top bar and the checkbox in the settings do not appear at all, and the settings screen
explains that the feature is unsupported there instead. `SYSTEM_PING_STATE_DIR` overrides the folder
on every system.

## The executable's icon

Only Windows knows an icon embedded inside the program file: `app/build.rs` attaches the resources
at build time — `assets/icon.ico` as the file icon (16/32/48/64/256 px) plus a version block. The
[`winresource`] crate turns that into a `.res`; the normal linker embeds it, so no extra step and no
post-processing of the `.exe` is needed. On Linux and macOS `build.rs` does nothing, because there
the icon travels as a file next to the program.

```sh
cargo build --release   # the .res appears in app/target/release/build/system-ping/*/out/
```

The file icon of the macOS bundle is made from `assets/icon.png` at the same time:
`app/macos/bundle.sh` turns it into an `icon.icns` with `sips` and `iconutil` (16/32/64/128/256 px,
nothing above 256 px invented by upscaling) and puts it in `System-Ping.app/Contents/Resources/`.

The window icon at runtime is independent of that and embedded directly in `main.rs`
(`assets/icon.png`), so `cargo run` shows an icon on every system too.

[`winresource`]: https://crates.io/crates/winresource

## macOS: a bundle instead of a bare program

`target/release/system-ping` is a Mach-O file, which to macOS is an executable in the same sense as
a shell script. Double clicking it in Finder, or putting `open` on it, therefore does not bring up
the program's window but Terminal: Terminal.app has claimed exactly that file type as its “Shell”
role and runs the program inside itself. A terminal window that opens at launch is thus not the
program's doing — it never starts a shell itself (the `windows_subsystem` switch in `main.rs` only
concerns Windows).

A Mac starts the program properly as a bundle, and `app/macos/bundle.sh` builds one from the finished
binary — with nothing beyond the command line tools, and with nothing in the program changed:

```sh
cd app
cargo build --release          # or: ./macos/bundle.sh, which builds it as part of the run
./macos/bundle.sh              # -> app/target/macos/System-Ping.app
open target/macos/System-Ping.app
```

What the script assembles in `app/target/macos/` is the folder a double click in Finder opens: the
program in `Contents/MacOS/`, the `Contents/Info.plist` made from `macos/Info.plist` with the name
and version taken from `Cargo.toml`, that `icon.icns` next to it, an ad-hoc signature, and a report
to the LaunchServices service so the new icon does not take a while to reach the Dock. `--no-build`
takes the binary that is already there when it has to be quick.

None of this touches the program: on macOS the state folder stays
`~/Library/Application Support/system-ping` (`app/src/platform/statedir.rs`), so both ways of
starting it find the same targets, history and window place. To install it,
`cp -R app/target/macos/System-Ping.app /Applications` is enough.

## Language: one table, two languages

Every text of the interface hangs in `app/src/i18n.rs`: one entry in German and one in English per
text, grouped by the place where it appears. From that table a macro generates one method per text
(`lang.chart()`, `lang.tip_sort_fmt()`), and every place in the program asks for its text through
it — which is why switching languages needs no restart and no rebuild: the next pass simply asks
again.

Deliberately **not** translated are things that are data rather than interface: the protocol file
and the event lines it writes stay German (an export that relabels its own past when a switch is
flipped would be hard to read), as does the CSV header (`timestamp,target,latency_ms,status`) and
the placeholder texts in the address fields. The category and view names from
`TargetKind::label()` / `View::label()` stayed German too — they serve as stable identifiers in the
protocol and the screenshot arguments; what is shown comes from `Lang::kind()` and `Lang::view()`.

Adding a text means: write an arm in `texts!` (one for `de`, one for `en`) **and** add the name to
the list in `accessors!`. If the name is missing there, the method is missing; if it is entered
twice, the build fails — both with an error message rather than silently.

## Text: always the same black or white

Every text follows one rule: black in the light look, **white** in the dark one — across labels,
buttons, headings, input fields, axis labels and the chart drawn by the painter. egui ships this
differently (its light buttons are grey 60, its labels grey 80, in the dark look grey 140 and
180), so `theme::apply` writes the one colour into all five widget states; strong text is thereby
truly white or black rather than just a lighter grey.

What should look quieter — hidden targets, axes, hint text — is the same black or white with less
strength, never a grey of its own. Only two things are deliberately coloured: the accents (outage
red, warning amber, good green, a target's own line colour) and selected text, which needs the
opposite colour on a blue highlight. `app/tests/textcolor.rs` checks the rule.

One egui quirk has to be kept in mind: `RichText::weak()` sets the colour **inside the text**,
before the widget paints — the colour taken from the widget only fills holes. A weakly written
selectable label (the view buttons above, the category chips) therefore stayed grey while the
“▶ Start all” button next to it was correctly black. That is why such buttons in `ui::view_text`
carry no `weak()`: what is active is said by the selection background and not by paler type.

Symbols in the strings are a case of their own, because none of the fonts egui ships has them on
its own: Ubuntu-Light, the proportional font behind every word, has letters, umlauts and dashes —
and no ▶. Since egui 0.37 the icon fonts (`NotoEmoji`, `emoji-icon-font`) sit behind the
`monochrome_emoji_fonts` feature, and eframe does not switch it on, so it is set on the `egui` entry
of `app/Cargo.toml`. What was still missing after that were the arrows of the shortcut table, the ●
of “Live” and the ◉ of a marked row: those are only in Hack, the monospace font.
`theme::install_fonts` appends Hack to the end of the proportional family, so those characters are
answered by the monospace font while every letter stays Ubuntu-Light. The characters no shipped font
has at all — ✕ ✓ ✗ ⌂ — are out of the strings and replaced by × ✔ ✖ 📁. `app/tests/fonts.rs` reads
every non-ascii character of the strings in `src` and compares its glyph with the `.notdef` picture:
a character without a glyph shows up in the test, not in the window.

## State and files

* State folder: **next to the program file** on Windows (portable), `$XDG_DATA_HOME/system-ping`
  or `~/.local/share/system-ping` on Linux, and `~/Library/Application Support/system-ping` on
  macOS. On every system it can be forced with the environment variable `SYSTEM_PING_STATE_DIR`
  (see “What differs per platform”).
* `system-ping-state.json` — options plus history. Version 2 stores every measurement with an
  absolute Unix time in milliseconds; version 1 files (seconds since process start) are lifted onto
  a real time axis when loaded.
* That file is **read part by part and written atomically**. A part that cannot be read — an
  `options` block with a field this version does not know, a history entry that is not an entry —
  costs only itself, and the rest of the file still counts. A file bigger than 32 MiB is not read at
  all (that is a mistyped state folder rather than one's own settings), and a history entry that
  nests deeper than the format ever writes is dropped on its own. Writes go through a sibling file
  and a rename, so a crash or a power loss halfway through a save leaves the previous, complete file
  where the next start looks for it. A save that fails for a different reason — the file held open by
  another program, a state folder that is not there — says so in the status bar (“Could not save:
  …”), and the “saved … s ago” clock stops advancing: it should only confirm a file that really
  exists. `app/tests/save_status.rs` checks both cases.
* The same file remembers the **window size and position** (field `window`, inner position in
  physical pixels, size in logical points). On the next start the window lies where it was;
  implausible values (zero or tiny) are discarded and the default size 1080×700 stands. A `--shot`
  does not change the stored position.
* The same file also remembers the **language** (field `language`, `de` or `en`). A `--lang` on the
  command line is valid only for that run and writes nothing back.
* CSV export: `timestamp,target,latency_ms,status` with local ISO-8601 stamps. “Export CSV” writes
  into the state folder, “Save as…” asks for a destination first; both run in the background so the
  window does not stall while answering. The status bar names the file one is waiting for, and
  later its result. An optional protocol file writes every measurement on continuously, right away.
  A target name that starts with `=`, `+`, `-` or `@` is written with a leading `'` — otherwise a
  spreadsheet turns that cell into a formula, and target names are free input. Quotes and line
  breaks inside a name are escaped, so one measurement stays one line.

## Pictures

`app/shots/` holds one current screen per language (German dark, English light), produced with
`--shot`:

```sh
system-ping.exe --shot app\shots\de-chart.png chart
system-ping.exe --lang en --theme light --shot app\shots\en-chart.png chart
```

## Folders

* `app/` — the crate (sources in `app/src`, including `app/src/platform/` for everything
  OS-specific, GUI-free tests in `app/tests`, `build.rs` for the Windows resources, `macos/` for the
  Mac bundle (`bundle.sh` and `Info.plist`), `packaging/linux/` for the `.desktop` entry the Linux
  packages ship, screenshots in `app/shots`)
* `assets/` — `icon.ico` (file icon) and `icon.png` (window icon at runtime)
* `installer/` — the NSIS script of the Windows installer
* `.github/workflows/` — `ci.yml` (gates on Windows, Linux and macOS for every push; the Mac bundle
  as an artefact of the run and as a file on the `dev` pre-release page) and
  `release.yml` (the release files for all three systems, built on a tag)
* `reference/` — screenshots of the original and own comparison pictures
* `capture/` — notes about the reference material