# System-Ping Open Source

[English version: README.en.md](README.en.md)

Ein kleiner Netzwerk-Latenz-Monitor für Windows, Linux und macOS: mehrere Ziele im Intervall
anpingen, Verlauf pro Ziel behalten, Live-Diagramm, Statistik, Statusliste, Alarme und CSV-Export.

Gebaut als Clean-Room-Nachbau: die Oberfläche orientiert sich an Screenshots eines
kommerziellen Werkzeugs, der Code ist vollständig eigenständig (Rust + [egui/eframe]).

Die Oberfläche ist zweisprachig: **Deutsch und Englisch**, umschaltbar in den Einstellungen
unter „Sprache“ (oder einmalig per `--lang en`). Alle Texte kommen aus einer einzigen Tabelle
(`app/src/i18n.rs`), die Wahl wird mit den übrigen Optionen gespeichert.

![Die Diagramm-Ansicht: Live-Kurve pro Ziel im dunklen Aussehen](app/shots/de-chart.png)

## Herunterladen

Die [aktuelle Version](https://github.com/ajoe/System-Ping/releases/latest) hat für jedes der drei
Systeme eine fertige Datei. Gebaut werden sie von GitHub Actions — je System auf dem laufenden
Runner, weil die Programmdatei für ein System auf einem anderen nicht entsteht — und zwar bei jedem
Tag: `v0.9.1` ergibt die Dateien unten (`.github/workflows/release.yml`).

| Datei | |
| --- | --- |
| `System-Ping-<version>-macos-arm64.zip` | `System-Ping.app` für Apple Silicon: Doppelklick, ohne Terminal-Fenster |
| `system-ping-<version>-macos-arm64.tar.gz` | dieselbe Programmdatei ohne Bundle, für die Befehlszeile (`--help`) |
| `System-Ping-<version>-windows-x64.zip` | `System-Ping.exe` (Datei-Symbol und Version stecken in der Datei) und `icon.ico` |
| `system-ping-<version>-linux-x64.tar.gz` | die Programmdatei für die Befehlszeile (x86_64) |
| `System-Ping-<version>-windows-x64.exe` | Windows-Installer für den aktuellen Benutzer (kein UAC): `%LOCALAPPDATA%\Programs\System-Ping` mit PATH-Eintrag und Startmenü-Knüpfung; der Uninstall behält die Zustandsdateien |
| `system-ping_<version>-1_amd64.deb` | Debian-/Ubuntu-Paket mit `.desktop`-Eintrag und Symbol |
| `system-ping-<version>-1.x86_64.rpm` | RPM-Paket (Fedora, RHEL, openSUSE) mit `.desktop`-Eintrag und Symbol |
| `System-Ping-<version>-macos-arm64.dmg` | macOS-Disc-Image mit `System-Ping.app` |
| `SHA256SUMS.txt` | Prüfsummen aller Dateien |

**macOS** ist ad-hoc signiert, nicht von Apple notarisiert, und ein Download aus dem Netz bekommt
deshalb das Quarantäne-Attest des Systems. Vor dem ersten Start die App nach `/Applications`
verschieben — aus dem Download-Ordner heraus verlagert macOS eine quarantänebehaftete App sonst an
einen zufälligen, schreibgeschützten Ort — und, falls macOS sie zurückweist, Sekundärklick →
„Öffnen“ oder `xattr -dr com.apple.quarantine /Applications/System-Ping.app`. Für die einzelne
Programmdatei aus dem Browser gilt dasselbe (`xattr -d com.apple.quarantine <datei>`); mit `curl`
geladene Dateien sind nicht betroffen.

**Windows** braucht die Visual-C++-Laufzeit, die ein aktuelles Windows ohnehin hat; die `.exe` liegt
portabel, der Zustandsordner entsteht neben ihr. Der `.exe`-Installer richtet dieselbe App für den
aktuellen Benutzer ein — kein UAC, Ordner in `%LOCALAPPDATA%\Programs\System-Ping` mit PATH-Eintrag
und Startmenü-Knüpfung — und behält beim Uninstall die Zustandsdateien.

**Linux** ist auf Ubuntu 24.04 gegen die Systembibliotheken gebaut (X11- und Wayland-Bindungen werden
zur Laufzeit geladen, OpenGL über EGL/GLX). Auf einem Desktop sind die alle da; sonst hilft
`sudo apt install libegl1 libgl1 libx11-6 libxcursor1 libxi6 libxinerama1 libxrandr2
libxkbcommon0 libxkbcommon-x11-0`. Das `.deb` und der `.rpm` bringen den `.desktop`-Eintrag und das
Symbol gleich mit; die tar.gz-Datei ist die reine Befehlszeilen-Variante: ausführbar machen und
starten. Ein AppImage gibt es nicht.

Zustände und Historie bleiben bei alledem unangetastet: Bundle und Programmdatei benutzen den
Zustandsordner des Systems (siehe [„Zustand und Dateien“](docs/DEVELOPMENT.md#zustand-und-dateien)).

Wer nicht auf die nächste Version warten will, findet das jeweils aktuelle Mac-Bündel von `main` auf
der Pre-Release-Seite [`releases/tag/dev`](https://github.com/ajoe/System-Ping/releases/tag/dev) —
ohne Versionsnummer im Namen, bei jedem Push ersetzt, deshalb auch ohne Prüfsummen-Datei.

## Bauen

Der Quellcode baut sich mit [Cargo](https://doc.rust-lang.org/cargo/) und dem Rust-Toolchain des
Systems (`rustup`). Die ganzen Bau-Details — die X11-/Wayland-Pakete unter Linux, die Symbole der
Programmdateien pro System, der macOS-Bundle und die CI-Gates mit ihren Tests — stehen in der
[Entwicklungs-Doku](docs/DEVELOPMENT.md#bauen).

## Benutzen

Das Programm heißt `system-ping` (auf Windows `system-ping.exe`). Die Beispiele unten stehen in
Windows-Schreibweise; auf Linux und macOS einfach `./target/release/system-ping` dafür lesen.

```
system-ping.exe                       Fenster öffnen
system-ping.exe --help                Übersicht über alle Argumente (alias: -h)
system-ping.exe --lang <de|en>        Sprache der Oberfläche für diesen Start, ohne sie zu speichern
system-ping.exe --export-csv <datei>  gespeicherten Verlauf als CSV exportieren und beenden
system-ping.exe --screenshot <datei.png> [ansicht]  ein Bild der Oberfläche rendern, wie es die Prüfung anfordert (alias: --shot)
system-ping.exe --shot <png> [ansicht]   ein Bild der Oberfläche rendern (chart|stats|events|settings|edit)
system-ping.exe --theme <hell|dunkel>  Aussehen für diese Sitzung überschreiben
system-ping.exe --collect <sekunden>   Fenster kurz öffnen, messen, Zahlen ausgeben, beenden
```

`--help` antwortet in der Sprache des Starts: ohne `--lang` auf Deutsch, mit `--lang en` auf
Englisch. Das ist die vollständige Ausgabe des Programms selbst, nicht eine Abschrift:

```
System-Ping Open Source — Latenz-Monitor

Ohne Argumente öffnet sich das Fenster mit dem letzten Zustand (Ziele, Einstellungen,
Fenstergröße). Messwerte werden alle 8 s automatisch in den Zustandsordner geschrieben.

Argumente:
  --help, -h              diese Übersicht zeigen und beenden
  --lang <de|en>          Sprache der Oberfläche für diesen Start, ohne sie zu speichern
  --theme <light|dark>    Aussehen für diesen Start erzwingen, ohne es zu speichern
  --collect <sekunden>    im Fenster messen, berichten und beenden (Selbsttest)
  --export-csv [datei]    gespeicherte Messwerte als CSV schreiben und beenden
                          (ohne Dateiname: Standardordner, Zeitstempel im Namen)
  --shot <datei.png> [ansicht]
                          Bild der Oberfläche rechnen und beenden; Ansichten: chart,
                          events, stats, settings, edit, dazu ein Zeitfenster wie 24h

Umgebungsvariablen:
  SYSTEM_PING_STATE_DIR   Zustandsordner (Dateien, Protokoll, Standard-Export) erzwingen
  SYSTEM_PING_MAX_FRAMES  Bilderdurchlauf nach n Bildern abbrechen (nur für Testläufe)
```

Das Bild kann auch ein anderes Zeitfenster zeigen, ohne die gespeicherten Einstellungen
anzufassen: `--shot tagesbild.png 24h` (auch „12 h“, „30 min“, „90 s“). Ansicht und Fenster
stehen direkt nach der Datei, also `--shot bild.png stats 6h --theme dunkel`; ein Optionswort
wie `--theme` beendet die Ansichtsliste sonst — andernfalls landete das Bild auf dem Diagramm.

Das Fenster startet **von selbst** mit dem Messen — „▶ Alle starten“ ist ab dem ersten
Frame aktiv; „■ Alle stoppen“ (der einzelne Knopf pro Ziel oder die Leertaste) hält an.
`--collect` ist der Weg, die Messung ohne Blick auf den Bildschirm zu prüfen:

```
$ app\target\release\system-ping.exe --collect 10
collect: Gateway          192.168.178.1       samples=5 replies=5 last=1.0 ms
collect: DNS (Google)     8.8.8.8             samples=5 replies=5 last=13.0 ms
collect: DNS (Cloudflare) 1.1.1.1             samples=5 replies=5 last=10.0 ms
collect: 15 measurements in this time, 15 of them replies
```

Der Lauf speichert sein Ergebnis, also zeigt `--export-csv` direkt danach dieselben Werte.

Ziele werden über das Einstellungsfeld angelegt (Name + Host). Der Standard-Gateway wird
beim ersten Start aus der Routing-Tabelle des Systems geraten (`route print`/`ipconfig`,
`ip route show`, `route -n get default`). Ein **Klick** auf ein Ziel in der
linken Liste öffnet den Inline-Editor: Name, Adresse, Kategorie und ob gemessen wird. Enter
oder „✓ Speichern“ übernimmt, Escape oder „✗ Abbrechen“ verwirft. Der Editor zeigt außerdem
die Details des Ziels (Messwerte, ø, min/max, Verluste im sichtbaren Zeitfenster). Ein zweiter
Klick auf dasselbe Ziel lässt den Editor samt Eingabe stehen; schließen tun nur Abbrechen,
Escape, Speichern oder ein Klick auf eine andere Zeile — dabei wird vorher gespeichert.
**Entfernen** gibt es im Editor links oben („entfernen“), also am Ziel, an dem man gerade
arbeitet — nicht mehr oben rechts am markierten Eintrag.

Ein Ziel anzulegen geht oben in der Leiste — zwei Felder, Enter als Bestätigung. Das Löschen des
Verlaufs heißt jetzt **„Messwerte löschen“** bei den Daten und betrifft ausdrücklich alle Ziele.
Unter **„Info“** stehen Version und der Git-Commit, aus dem dieser Build gemacht wurde — bei einem
Fehlerbericht ist das die Frage, welches Programm genau gemeint ist.

Jedes Ziel bekommt automatisch eine eigene Linienfarbe aus einer Palette von acht Farben; im
Diagramm, in der Legende, in der Liste links und in den Sparklines ist es immer dieselbe. Der
Farb-Knopf im Editor stellt sie um: eine Farbe wählen oder mit „Auto“ die automatische wieder
übernehmen. Was man wählt, wird als Nummer der Palette gespeichert und überlebt einen Neustart;
ein Ziel, das per Hand gewählt ist, gibt seine Farbe für die automatischen frei. Sind mehr Ziele
als Farben da, werden die Farben wieder verwendet. Die kleine Scheibe vor dem Namen bleibt davon
unberührt — sie zeigt weiter den Zustand (grün/gelb/orange/rot).

**Reihenfolge selbst bestimmen:** eine Zeile der linken Liste fassen und halten (linksklick,
Maus gedrückt lassen), dann nach oben oder unten ziehen. Die Liste räumt dabei sofort unter dem
Zeiger um, die gezogene Zeile ist ausgegraut, und der Mauszeiger zeigt die greifende Hand; ein
Greifpunkt aus sechs Punkten am linken Rand markiert die Zeile. Loslassen entscheidet den end-
gültigen Platz — oberhalb der Mitte einer Zeile landet man vor ihr, darunter hinter ihr, und in
der Lücke zwischen zwei Zeilen direkt an dieser Grenze. Die Reihenfolge ist dieselbe, die im
Zustandsfile steht, also nach einem Neustart wieder da. Ein Ziel, dessen Editor offen ist, lässt
sich nicht ziehen: das Formular hat Vorrang, und ein Drop auf ihm wird absichtlich verworfen,
sonst würde ein Feld des Formulars getroffen. Ob eine Zeile Klick oder Zug ist, entscheidet dabei
egui selbst — die Hand darf beim Ziehen über sechs Punkte vom Ausgangspunkt abweichen, sonst war es
ein Klick. Wer zieht, öffnet dabei also keinen Editor, und wer beim Klicken leicht abrutscht,
verschiebt noch nichts. `app/tests/drag_order.rs` prüft beide Fälle mit je zwei verschiedenen Punk-
ten für Druck und Loslassen; einer der Tests (`a_drag_released_far_from_where_it_began_...`) ist
genau wegen des Abrutschens schon einmal durchgerutscht, weil dort beide Male derselbe Punkt ge-
nommen wurde.

## Sprache

Alle Texte der Oberfläche kommen aus einer einzigen Tabelle (`app/src/i18n.rs`) — der Aufbau der
Tabelle und was bewusst nicht übersetzt wird, steht in der
[Entwicklungs-Doku](docs/DEVELOPMENT.md#texte-eine-tabelle-zwei-sprachen).

## Schrift

Alle Texte folgen einer einzigen Regel: im hellen Aussehen **schwarz**, im dunklen **weiß**; nur
die Akzente und der markierte Text sind bewusst gefärbt. Wie die Regel in egui durchgesetzt wird
(`theme::apply`, die Icon-Schriften und die Monospace-Schrift Hack) und warum Symbole in den
Texten eine Eigenart haben, steht in der
[Entwicklungs-Doku](docs/DEVELOPMENT.md#schrift-immer-dasselbe-schwarz-bzw-weiß).

## Sehen, was man messen will

Ob ein Ziel im Diagramm, in der Legende, in der Ereignisliste und in der Statistik steht, wird an
einer Stelle entschieden: es muss den Textfilter oben passieren (er sucht in Name, Adresse **und**
Kategorie) und die Kategorie muss an sein.

* **Kategorien als Schalter.** In der zweiten Zeile der Kopfzeile hängt pro benutzter Kategorie
  ein Knopf („Gateway“, „LAN-Gerät“, „DNS“, …). Ausgeschaltet verbirgt er alle Ziele dieser
  Kategorie in allen Ansichten — gemessen wird weiter, es fehlt nur die Darstellung. Der Knopf
  „alle“ blendet alles wieder ein; die Wahl wird gespeichert.
* **Einzelne Ziele per Klick in der Legende.** Ein Klick auf den Namen eines Ziels in der Legende
  oben im Diagramm blendet genau dieses eine Ziel aus, ein zweiter holt es zurück. Ausgeblendete
  Ziele stehen weiterhin in der Legende — schwach geschrieben und mit einem hohlen Farbfleck statt
  einer vollen Scheibe —, sonst gäbe es kein Zurück; der Knopf „◉“ am rechten Rand derselben Zeile
  blendet dasselbe Ziel wieder ein. Sie fehlen in Diagramm, Statusliste und Statistik-Tabelle, und
  die Gesamtzeile rechnet sie nicht mit.
* **Nichts in der Auswahl** ist kein leerer Bildschirm: Das Diagramm sagt, woran es liegt (Textfilter,
  alle Ziele ausgeblendet, Kategorie aus), die Statistik-Tabelle schreibt „Kein Ziel in der Auswahl“.

## Im Diagramm blättern und zoomen

Neben „◀ zurück“/„vor ▶“ und den Sprungknöpfen zu Ausreißern (⚑) kann das Diagramm selbst bedient
werden:

* **Mausrad über dem Diagramm** zoomt in das Zeitfenster hinein bzw. wieder heraus, und zwar um die
  Stelle unter dem Zeiger herum. Das Ergebnis ist immer eine der Voreinstellungen aus der Liste
  oben (5 s bis 24 h), damit die Achse ein Name bleibt, den auch die ComboBox zeigen kann. Zoomen
  verlässt „Live“.
* **Doppelklick ins Diagramm** geht zurück an das Ende: Fenster wird auf „Live“ gesetzt.

## Wie das Diagramm malt: Linien oder Punkte

Rechts in der Kopfzeile des Diagramms sitzen zwei Knöpfe, **„Linien“** und **„Punkte“**. Sie
beantworten zwei verschiedene Fragen, deshalb gibt es beide:

* **Linien** (Standard) verbindet die Messwerte jedes Ziels zu einer Kurve. Sie zeigt, *wie sich*
  die Latenz entwickelt — ein langsamer Anstieg, ein Sprung nach einem Neustart.
* **Punkte** malt jeden Messwert als eigenen Punkt, und die Größe sagt, wie weit der Wert vom
  **Durchschnitt dieses Ziels** entfernt liegt — gemessen an der eigenen Streuung des Ziels. Werte
  dicht am Durchschnitt bleiben Pünktchen; sie sind einzeln nicht interessant, das sagt der
  Durchschnitt schon. Was weit draußen liegt, nach oben wie nach unten, wird größer gemalt und in
  der Farbe, die auch die Statistik als Ausreißer markiert.

Der Punkt dahinter: Das Problem an einer Verbindung sind die Ausreißer, und die sind selten. In
einer Kurve, die von den langweiligen Werten zwischen ihnen gemacht wird, verschwinden sie — als
Punkte in verschiedener Größe fallen sie von selbst auf. Ausgesucht wird dafür nach demselben
Wert, den auch die Messwerte-Tabelle und die orangen Ringe benutzen: mehr als drei
Standardabweichungen über dem Durchschnitt der eigenen Messreihe. Der Modus wird mit den übrigen
Einstellungen gesichert.

## Tastatur

Die Kürzel stehen auf den Ansichts-Knöpfen und sind in den Einstellungen unter „Tastatur“
aufgezählt. Sie greifen nur, wenn kein Eingabefeld aktiv ist und keine Modifikator-Taste gehalten
wird — sonst täten sie in einem Textfeld genau das Falsche.

| Taste | Wirkung |
| --- | --- |
| `1` `2` `3` `4` | Diagramm · Statusliste · Statistiken · Einstellungen |
| `Leertaste` | alle Ziele messen oder anhalten |
| `←` / `→` | im Zeitfenster zurück / vor blättern (ein Viertel des Fensters) |
| `Esc` | offenen Editor abbrechen, sonst zurück ins aktuelle Fenster („Live“) |
| `Enter` | neues Ziel hinzufügen, solange ein Adressfeld den Fokus hat |
| Mausrad | über dem Diagramm: Zeitfenster vergrößern / verkleinern |
| Doppelklick | auf eine Störungszeile: Diagramm springt zu dieser Zeit |

## Messen: Intervall und Zeitfenster

Der Abstand zwischen zwei Prüfungen ist keine freie Zahl, sondern eine Stufe aus
`0,25 · 0,5 · 1 · 2 · 5 · 10 s`. Oben in der Leiste sitzt die einzige Bedienung zur Laufzeit, in den
Einstellungen steht derselbe Wert als lesbare Zeile — zwei Regler für eine Sache waren bisher nur
eine Gelegenheit, sich zu widersprechen. Ein gespeicherter oder getippter Wert landet auf der
nächstliegenden Stufe.

Das Zeitfenster des Diagramms ist eine Voreinstellung (5 s bis 24 h), kein Schieberegler; der
Log-Slider ist aus der Kopfzeile ausgezogen und sitzt jetzt als Preset-Liste bis 24 h dort, wo er
hingehört.

Minimieren unterbricht das Messen nicht. Das Einstellen der Prüfungen und das Einsammeln ihrer
Ergebnisse passiert in `App::logic`, und `eframe` ruft diese Methode auch dann auf, wenn es das
Fenster gar nicht malt — also auch für ein minimiertes Fenster. Was in der Zeit ankommt, trägt die
Zeit der Programm-Uhr und füllt das Diagramm lückenlos, sobald das Fenster wieder im Bild ist; nur
das Malen selbst wartet auf das Fenster. `app/tests/minimised.rs` fährt die App genau so, wie ein
minimiertes Fenster gefahren wird — `logic` in einer Schleife, `ui` nie — und prüft, dass die Kurve
trotzdem durchgehend ist.

## Statistik-Tabelle

* **Sortieren** durch Klick auf eine Spaltenüberschrift (↑/↓ zeigen die Richtung). Der erste Klick
  sortiert absteigend — „die schlechtesten zuerst“ —, der zweite kehrt um. Sortiert wird nur die
  Reihenfolge der Liste: jedes Ziel behält seine Id und damit seine Farbe.
* **„Gesamt“-Zeile** zählt nur die Ziele zusammen, die gerade in der Auswahl sind (Textfilter,
  Kategorie-Schalter, ausgeblendete Ziele). Median und p95 kommen dabei aus **allen Antworten
  zusammen**, nicht als Mittelwert der Mediane — sonst steht in der Zeile eine Latenz, die kein
  einziges Ziel gemessen hat. Ein Ziel ohne Antwort zieht das Minimum nicht auf 0; ganz ohne
  Antwort heißt das Minimum „—“.
* Die Tabelle ist waagerecht scrollbar, wenn nicht alle Spalten in die Breite passen.

## Diagramm über 24 Stunden

Ab zwei Stunden werden die Achsen mit der Uhrzeit beschriftet, sonst mit Minuten und Sekunden.

Damit ein Tag kein Loch im Diagramm ist, wächst die Zahl der Messwerte, die ein Ziel behält,
automatisch mit dem Fenster: „Max. Messwerte je Ziel“ steht deshalb auf **auto** (0). Bei 24 h
und einer Sekunde Abstand sind das rund 260 000 Werte pro Ziel (rund 6 MiB); wer eine Zahl
einträgt, bekommt sie, alles unter 1 024 wird auf diese Untergrenze gehoben. Die Sparklines in der
linken Liste schneiden bei der p95-Grenze ihrer eigenen Serie ab (mindestens 40 ms), sonst zieht ein
einzelner Ausreißer jede andere Kurve zur Geraden.

## Ereignisliste

Jede Zeile trägt die Uhrzeit `[HH:MM:SS]` (dieselbe Rechnung wie im CSV-Export), oben steht die
Zeile „N von M“ — gemerkt wird nur, was ins Protokoll passt, gezählt wird alles. Der Schalter
**„nur Störungen“** blendet Wiederherstellungen und Meldungen aus; ein **Doppelklick** auf eine
Störungszeile springt mit dem Diagramm auf diesen Zeitpunkt. Im Diagramm ist die Liste als
Kompaktfassung unter der Kurve eingebettet, in der eigenen Ansicht füllt sie den ganzen Platz und
beginnt beim ältesten Eintrag.

## Statusleiste

Der Zähler „gesichert vor N s“ sagt, wann die Zustandsdatei zuletzt geschrieben wurde (Autosave
läuft alle 8 s); ein eigener „Speichern“-Knopf wäre ein dritter Weg für etwas, das ohnehin
automatisch passiert. `Laufzeit` rechnet ab einer Stunde in `H:MM:SS` um. Der Knopf **„CSV“**
exportiert sofort in den Zustandsordner und öffnet ihn, **„⌂ Daten“** in der Kopfzeile tut nichts
anderes als das Ordnerfenster zeigen.

In der Leiste teilen sich zwei Arten von Sätzen einen Platz: was ein Klick berichtet („3 → 1“
nach dem Umziehen, „Ziel gespeichert“, welcher Pfad ein Export schreibt) und was von selbst
meldet (eine Messung, ein Protokollfile, das nicht mehr schreibbar ist, ein Speichern, das nicht
durchging, die Autostart-Auskunft
aus der Registry). Was der Nutzer zuletzt getan hat, gewinnt — und zwar dauerhaft, nicht nur für
einen Frame. Die automatische Warnung wird dabei nicht weggeworfen: sie kommt wieder, sobald
nichts Neueres da ist, denn sie ist ja noch wahr; ein Protokollfile, das alle 30 s neu
ausprobiert werden darf, durfte eine Aktion nicht eine halbe Minute lang überdecken. Der Grund,
warum das überhaupt geregelt werden musste: solange nichts gemessen wurde, blieb die Leiste auf
ihrem alten Text stehen, und ein Klick ohne laufenden Betrieb sah aus wie gar keiner. Geprüft
wird das in `app/tests/fixes.rs`.

## Zustand und Dateien

Die Datei `system-ping-state.json` (Optionen, Verlauf, Fensterlage, Sprache) wird stückweise
gelesen und atomar geschrieben; wo der Zustandsordner pro System liegt und was der CSV-Export
schreibt, steht in der [Entwicklungs-Doku](docs/DEVELOPMENT.md#zustand-und-dateien).

## Was noch fehlt

Drei Felder sind in der Zustandsdatei gespeichert, aber bewusst ohne Knopf, weil dahinter nichts
steht: Ton bei Ausfall/Wiederherstellung, Symbol im Infobereich, minimiert starten. Die Werte bleiben
erhalten, falls eine der Funktionen später kommt.

## Bilder

`app/shots/` hält je einen aktuellen Bildschirm pro Sprache (Deutsch dunkel, Englisch hell),
erzeugt mit `--shot`; die Befehle dazu stehen in der
[Entwicklungs-Doku](docs/DEVELOPMENT.md#bilder).

## Ordner

Der Quellcode sitzt in der Crate `app/`, die Symbole in `assets/`, der Windows-Installer in
`installer/`, die GitHub-Actions-Dateien in `.github/workflows/`. Was jeder Ordner enthält,
steht in der [Entwicklungs-Doku](docs/DEVELOPMENT.md#ordner).
