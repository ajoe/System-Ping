# System-Ping: Entwicklung

[English version: DEVELOPMENT.en.md](DEVELOPMENT.en.md) · [Bedienung und Download: README.md](../README.md)

Diese Datei ist die Entwickler-Doku: Bauen und Testen, die Plattformunterschiede im Code, das
Mac-Bündel, die Internals von Texten, Farben und Schriften sowie das Zustandsformat. Was die
Oberfläche tut und wie man sie bedient, steht im [README](../README.md).

## Bauen

Voraussetzung ist ein normales Rust-Toolchain-Setup (`rustup`). Auf Windows ist das der
MSVC-VS-Build; auf Linux werden neben dem Compiler auch die X11-/Wayland-Entwicklungsdateien
gebraucht, weil `eframe` direkt gegen die Systembibliotheken bindet:

```sh
# Debian/Ubuntu
sudo apt install build-essential pkg-config libgl1-mesa-dev libx11-dev libxcursor-dev \
                 libxi-dev libxinerama-dev libxrandr-dev libwayland-dev libxkbcommon-dev
# Fedora
sudo dnf install gcc mesa-libGL-devel libX11-devel libXcursor-devel libXi-devel \
                 libXinerama-devel libXrandr-devel wayland-devel libxkbcommon-devel
```

macOS braucht nur die Command Line Tools (`xcode-select --install`). Unter Windows enthält
`app/.cargo/config.toml` nur einen Unterdrückungsfilter für eine irreführende Linker-Warnung von
`ring`; die Datei kann gelöscht werden, das Projekt baut dann unverändert.

```sh
cd app
cargo build --release        # -> app/target/release/system-ping(.exe)
cargo test                   # über 120 Tests (Unit + Integration), ohne GUI
cargo clippy --all-targets   # sauber
./macos/bundle.sh            # nur macOS: -> app/target/macos/System-Ping.app (siehe „Mac: ein Bündel")
```

Genau diese Gates laufen auch ohne Hand: `ci.yml` prüft jeden Push und Pull Request auf Windows,
Linux und macOS, und baut dabei jeweils eine Programmdatei, die einen Rahmen malt (`--shot`) — ein
Binary, das kein Fenster bekommt, ist nicht baubar, auch wenn es kompiliert. Bei jedem dieser Läufe
baut `ci.yml` außerdem das Mac-Bündel (`System-Ping.app`, siehe „Mac: ein Bündel statt eines
nackten Programms") und lädt es als Artefakt des Laufs hoch — geprüft wird die Form damit nicht
erst von einem Release. Der jeweils neueste Stand liegt zusätzlich auf einer ständigen Pre-
Release-Seite, [`releases/tag/dev`](https://github.com/ajoe/System-Ping/releases/tag/dev): dieselbe
Datei, bei jedem Push ersetzt, ohne Versionsnummer im Namen und ohne Verfallsdatum.
`release.yml` macht dasselbe für die Release-Dateien (siehe [„Herunterladen"](../README.md#herunterladen)).

Andere Systeme lassen sich von Hand prüfen (Typ-Check, ohne deren Bibliotheken zu binden):

```sh
rustup target add x86_64-apple-darwin x86_64-unknown-linux-gnu
cargo check --target x86_64-unknown-linux-gnu --profile test --lib   # warntfrei
```

Die Tests brauchen kein Internet: sie pingen `127.0.0.1` mit dem `ping` des Systems. Eine Maschine,
die ICMP an das eigene Loopback verwirft (manche Firewalls, manche Build-Umgebungen), kann den
einen Test nicht ausführen, der die Live-Schleife wirklich messen lässt — er sagt dann per
Ausgabe Bescheid und überspringt sich.

## Plattformunterschiede

Alles, was ein Betriebssystem anders macht, sitzt abgesondert in `app/src/platform/` — die
übrige App fragt nie, auf welchem System sie läuft:

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Zustandsordner | neben der `.exe` (portabel) | `$XDG_DATA_HOME/system-ping`, sonst `~/.local/share/system-ping` | `~/Library/Application Support/system-ping` |
| Ping-Aufruf | `ping -n 1 -w <ms>` | `ping -c 1 -W <s>` | `ping -c 1 -W <ms>` |
| Gateway erraten | `route print`, sonst `ipconfig` | `ip route show`, sonst `netstat -rn` | `route -n get default`, sonst `netstat -rn` |
| Autostart | `HKCU\...\Run` | nicht angeboten | nicht angeboten |
| Dateisymbol | in die `.exe` eingebettet | `.desktop`-Eintrag im `.deb`/`.rpm` | `.icns` im Bundle (`app/macos/bundle.sh`) |

Fehlende Funktionen sagen `false`/`None` statt so zu tun, als gäbe es sie: Der Autostart-Knopf
in der Kopfzeile und das Kontrollkästchen in den Einstellungen erscheinen auf Linux und macOS
gar nicht erst, und die Einstellungen erklären stattdessen, dass dieser Punkt dort nicht
unterstützt wird. `SYSTEM_PING_STATE_DIR` setzt den Zustandsordner auf jedem System.

## Symbol der Programmdatei

Nur Windows kennt ein in die Programmdatei eingebettetes Symbol: `app/build.rs` hängt die
Ressourcen zur Buildzeit an — `assets/icon.ico` als Dateisymbol (16/32/48/64/256 px) plus ein
Versionsblock. Das erledigt die Kiste [`winresource`] aus einer `.rc`; der normale Linker bettet
sie ein, es braucht keinen extra Schritt und kein Nachbearbeiten der `.exe`. Auf Linux und macOS
macht `build.rs` deshalb nichts — dort reist das Symbol als Datei neben dem Programm.

```sh
cargo build --release   # .res entsteht in app/target/release/build/system-ping/*/out/
```

Das Dateisymbol des Mac-Bündels entsteht zur gleichen Zeit aus `assets/icon.png`:
`app/macos/bundle.sh` erzeugt daraus mit `sips` und `iconutil` ein `icon.icns` (16/32/64/128/256 px,
ohne hochskalierte Größen über 256 px) und legt es in `System-Ping.app/Contents/Resources/`.

Das Fenstersymbol zur Laufzeit ist unabhängig davon direkt in `main.rs` eingebettet
(`assets/icon.png`), damit auch `cargo run` auf jedem System ein Symbol zeigt.

[`winresource`]: https://crates.io/crates/winresource

## Mac: ein Bündel statt eines nackten Programms

`target/release/system-ping` ist eine Mach-O-Datei und damit für macOS eine ausführbare Datei wie
ein Shell-Skript. Wer sie im Finder doppelt oder `open` darauf setzt, bekommt deshalb kein
Programmfenster, sondern Terminal: Terminal.app hat sich für genau diesen Dateityp als „Shell“
gemeldet und startet das Programm darin. Ein Terminal-Fenster, das beim Start aufgeht, ist also kein
Verhalten des Programms — es hat selbst keinen Terminal-Start (der `windows_subsystem`-Schalter in
`main.rs` betrifft nur Windows).

Richtig startet der Mac das Programm als Bündel. `app/macos/bundle.sh` baut es aus dem fertigen
Binary — ohne weiteres Werkzeug als die Command Line Tools, ohne Änderung am Programm selbst:

```sh
cd app
cargo build --release          # oder: ./macos/bundle.sh, das den Aufbau gleich mitmacht
./macos/bundle.sh              # -> app/target/macos/System-Ping.app
open target/macos/System-Ping.app
```

Was das Skript in `app/target/macos/` zusammenlegt, ist der Ordner, den ein Doppelklick im Finder
öffnet: die Programmdatei in `Contents/MacOS/`, die aus `macos/Info.plist` gemachte
`Contents/Info.plist` mit Version und Name aus `Cargo.toml`, das `icon.icns` dazu, eine Ad-hoc-
Signatur und die Anmeldung beim LaunchServices-Dienst, damit das neue Symbol nicht erst nach einer
Weile im Dock ankommt. `--no-build` nimmt den fertigen Binary, wenn es schnell gehen soll.

Am Programm ändert das nichts: Der Zustandsordner bleibt auf macOS
`~/Library/Application Support/system-ping` (`app/src/platform/statedir.rs`), Ziele, Verlauf und
Fensterlage sind also in beiden Startarten dieselben. Zum Installieren genügt ein
`cp -R app/target/macos/System-Ping.app /Applications`.

## Texte: eine Tabelle, zwei Sprachen

Alle Texte der Oberfläche hängen in `app/src/i18n.rs`: pro Text ein Eintrag für Deutsch und einer
für Englisch, gruppiert nach dem Ort, an dem er erscheint. Aus dieser Tabelle erzeugt ein Makro
pro Text eine Methode (`lang.chart()`, `lang.tip_sort_fmt()`), und jede Stelle im Programm holt
sich ihren Text darüber — deshalb braucht ein Sprachwechsel keinen Neustart und keinen Aufbau: die
nächste Runde fragt einfach erneut nach.

Bewusst **nicht** übersetzt werden Dinge, die Daten sind statt Oberfläche: die Protokoll-Datei und
die Ereigniszeilen, die sie schreibt, bleiben Deutsch (ein Export, der beim Umstellen seine eigene
Vergangenheit umetikettiert, wäre schwer zu lesen), ebenso die CSV-Kopfzeile
(`timestamp,target,latency_ms,status`) und die Platzhalter in den Adressfeldern. Die Kategorie- und
Ansichts-Namen aus `TargetKind::label()` / `View::label()` sind ebenfalls Deutsch geblieben — sie
dienen als beständige Kennung in Protokoll und Screenshot-Argumenten; was man sieht, kommt aus
`Lang::kind()` bzw. `Lang::view()`.

Neue Texte anlegen heißt: einen Arm in `texts!` schreiben (je einer für `de` und `en`) **und** den
Namen in die Liste von `accessors!` eintragen. Fehlt der Name dort, fehlt die Methode; wird er
doppelt eingetragen, scheitert der Build — beides also mit einer Fehlermeldung, nicht still.

## Schrift: immer dasselbe Schwarz bzw. Weiß

Alle Texte folgen einer einzigen Regel: im hellen Aussehen **schwarz**, im dunklen **weiß** — über
Labels, Knöpfe, Überschriften, Eingabefelder, Achsenbeschriftung und das vom Maler gezeichnete
Diagramm hinweg. egui bringt das anders mit (seine hellen Knöpfe sind grau 60, seine Labels grau 80,
im dunklen Aussehen grau 140 und 180), deshalb schreibt `theme::apply` die eine Farbe in alle fünf
Widget-Zustände; ein starker Text ist dadurch wirklich weiß bzw. schwarz und nicht nur heller grau.

Was leiser aussehen soll — ausgeblendete Ziele, Achsen, Hinweistext — ist dasselbe Schwarz bzw.
Weiß mit weniger Stärke, nie ein eigenes Grau. Nur zwei Dinge sind bewusst gefärbt: die Akzente
(Ausfall rot, Warnung amber, gut grün, die Linienfarbe eines Ziels) und der markierte Text, der auf
blauer Markierung die Gegenfarbe braucht. `app/tests/textcolor.rs` prüft die Regel.

Eine egui-Eigenart ist dabei im Blick zu behalten: `RichText::weak()` setzt die Farbe **im Text
selbst**, noch bevor das Widget malt — die vom Widget geholt Farbe füllt nur Löcher. Ein schwach
geschriebenes auswählbares Label (die Ansichts-Knöpfe oben, die Kategorie-Chips) blieb deshalb grau,
während der „▶ Alle starten"-Knopf daneben korrekt schwarz war. Deshalb tragen solche Knöpfe in
`ui::view_text` keinen `weak()`: was aktiv ist, sagt der Auswahlhintergrund und nicht eine blassere
Schrift.

Symbole in den Texten sind ein eigener Fall, denn keine der Schriften, die egui mitbringt, hat sie
von sich aus: Ubuntu-Light, die proportionelle Schrift hinter jedem Wort, hat Buchstaben, Umlaute
und Gedankenstriche — und kein ▶. Die Icon-Schriften (`NotoEmoji`, `emoji-icon-font`) sind seit
egui 0.37 hinter das Feature `monochrome_emoji_fonts` gelegt, und eframe schaltet es nicht durch; es
steht deshalb direkt am `egui`-Eintrag in `app/Cargo.toml`. Was danach noch fehlte, waren die Pfeile
der Tastaturkürzel-Tabelle, das ● von „Live" und das ◉ einer markierten Zeile: die liegen nur in
Hack, der Monospace-Schrift. `theme::install_fonts` hängt Hack ans Ende der proportionellen Familie,
somit spricht für diese Zeichen die Monospace-Schrift und für jeden Buchstaben weiterhin
Ubuntu-Light. Zeichen, die keine der mitgebrachten Schriften hat — ✕ ✓ ✗ ⌂ — sind aus den Strings
heraus und durch × ✔ ✖ 📁 ersetzt. `app/tests/fonts.rs` liest jeden Nicht-ASCII-Buchstaben der
Strings in `src` und vergleicht seine Glyphe mit der `.notdef`-Glyphe: ein Zeichen ohne Glyphe fällt
im Test auf und nicht erst im Fenster.

## Zustand und Dateien

* Speicherverzeichnis: auf Windows **neben der Programmdatei** (portabel), auf Linux
  `$XDG_DATA_HOME/system-ping` bzw. `~/.local/share/system-ping`, auf macOS
  `~/Library/Application Support/system-ping`. Auf jedem System über die Umgebungsvariable
  `SYSTEM_PING_STATE_DIR` erzwingbar (siehe „Plattformunterschiede").
* `system-ping-state.json` — Optionen plus Verlauf. Version 2 speichert jeden Messwert mit
  absoluter Unix-Zeit in Millisekunden; Dateien von Version 1 (Sekunden seit Prozessstart)
  werden beim Laden auf eine echte Zeitachse gehoben.
* Diese Datei wird **stückweise gelesen und atomar geschrieben**. Ein Teil, der sich nicht lesen lässt
  — ein `options`-Block mit einem Feld, das diese Version nicht kennt, eine Zeile im Verlauf, die keine
  Zeile ist — kostet nur diesen Teil, der Rest der Datei gilt weiter. Eine Datei, die größer als 32 MiB
  ist, wird nicht gelesen (das ist eher ein vertipptes Zustandsverzeichnis als die eigenen Einstellungen),
  und eine Verlaufszeile, die tiefer verschachtelt ist als das Format je schreibt, wird einzeln
  verworfen. Geschrieben wird über eine Nebendatei mit anschließendem Umbenennen: Wer beim Speichern
  abstürzt oder den Strom verliert, findet beim nächsten Start die bisher vollständige Datei — die
  halbfertige war noch nicht am richtigen Namen. Geht ein Speichern dagegen schief, weil die Datei
  von einem anderen Programm gehalten wird oder das Verzeichnis fehlt, sagt das die Statusleiste
  („Speichern fehlgeschlagen: …"), und die „zuletzt gespeichert vor …"-Zeit bleibt stehen: Sie soll
  nur eine Datei bestätigen, die wirklich da ist. `app/tests/save_status.rs` prüft beide Fälle.
* Dieselbe Datei merkt sich die **Fenstergröße und -position** (Feld `window`, innere Position in
  physikalischen Pixeln, Größe in logischen Punkten). Beim nächsten Start liegt das Fenster wieder
  da, wo es war; unplausible Werte (Null oder winzig) werden verworfen und es gibt die
  Standardgröße 1080×700. Ein `--shot` ändert die gespeicherte Lage nicht.
* Dieselbe Datei merkt sich auch die **Sprache** (Feld `language`, `de` oder `en`). Ein `--lang`
  auf der Befehlszeile gilt nur für diesen Start und schreibt nichts zurück.
* CSV-Export: `timestamp,target,latency_ms,status` mit lokalen ISO-8601-Stempeln. „CSV exportieren"
  schreibt in den Zustandsordner, „Speichern unter…" fragt vorher nach einem Ziel; beides läuft im
  Hintergrund, damit das Fenster beim Antworten nicht stehenbleibt. Die Statusleiste nennt die Datei,
  auf die man wartet, und später ihr Ergebnis. Eine optionale Protokoll-Datei
  schreibt jeden Messwert sofort fortlaufend mit. Ein Zielname, der mit `=`, `+`, `-` oder `@` beginnt,
  steht im Export mit vorangestelltem `'` — sonst macht Excel aus der Zelle eine Formel, und die
  Zielnamen sind freie Eingabe. Anführungszeichen und Zeilenumbrüche in einem Namen werden escaped,
  damit ein Messwert eine Zeile bleibt.

## Bilder

`app/shots/` hält je einen aktuellen Bildschirm pro Sprache (Deutsch dunkel, Englisch hell),
erzeugt mit `--shot`:

```sh
system-ping.exe --shot app\shots\de-chart.png chart
system-ping.exe --lang en --theme light --shot app\shots\en-chart.png chart
```

## Ordner

* `app/` — Crate (Quellcode in `app/src`, darunter `app/src/platform/` für alles
  Betriebssystem-spezifische, GUI-freie Tests in `app/tests`, `build.rs` für die
  Windows-Ressourcen, `macos/` für das Mac-Bündel (`bundle.sh` und `Info.plist`),
  `packaging/linux/` für den `.desktop`-Eintrag der Linux-Pakete,
  Screenshots in `app/shots`)
* `assets/` — `icon.ico` (Dateisymbol) und `icon.png` (Fenstersymbol zur Laufzeit)
* `installer/` — das NSIS-Skript des Windows-Installers
* `.github/workflows/` — `ci.yml` (die Gates bei jedem Push, auf Windows, Linux und macOS; das
  Mac-Bündel als Artefakt des Laufs und als Datei auf der `dev`-Pre-Release-Seite) und
  `release.yml` (die Release-Dateien für alle drei Systeme, gebaut auf einem Tag)
* `reference/` — Screenshots des Vorbilds und eigene Vergleichsbilder
* `capture/` — Hinweise zum Referenzmaterial