# MZ-UTOPIA – Entwicklerdokumentation

**Autor:** Marcel Zimmer<br>
**Web:** [www.marcelzimmer.de](https://www.marcelzimmer.de)<br>
**X:** [@marcelzimmer](https://x.com/marcelzimmer)<br>
**GitHub:** [@marcelzimmer](https://github.com/marcelzimmer)<br>
**Version:** 1.0.1<br>
**Sprache:** Rust<br>
**Lizenz:** MIT<br>
**Original:** Rolf Jäger, LOCOMOTIVE BASIC 1.0, CPC 464, CPC Sonderheft 1/86

---

## Inhaltsverzeichnis

1. [Überblick](#überblick)
2. [Hintergrund](#hintergrund)
3. [Abhängigkeiten](#abhängigkeiten)
4. [Projektstruktur](#projektstruktur)
5. [Datenmodell](#datenmodell)
6. [Architektur und Programmfluss](#architektur-und-programmfluss)
7. [Spielmechanik](#spielmechanik)
8. [UI-Schicht](#ui-schicht)
9. [Schriftarten-Laden](#schriftarten-laden)
10. [Theme-System](#theme-system)
11. [Bewertungssystem](#bewertungssystem)
12. [Tastenkombinationen](#tastenkombinationen)
13. [Build und Installation](#build-und-installation)
14. [Lizenz](#lizenz)

---

## Überblick

MZ-UTOPIA ist ein plattformübergreifender Rust-Port des klassischen HAMURABI-Strategiespiels, ursprünglich veröffentlicht als LOCOMOTIVE BASIC-Listing im **CPC Sonderheft 1/86** (Seiten 22–24) von Rolf Jäger für den **Amstrad CPC 464**. Primäres Entwicklungs- und Zielsystem ist **Omarchy Linux** — eine Arch-Linux-Distribution — inklusive nativer Unterstützung des Omarchy-Farbschemas über das eingebaute `Omarchy`-Theme. Die Anwendung läuft selbstverständlich ebenso unter **anderen Linux-Distributionen, macOS und Windows**.

Der Spieler regiert 10 Jahre lang das Reich UTOPIA und trifft jährlich vier
wirtschaftliche Entscheidungen: Landverkauf, Landkauf, Saatfläche und
Nahrungsverteilung. Ziel ist es, die Bevölkerung wachsen zu lassen und den
Wohlstand des Reiches zu mehren. Der Berater HAMURABI steht dem Spieler
zur Seite und kommentiert dessen Entscheidungen.

Die Oberfläche wird mit **egui/eframe** gerendert. Die gesamte Anwendungslogik
befindet sich in einer einzigen Quelldatei: `src/main.rs`.

---

## Hintergrund

Das Original-BASIC-Programm stammt aus einer langen Tradition von
HAMURABI-Klonen, die auf das 1968er „The Sumerian Game" und David Ahls
„Hamurabi" (1973, BASIC Computer Games) zurückgehen. Die CPC-464-Version
von Rolf Jäger erweitert das Konzept um Epidemien, Schimmelbefall und ein
differenziertes Bewertungssystem am Ende der Regierungszeit.

Dieser Rust-Port überführt die originalen BASIC-Zeilennummern (10–1930) in
eine moderne GUI-Anwendung, wobei alle Formeln und Spielmechaniken 1:1
aus dem BASIC-Quellcode übernommen wurden. Die Kommentare im Rust-Code
referenzieren die entsprechenden BASIC-Zeilennummern.

---

## Abhängigkeiten

| Crate    | Version | Verwendungszweck                                     |
|----------|---------|------------------------------------------------------|
| `eframe` | 0.31    | Anwendungsrahmen und Ereignisschleife (egui-Backend) |
| `egui`   | -       | Immediate-Mode-GUI (Teil von eframe)                 |

Das App-Icon wird über `eframe::icon_data::from_png_bytes` geladen — ein
zusätzliches `image`-Crate ist nicht erforderlich. Zufallszahlen werden
über einen eigenen LCG-PRNG erzeugt (kein `rand`-Crate).

---

## Projektstruktur

```
mz-utopia/
├── src/
│   └── main.rs          – gesamte Anwendungslogik (Datenmodell, UI, Spiellogik)
├── assets/
│   ├── icon.svg         – App-Icon (Quelle)
│   ├── icon.png         – App-Icon 256x256 (in Binary eingebettet)
│   ├── icon.ico         – App-Icon für Windows-Binary
│   ├── icon.icns        – App-Icon für macOS-Bundle
│   ├── icon_macos.png   – App-Icon mit macOS-Padding (für Dock)
│   └── Info.plist       – macOS Bundle-Metadaten
├── .github/workflows/
│   └── release.yml      – CI/CD: Release-Builds für Linux, macOS, Windows
├── build.rs             – bettet icon.ico unter Windows in die .exe ein
├── install.sh           – Installations-Skript (Linux, legt .desktop-Datei an)
├── PKGBUILD             – Arch-Linux-Paketdefinition
├── Cargo.toml           – Paketdefinition und Abhängigkeiten
├── Cargo.lock           – reproduzierbare Builds
├── .gitignore
├── LICENSE              – MIT-Lizenz
└── README.md            – diese Datei
```

---

## Datenmodell

### `SpielStand` (Hauptzustand)

Zentrale Struct, die den veränderlichen Spielzustand zwischen den Jahren hält.
Die Felder entsprechen 1:1 den BASIC-Variablen (Zeile 180).

| Feld        | Typ   | BASIC-Variable | Bedeutung                              |
|-------------|-------|----------------|----------------------------------------|
| `jahr`      | `i32` | `jahr`         | Aktuelles Jahr (1–10)                  |
| `bev`       | `i32` | `bev`          | Bevölkerungsstand                      |
| `land`      | `i32` | `land`         | Landfläche in Hektar                   |
| `preis`     | `i32` | `preis`        | Landpreis in Scheffel/Hektar (20–30)   |
| `vorrat`    | `i32` | `vorrat`       | Kornvorrat in Scheffel                 |
| `erntebed`  | `f64` | `erntebed`     | Erntebedingungen (Index)               |
| `ernte`     | `i32` | `ernte`        | Ernteertrag des Jahres in Scheffel     |
| `diff`      | `i32` | `diff`         | Bevölkerungszu-/-abnahme               |
| `epidemie`  | `i32` | `epedemie`     | Flag: 0=keine, 1=Hunger, 2=Wohlstand  |

**Startwerte:** `jahr=0, bev=100, land=1000, preis=25, vorrat=3000, erntebed=1.0, ernte=2000`

### `JahresRapport`

Snapshot eines Jahres: Zustand zu Beginn des Jahres (vor Spieler-Eingaben).
Eingaben werden nachträglich eingetragen, sobald der Spieler bestätigt.

| Feld             | Typ   | Bedeutung                                |
|------------------|-------|------------------------------------------|
| `jahr`           | `i32` | Jahresnummer                             |
| `diff`           | `i32` | Bevölkerungsänderung                     |
| `bev`            | `i32` | Bevölkerung bei Jahresbeginn             |
| `land`           | `i32` | Landfläche bei Jahresbeginn              |
| `erntebed`       | `f64` | Erntebedingungen                         |
| `ernte`          | `i32` | Ernteertrag                              |
| `vorrat`         | `i32` | Kornvorrat bei Jahresbeginn              |
| `preis`          | `i32` | Aktueller Landpreis                      |
| `landverkauf`    | `i32` | Eingabe: verkaufte Hektar                |
| `landkauf`       | `i32` | Eingabe: gekaufte Hektar                 |
| `saatflaeche`    | `i32` | Eingabe: bestellte Hektar                |
| `nahrung`        | `i32` | Eingabe: verteilte Nahrung               |
| `eingaben_fertig`| `bool`| Wurden Eingaben bestätigt?               |

### `SpielPhase`

```rust
enum SpielPhase {
    Intro,       // Begrüßungsbildschirm (2 Seiten)
    Rapport,     // Jahresrapport mit Eingabefeldern
    Auswertung,  // Bewertung nach 10 Jahren
    GameOver,    // Bevölkerung ausgestorben
}
```

### `UtopiaApp`

Hauptstruct, die `eframe::App` implementiert. Enthält den `SpielStand`,
die `Historie` aller Jahresrapporte, Eingabefelder, Theme-Einstellungen
und den Ereignis-Log.

---

## Architektur und Programmfluss

MZ-UTOPIA folgt dem **Immediate-Mode-GUI-Muster** von egui:

```
┌──────────────────────────────────────────────┐
│  eframe-Ereignisschleife                     │
│  (läuft bei Ereignis / 1 Hz Repaint)         │
│                                              │
│  UtopiaApp::update()                         │
│  ┌────────────────────────────────────────┐  │
│  │ 1. Tastenkombinationen prüfen          │  │
│  │ 2. Theme anwenden (Visuals setzen)     │  │
│  │ 3. UI rendern (je nach SpielPhase)     │  │
│  │ 4. CRT-Scanlines zeichnen (CPC Grün)  │  │
│  └────────────────────────────────────────┘  │
└──────────────────────────────────────────────┘
         │ Spieler-Eingabe (Enter / Klick)
         ▼
   feld_bestaetigen()
   ┌────────────────────────────────────────┐
   │ Feld 0: Landverkauf validieren         │
   │ Feld 1: Landkauf validieren            │
   │ Feld 2: Saatfläche validieren          │
   │ Feld 3: Nahrung validieren             │
   │         → Jahr auswerten               │
   │         → Wetter, Ernte, Epidemien     │
   │         → Bevölkerungsentwicklung      │
   │         → Nächstes Jahr vorbereiten    │
   └────────────────────────────────────────┘
```

### Eingabevalidierung

Jedes Eingabefeld wird einzeln mit Enter bestätigt. Bei ungültigen Werten
erscheint eine HAMURABI-Fehlermeldung, die automatisch verschwindet sobald
der Spieler den Wert korrigiert. Erst nach erfolgreicher Validierung wird
das nächste Feld freigeschaltet.

### Ereignis-System

Spielereignisse (Seuchen, Schimmel, Diebstahl) werden als farbige
Meldungen im Ereignis-Log gespeichert. Die Meldungen bleiben während der
Eingabephase des nächsten Jahres sichtbar und werden dann automatisch
gelöscht, um Verwechslungen zu vermeiden.

---

## Spielmechanik

### Jährliche Entscheidungen

| Eingabe      | Validierung                                           | BASIC-Zeilen |
|--------------|-------------------------------------------------------|--------------|
| Landverkauf  | ≤ vorhandenes Land                                    | 550–600      |
| Landkauf     | Kaufpreis ≤ Vorrat (nach Verkauf)                     | 620–660      |
| Saatfläche   | ≤ Land, ≤ Vorrat, ≤ Bevölkerung × 10                 | 680–730      |
| Nahrung      | ≤ Vorrat (nach Saat); Minimum 70% oder Klauen        | 750–810      |

### Berechnung der Jahresergebnisse (BASIC-Zeilen 810–1090)

```
Wetter         = Zufallszahl (0.8 – 1.2, auf 0.1 gerundet)
Ernteindex     = Nahrung / (Bevölkerung × 10)
  → < 0.7     : Hungerseuche (Epidemie=1), Ernteindex=0.7
  → > 1.3     : Wohlstandsseuche (Epidemie=2), Ernteindex=0.7
Erntebed       = (Ernteindex + Wetter) / 2
Neuer Preis    = Zufallszahl (20 – 30)
Ernte          = Saatfläche × Erntebed × 3
```

### Bevölkerungsentwicklung

| Bedingung    | Formel                                    | Vorrat-Effekt |
|--------------|-------------------------------------------|---------------|
| Epidemie = 1 | `diff = ROUND(bev × -0.5)`              | `× 0.6`       |
| Epidemie = 2 | `diff = ROUND(bev × -0.3)`              | `× 0.6`       |
| Keine        | `diff = ROUND((bev × erntebed - bev) / 2)` | -           |

### Schimmelbefall

Nach der Ernte wird geprüft: Wenn `vorrat > (land / 10) × bev` und keine
Epidemie vorliegt, wird der Vorrat um 20% reduziert (BASIC-Zeile 1060).

### Zufallszahlengenerator

Ein einfacher LCG-PRNG (Linear Congruential Generator) ohne externe
Abhängigkeiten. Seed wird aus der Systemzeit erzeugt:

```rust
fn rng_next(&mut self) -> f64 {
    self.rng_state = self.rng_state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((self.rng_state >> 33) as f64) / (u32::MAX as f64)
}
```

---

## UI-Schicht

### Aufbau der Oberfläche (Rapport-Phase)

```
┌─────────────────────────────────────────────────────────┐
│  M Z U T O P I A                                 [☰]  │
│  Jahresrapport                                          │
│                                                         │
│  Rapport-Tabelle (bis zu 10 Spalten):                   │
│  ┌──────────────┬───────┬───────┬───────┬─────────┐     │
│  │              │ Jahr 1│ Jahr 2│ Jahr 3│  ...    │     │
│  ├──────────────┼───────┼───────┼───────┼─────────┤     │
│  │ Bev.wachstum │    0  │   -5  │   12  │  ...    │     │
│  │ ges. Bev.    │  100  │   95  │  107  │  ...    │     │
│  │ Landfläche   │ 1000  │  980  │ 1020  │  ...    │     │
│  │ Ernteertrag %│  1.0  │  0.9  │  1.1  │  ...    │     │
│  │ Ernte        │ 2000  │ 1800  │ 2400  │  ...    │     │
│  │ Vorrat       │ 3000  │ 2500  │ 3200  │  ...    │     │
│  │ Landpreis    │ 25.0  │ 22.0  │ 28.0  │  ...    │     │
│  ├──────────────┼───────┼───────┼───────┼─────────┤     │
│  │ Landverkauf  │   20  │    0  │  [__] │         │     │
│  │ Landkauf     │    0  │   40  │       │         │     │
│  │ Saatfläche   │  500  │  600  │       │         │     │
│  │ Nahrung      │  800  │  900  │       │         │     │
│  └──────────────┴───────┴───────┴───────┴─────────┘     │
│                                                         │
│  HAMURABI: 'Es ist zu viel Korn verdorben ...'          │
└─────────────────────────────────────────────────────────┘
```

### Intro (2 Seiten)

Begrüßungstext von HAMURABI mit Spielerklärung. Navigation per
**Enter-Taste** oder Button-Klick.

### Rapport

Scrollbare Tabelle mit Historie aller bisherigen Jahre. Das aktuelle
Jahr zeigt Eingabefelder, die sequentiell freigeschaltet werden.
Abgeschlossene Jahre zeigen die bestätigten Werte.

### Auswertung / Game Over

Bewertung nach 10 Jahren bzw. vorzeitiges Spielende. Navigation
per Tastatur: **N** = Nochmal spielen, **B** = Beenden.

---

## Schriftarten-Laden

egui benötigt für fetten Text eine separate Font-Family „Bold".
Die Anwendung liest Systemschriften zur Laufzeit – es werden keine
Schriften eingebettet.

**Windows:** Arial, Segoe UI, Calibri, Tahoma (`C:\Windows\Fonts\`)

**macOS:** Arial, Verdana, Georgia, Trebuchet MS (`/System/Library/Fonts/Supplemental/`)

**Linux:** Liberation Sans, Noto Sans, DejaVu Sans (Fallback)

Wird keine Schrift gefunden, verwendet egui seine eingebettete
Fallback-Schrift (ohne fette Variante).

---

## Theme-System

Sechs Themes, umschaltbar mit `Ctrl+T`:

| Theme        | Hintergrund              | Schrift              | Besonderheit                       |
|--------------|--------------------------|----------------------|------------------------------------|
| `Hell`       | egui Standard (hell)     | Standard             | -                                  |
| `Dunkel`     | Reines Schwarz           | Weiß                 | -                                  |
| `CPC Grün`   | Dunkelgrün (`#001800`)   | Phosphorgrün (`#33FF33`) | CRT-Scanlines, GT65-Grünmonitor |
| `CPC Rot`    | Dunkelrot (`#180000`)    | Rot (`#FF3333`)      | CPC 464 Rotmonitor                 |
| `CPC Farbe`  | Blau (`#000080`)         | Gelb (`#FFFF00`)     | CTM644-Farbmonitor Boot-Screen     |
| `Omarchy`    | Aus `colors.toml`        | Aus `colors.toml`    | Nur wenn Konfiguration vorhanden   |

### CPC Grün – CRT-Scanlines

Im Grünmonitor-Theme werden nach dem UI-Rendering halbtransparente
schwarze Streifen (2px dunkel, 2px hell) als Foreground-Layer über den
gesamten Bildschirm gelegt. Dies simuliert den Zeileneffekt eines
CRT-Monitors des Amstrad GT65.

### CPC Farbe

Nachbildung des CTM644-Farbmonitors beim CPC-464-Boot: Blauer
Hintergrund mit gelber Schrift. Alle UI-Elemente (Rahmen, Buttons,
Meldungen) werden in der Theme-Farbe dargestellt.

### Omarchy-Integration

Die Funktion `omarchy_farben_laden` liest TOML-Zeilen der Form
`key = "#rrggbb"` aus `~/.config/omarchy/current/theme/colors.toml` ein.

| TOML-Schlüssel         | Verwendung in der App                            |
|------------------------|--------------------------------------------------|
| `background`           | Fenster- und Widget-Hintergrund                  |
| `foreground`           | Labels, Meldungen, Eingabetext                   |
| `accent`               | Buttons, Selektion, Hyperlinks, Hover-Tönung     |
| `selection_background` | Hintergrund für Textauswahl [Fallback: accent]   |
| `selection_foreground` | Textfarbe für Textauswahl                        |

Trennlinien und Hover-Flächen werden aus einem WCAG-konformen Blend zwischen `foreground` und `background` abgeleitet. Der Basis-Modus [hell/dunkel] folgt automatisch der Luminanz des Hintergrunds.

Damit sieht die App bei jedem aktuellen und zukünftigen Omarchy-Theme sauber aus, ohne dass pro Theme eine eigene Farbdatei nötig ist.

Das Omarchy-Theme wird nur angeboten, wenn die Konfigurationsdatei
gefunden wurde.

---

## Bewertungssystem

Nach 10 Jahren Regierung wird der Spieler in drei Kategorien bewertet
(BASIC-Zeilen 1380–1930):

### Note 1 – Bevölkerungsentwicklung

| Bevölkerung | Note |
|-------------|------|
| > 120       | 1    |
| > 105       | 2    |
| > 95        | 3    |
| > 75        | 4    |
| ≤ 75        | 5    |

### Note 2 – Bevölkerungsdichte (Land pro Kopf)

| Land/Bevölkerung | Note |
|-------------------|------|
| > 12              | 1    |
| > 10              | 2    |
| > 9               | 3    |
| > 8               | 4    |
| ≤ 8               | 5    |

### Note 3 – Gesamtbewertung

```
note3 = ROUND((note1 + note1 + note2) / 3), maximal 5
```

Die Bevölkerungsentwicklung wird doppelt gewichtet. Jeder Note ist ein
HAMURABI-Bewertungstext zugeordnet, von Lob (Note 1) bis Absetzung (Note 5).

---

## Tastenkombinationen

| Taste / Kombination | Phase      | Aktion                        |
|----------------------|------------|-------------------------------|
| `Enter`              | Intro      | Weiter / Spiel starten        |
| `Enter`              | Rapport    | Eingabefeld bestätigen        |
| `N`                  | Auswertung | Nochmal spielen               |
| `B`                  | Auswertung | Beenden                       |
| `N`                  | Game Over  | Nochmal spielen               |
| `B`                  | Game Over  | Beenden                       |
| `Ctrl+N`             | Überall    | Neues Spiel                   |
| `Ctrl+T`             | Überall    | Theme wechseln                |
| `Ctrl+H`             | Überall    | Hilfe-Website öffnen          |
| `Ctrl+I`             | Überall    | Über-Dialog öffnen            |
| `Ctrl+W`             | Überall    | Beenden                       |

---

## Build und Installation

### Voraussetzungen

- Rust (stable, Edition 2021)
- **Linux (Arch/Omarchy):** Alles außer Rust ist auf Omarchy Linux bereits vorhanden. Für Minimal-Arch-Installationen: `base-devel`, `pkg-config`, `gtk3`, `openssl`, `libxkbcommon`.
- **Linux (Debian/Ubuntu):** `pkg-config`, `libssl-dev`, `libgtk-3-dev`, `libxcb-render0-dev`, `libxcb-shape0-dev`, `libxcb-xfixes0-dev`, `libxkbcommon-dev`.
- Für alle Linux-Distributionen zusätzlich: eine Systemschrift (Liberation Sans, Noto Sans oder DejaVu Sans).
- **Windows:** [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) mit der Komponente „Desktop development with C++" (enthält MSVC-Compiler und Windows SDK)
- **macOS:** macOS 26 oder neuer, Xcode Command Line Tools (`xcode-select --install`)

### Debug-Build

**Linux / macOS:**
```bash
cargo build
./target/debug/mz-utopia
```

**Windows:**
```cmd
cargo build
target\debug\mz-utopia.exe
```

### Release-Build

**Linux / macOS:**
```bash
cargo build --release
./target/release/mz-utopia
```

**Windows:**
```cmd
cargo build --release
target\release\mz-utopia.exe
```

Das Release-Profil ist auf minimale Binärgröße optimiert:
`opt-level="z"`, LTO, `codegen-units=1`, `strip=true`.

### macOS – .app-Bundle erstellen

Das `.app`-Bundle wird automatisch vom CI-Workflow `.github/workflows/release.yml`
beim Tag-Release erzeugt (Ziel: `aarch64-apple-darwin`). Der Workflow erstellt
`MZ-UTOPIA.app` mit Binary, `Info.plist` und `icon.icns` und hängt sie als
`mz-utopia-macos-aarch64.zip` an das GitHub-Release an.

Lokaler Bundle-Aufbau (falls manuell benötigt):

```bash
cargo build --release --target aarch64-apple-darwin
mkdir -p MZ-UTOPIA.app/Contents/{MacOS,Resources}
cp target/aarch64-apple-darwin/release/mz-utopia MZ-UTOPIA.app/Contents/MacOS/MZ-UTOPIA
cp assets/Info.plist MZ-UTOPIA.app/Contents/
cp assets/icon.icns MZ-UTOPIA.app/Contents/Resources/
open MZ-UTOPIA.app
```

### macOS – Gatekeeper-Hinweis

Da die App nicht mit einem Apple-Entwicklerzertifikat signiert ist, blockiert macOS
beim ersten Start die Ausführung. So lässt sich die App trotzdem starten:

```bash
xattr -cr /pfad/zu/MZ-UTOPIA.app
```

### Linux-Installation (Benutzerlokal)

```bash
chmod +x install.sh
./install.sh
```

Das Skript baut die Release-Binary und installiert sie nach
`~/.local/bin/mz-utopia`. Zusätzlich wird das App-Icon nach
`~/.local/share/icons/hicolor/256x256/apps/` kopiert und eine
`.desktop`-Datei unter `~/.local/share/applications/` erstellt,
sodass MZ-UTOPIA im Anwendungsstarter erscheint.

---

## Lizenz

### MIT-Lizenz – Nutzung, Rechte und Pflichten

MZ-UTOPIA steht unter der **MIT-Lizenz**. Der vollständige Lizenztext befindet sich in der Datei `LICENSE`.

**Was die MIT-Lizenz erlaubt:**

- **Nutzung** – Die Software darf frei genutzt werden, auch **kommerziell**.
- **Modifikation** – Der Quellcode darf verändert und angepasst werden.
- **Weitergabe** – Die Software darf weitergegeben und weiterverteilt werden, auch in veränderter Form.

**Was ausdrücklich ausgeschlossen ist:**

- **Haftung ist ausgeschlossen.** Der Autor haftet nicht für Schäden, Datenverlust, Fehlfunktionen oder sonstige Folgen, die durch die Nutzung dieser Software entstehen – weder direkt noch indirekt.
- **Keine Gewährleistung.** Die Software wird **„wie sie ist"** bereitgestellt, ohne jegliche Garantie auf Funktionsfähigkeit, Eignung für einen bestimmten Zweck oder Fehlerfreiheit.
- **Keine Support-Pflicht.** Es besteht keinerlei Verpflichtung, Fehler zu beheben, Fragen zu beantworten, Updates bereitzustellen oder irgendeine Form von Wartung oder Support zu leisten.

**Pflichten bei der Nutzung:**

- **Eigenverantwortliche Code-Prüfung:** Wer diese Software in einem produktiven Umfeld einsetzt, ist **selbst dafür verantwortlich**, den Quellcode zu lesen, zu verstehen, zu prüfen und ggf. anzupassen. Eine Nutzung ohne vorherige Prüfung erfolgt auf eigenes Risiko.

---

*Diese README wurde am 17.04.2026 erstellt und zuletzt am 22.04.2026 aktualisiert [Version 1.0.1].*
