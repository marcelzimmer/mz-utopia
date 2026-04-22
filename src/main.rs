#![cfg_attr(windows, windows_subsystem = "windows")]
use eframe::egui;
use std::collections::HashMap;

// ── Hilfsfunktionen (aus mzprotokoll) ──────────────────────────────────────

/// Öffnet eine URL im Standard-Webbrowser (Windows, macOS und Linux).
fn url_oeffnen(url: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("cmd").args(["/c", "start", "", url]).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn fette_schrift(groesse: f32) -> egui::FontId {
    egui::FontId::new(groesse, egui::FontFamily::Name("Bold".into()))
}

fn hex_farbe_parsen(hex: &str) -> Option<egui::Color32> {
    let hex = hex.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(egui::Color32::from_rgb(r, g, b))
}

fn omarchy_farben_laden() -> Option<HashMap<String, egui::Color32>> {
    let home = std::env::var("HOME").ok()?;
    let path = format!("{}/.config/omarchy/current/theme/colors.toml", home);
    let content = std::fs::read_to_string(&path).ok()?;
    let mut colors = HashMap::new();
    for line in content.lines() {
        let line = line.trim();
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim().to_string();
            let value = value.trim().trim_matches('"');
            if let Some(color) = hex_farbe_parsen(value) {
                colors.insert(key, color);
            }
        }
    }
    Some(colors)
}

// sRGB-Kanal [0..=255] → linearer Wert [0..=1]
fn srgb_zu_linear(kanal: u8) -> f32 {
    let x = kanal as f32 / 255.0;
    if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}

// Linearer Wert [0..=1] → sRGB-Kanal [0..=255]
fn linear_zu_srgb(x: f32) -> u8 {
    let v = if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// WCAG-konforme relative Luminanz [0..=1].
fn luminanz(c: egui::Color32) -> f32 {
    let [r, g, b, _] = c.to_array();
    0.2126 * srgb_zu_linear(r) + 0.7152 * srgb_zu_linear(g) + 0.0722 * srgb_zu_linear(b)
}

/// Linearer Farbmix im sRGB-linearen Raum. t=0 → a, t=1 → b.
fn mischen(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let [ar, ag, ab, _] = a.to_array();
    let [br, bg, bb, _] = b.to_array();
    let t = t.clamp(0.0, 1.0);
    let kanal = |x: u8, y: u8| {
        linear_zu_srgb(srgb_zu_linear(x) * (1.0 - t) + srgb_zu_linear(y) * t)
    };
    egui::Color32::from_rgb(kanal(ar, br), kanal(ag, bg), kanal(ab, bb))
}

/// true, wenn die Farbe eher hell wirkt [Luminanz > 0.5].
fn ist_hell(c: egui::Color32) -> bool {
    luminanz(c) > 0.5
}

// ── Theme ──────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Hell,
    Dunkel,
    CPCgruen,
    CPCrot,
    CPCblaugelb,
    Omarchy,
}

impl Theme {
    fn next(self, has_omarchy: bool) -> Self {
        match self {
            Theme::Omarchy     => Theme::CPCgruen,
            Theme::CPCgruen    => Theme::CPCrot,
            Theme::CPCrot      => Theme::CPCblaugelb,
            Theme::CPCblaugelb => Theme::Hell,
            Theme::Hell        => Theme::Dunkel,
            Theme::Dunkel      => if has_omarchy { Theme::Omarchy } else { Theme::CPCgruen },
        }
    }
}

// ── HAMURABI-Texte (Original aus BASIC Zeilen 40-140) ──────────────────────

const TEXT1: &str = "HAMURABI: 'Bedenkt, Ihr koennt nicht mehr Land verkaufen als Ihr habt.'";
const TEXT2: &str = "HAMURABI: 'Bedenkt, Ihr koennt so viel Land nicht bezahlen.'";
const TEXT3: &str = "HAMURABI: 'Bedenkt, Ihr habt nicht genug Vorraete um so viel Land bestellen zu lassen.'";
const TEXT4: &str = "HAMURABI: 'Bedenkt, Eure Bevoelkerung kann so viel Land nicht bestellen.'";
const TEXT5: &str = "HAMURABI: 'Bedenkt, so viel Land habt Ihr gar nicht.'";
const TEXT6: &str = "HAMURABI: 'Bedenkt, Eure Vorraete sind nicht mehr so hoch!'";
const TEXT7: &str = "HAMURABI: 'Oh, Schreck. In Hungergebieten ist eine Seuche ausgebrochen, die viele Menschenleben fordert. Weil die Hungernden die Vorratskammern vernachlaessigt haben, ist viel Korn verdorben.'";
const TEXT8: &str = "HAMURABI: 'Oh, Schreck. Wegen zu vielem Wohlstandsmuell ist eine Epedemie ausgebrochen, die viele Menschenleben fordert. Aus den unbewachten Vorratskammern ist dann noch sehr viel Korn gestohlen worden.'";
const TEXT9: &str = "HAMURABI: 'Ihr seid ein Unmensch. Ihr habt nicht mehr genuegend Vorrat um die Bevoelkerung am Leben zu erhalten. EURE ZEIT ALS REGIERENDER IST UM!!!'";
const TEXT10: &str = "HAMURABI: 'Ihr habt der Bevoelkerung nicht genug zu essen gegeben. Die Staerksten haben sich aus Eurem Vorrat etwas Korn geholt, gerade so viel, dass es zum Leben reicht.'";
const TEXT11: &str = "HAMURABI: 'Ihr seid ein grausamer Moerder. Unter Eurem Regime ist die gesamte Bevoelkerung umgekommen. EURE ZEIT ALS REGIERENDER IST VORBEI!'";
const TEXT_SCHIMMEL: &str = "HAMURABI: 'Es ist zu viel Korn verdorben (Schimmel). Der Vorrat wurde reduziert.'";

// ── Bewertungstexte (BASIC Zeilen 1640-1930) ──────────────────────────────

const BEW_BEV: [&str; 5] = [
    "HAMURABI: 'Nach 10 Jahren Regierung koennt Ihr ein im Durchschnitt sehr gutes Bevoelkerungswachstum vorweisen.'",
    "HAMURABI: 'Ihr habt waehrend Eurer Regierungszeit im Durchschnitt ein erfreuliches Bevoelkerungswachstum erreicht.'",
    "HAMURABI: 'Ihr habt in den 10 Jahren Eurer Regierung die Bevoelkerungszahl im Durchschnitt halten koennen.'",
    "HAMURABI: 'Bei der Bevoelkerungsentwicklung habt Ihr keine sehr glueckliche Hand gehabt. Ihr habt jetzt weniger Untertanen als vor 10 Jahren.'",
    "HAMURABI: 'Wegen Eurer miserablen Politik ist die Bevoelkerung stark geschrumpft. Dies ist kein Glanzpunkt in eurem Leben!'",
];

const BEW_LAND: [&str; 5] = [
    "HAMURABI: 'Die Bevoelkerungsdichte hat im Durchschnitt Eurer Regierungszeit erfreulich abgenommen.'",
    "HAMURABI: 'Ihr habt die Bevoelkerungsdichte waehrend der 10 Jahre auf einen guten Wert verringern koennen.'",
    "HAMURABI: 'Ihr habt waehrend Eurer Regierungszeit die Bevoelkerungsdichte praktisch nicht aendern koennen.'",
    "HAMURABI: 'Nach 10 Jahren Regierung habt Ihr nun eine hoehere Bevoelkerungsdichte als zu Euerm Amtantritt.'",
    "HAMURABI: 'Durch Eure Politik ist die Bevoelkerungsdichte erheblich gestiegen. Das ist kein Ruhmesblatt fuer Euch.'",
];

const BEW_GES: [&str; 5] = [
    "HAMURABI: 'Ihr seid zu beglueckwuenschen! Um diesen Erfolg wuerden Euch Bismark und Adenauer beneiden. Mit dieser Referenz koenntet Ihr jedes Land der Erde regieren.'",
    "HAMURABI: 'Ihr koennt auf das gute Ergebnis Eurer Politik stolz sein! Ihr seid als Regierender gerne gesehen.'",
    "HAMURABI: 'Ihr habt Euch wacker geschlagen, Euch zwar keine Lorbeeren verdient, aber auch kein uebermaessig schlechtes Ergebnis erzielt.'",
    "HAMURABI: 'Ihr solltet lieber die Finger von Dingen lassen, die Ihr nicht versteht. Das Ergebnis Eurer Regierung laesst Euch als unfaehiger Regent erscheinen.'",
    "HAMURABI: 'Ihr seid abgesetzt und verbannt. Nur wenigen Getreuen habt Ihr zu Verdanken, dass Ihr dem Volkaufstand entkommen seid. Lasst Euch in UTOPIA besser nicht mehr blicken.'",
];

// ── Spielzustand ───────────────────────────────────────────────────────────

#[derive(Clone, PartialEq)]
enum SpielPhase {
    Intro,
    Rapport,
    Auswertung,
    GameOver,
}

/// Snapshot eines Jahres: Zustand zu BEGINN des Jahres (vor Spieler-Eingaben).
/// Eingaben werden nachtraeglich eingetragen.
#[derive(Clone)]
struct JahresRapport {
    // Anzeige-Werte (Zustand bei Jahresbeginn, BASIC Zeilen 400-480)
    jahr: i32,
    diff: i32,
    bev: i32,
    land: i32,
    erntebed: f64,
    ernte: i32,
    vorrat: i32,
    preis: i32,
    // Spieler-Eingaben (ausgefuellt nach Bestaetigung)
    landverkauf: i32,
    landkauf: i32,
    saatflaeche: i32,
    nahrung: i32,
    eingaben_fertig: bool,
}

struct SpielStand {
    // Wird WAEHREND der Verarbeitung modifiziert.
    // Zwischen den Jahren = Zustand nach Vorjahres-Verarbeitung = Anzeige fuer neues Jahr.
    jahr: i32,
    bev: i32,
    land: i32,
    preis: i32,
    vorrat: i32,
    erntebed: f64,
    ernte: i32,
    diff: i32,
    epidemie: i32,
}

impl Default for SpielStand {
    fn default() -> Self {
        // BASIC Zeile 180: jahr=0, bev=100, land=1000, preis=25, vorrat=3000, erntebed=1, ernte=2000
        Self {
            jahr: 0,
            bev: 100,
            land: 1000,
            preis: 25,
            vorrat: 3000,
            erntebed: 1.0,
            ernte: 2000,
            diff: 0,
            epidemie: 0,
        }
    }
}

struct UtopiaApp {
    phase: SpielPhase,
    stand: SpielStand,
    rng_state: u64,

    /// Jahres-Rapporte: Index 0 = Jahr 1 (Startzustand), wird VOR Eingaben gespeichert
    historie: Vec<JahresRapport>,

    eingabe_landverkauf: String,
    eingabe_landkauf: String,
    eingabe_saatflaeche: String,
    eingabe_nahrung: String,

    aktives_feld: u8,
    fokus_anfordern: bool,

    /// Persistenter Ereignis-Log (Seuchen, Diebstahl, Schimmel etc.) - bleibt ueber Jahre bestehen
    ereignisse: Vec<(String, egui::Color32)>,
    /// Temporaerer Validierungsfehler fuer das aktuelle Feld
    fehler: Option<(String, egui::Color32)>,

    theme: Theme,
    has_omarchy: bool,
    label_color: Option<egui::Color32>,
    input_text_color: Option<egui::Color32>,

    intro_seite: u8,
    show_quit_dialog: bool,
    show_about_dialog: bool,
}

impl UtopiaApp {
    fn new(ctx: &egui::Context) -> Self {
        // Systemschriften laden
        {
            #[cfg(windows)]
            let schrift_paare = [
                ("C:\\Windows\\Fonts\\arial.ttf",   "C:\\Windows\\Fonts\\arialbd.ttf"),
                ("C:\\Windows\\Fonts\\segoeui.ttf", "C:\\Windows\\Fonts\\segoeuib.ttf"),
                ("C:\\Windows\\Fonts\\calibri.ttf", "C:\\Windows\\Fonts\\calibrib.ttf"),
                ("C:\\Windows\\Fonts\\tahoma.ttf",  "C:\\Windows\\Fonts\\tahomabd.ttf"),
            ];
            #[cfg(target_os = "macos")]
            let schrift_paare = [
                ("/System/Library/Fonts/Supplemental/Arial.ttf",        "/System/Library/Fonts/Supplemental/Arial Bold.ttf"),
                ("/System/Library/Fonts/Supplemental/Verdana.ttf",      "/System/Library/Fonts/Supplemental/Verdana Bold.ttf"),
                ("/System/Library/Fonts/Supplemental/Georgia.ttf",      "/System/Library/Fonts/Supplemental/Georgia Bold.ttf"),
                ("/System/Library/Fonts/Supplemental/Trebuchet MS.ttf", "/System/Library/Fonts/Supplemental/Trebuchet MS Bold.ttf"),
            ];
            #[cfg(target_os = "linux")]
            let schrift_paare = [
                ("/usr/share/fonts/liberation/LiberationSans-Regular.ttf",          "/usr/share/fonts/liberation/LiberationSans-Bold.ttf"),
                ("/usr/share/fonts/TTF/LiberationSans-Regular.ttf",                 "/usr/share/fonts/TTF/LiberationSans-Bold.ttf"),
                ("/usr/share/fonts/noto/NotoSans-Regular.ttf",                      "/usr/share/fonts/noto/NotoSans-Bold.ttf"),
                ("/usr/share/fonts/TTF/NotoSans-Regular.ttf",                       "/usr/share/fonts/TTF/NotoSans-Bold.ttf"),
                ("/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf", "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf"),
                ("/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",             "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf"),
                ("/usr/share/fonts/TTF/DejaVuSans.ttf",                             "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf"),
                ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",                 "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"),
            ];
            for (regulaer_pfad, fett_pfad) in schrift_paare {
                if let (Ok(regulaer_daten), Ok(fett_daten)) =
                    (std::fs::read(regulaer_pfad), std::fs::read(fett_pfad))
                {
                    let mut schriften = egui::FontDefinitions::default();
                    schriften.font_data.insert(
                        "regular".to_owned(),
                        egui::FontData::from_owned(regulaer_daten).into(),
                    );
                    schriften.font_data.insert(
                        "bold".to_owned(),
                        egui::FontData::from_owned(fett_daten).into(),
                    );
                    if let Some(family) =
                        schriften.families.get_mut(&egui::FontFamily::Proportional)
                    {
                        family.insert(0, "regular".to_owned());
                    }
                    let mut fette_schriftfamilie = vec!["bold".to_owned()];
                    if let Some(proportional) =
                        schriften.families.get(&egui::FontFamily::Proportional)
                    {
                        fette_schriftfamilie.extend(proportional.iter().cloned());
                    }
                    schriften.families.insert(
                        egui::FontFamily::Name("Bold".into()),
                        fette_schriftfamilie,
                    );
                    ctx.set_fonts(schriften);
                    break;
                }
            }
        }

        let has_omarchy = omarchy_farben_laden().is_some();
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;

        Self {
            phase: SpielPhase::Intro,
            stand: SpielStand::default(),
            rng_state: seed,
            historie: Vec::new(),
            eingabe_landverkauf: String::new(),
            eingabe_landkauf: String::new(),
            eingabe_saatflaeche: String::new(),
            eingabe_nahrung: String::new(),
            aktives_feld: 0,
            fokus_anfordern: true,
            ereignisse: Vec::new(),
            fehler: None,
            theme: if has_omarchy { Theme::Omarchy } else { Theme::CPCgruen },
            has_omarchy,
            label_color: None,
            input_text_color: None,
            intro_seite: 0,
            show_quit_dialog: false,
            show_about_dialog: false,
        }
    }

    fn rng_next(&mut self) -> f64 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng_state >> 33) as f64) / (u32::MAX as f64)
    }

    /// Snapshot des aktuellen Standes als Jahres-Rapport speichern
    fn snapshot_rapport(&self) -> JahresRapport {
        JahresRapport {
            jahr: self.stand.jahr,
            diff: self.stand.diff,
            bev: self.stand.bev,
            land: self.stand.land,
            erntebed: self.stand.erntebed,
            ernte: self.stand.ernte,
            vorrat: self.stand.vorrat,
            preis: self.stand.preis,
            landverkauf: 0,
            landkauf: 0,
            saatflaeche: 0,
            nahrung: 0,
            eingaben_fertig: false,
        }
    }

    fn neues_spiel(&mut self) {
        self.stand = SpielStand::default();
        self.historie.clear();
        self.eingaben_leeren();
        self.aktives_feld = 0;
        self.fokus_anfordern = true;
        self.ereignisse.clear();
        self.fehler = None;

        // BASIC Zeile 380: jahr = jahr + 1 (erstes Jahr = 1)
        self.stand.jahr = 1;
        // Preis bleibt bei 25 (Startwert aus BASIC Zeile 180)

        // Rapport fuer Jahr 1 speichern (Startzustand VOR Eingaben)
        self.historie.push(self.snapshot_rapport());

        self.phase = SpielPhase::Rapport;
    }

    fn eingaben_leeren(&mut self) {
        self.eingabe_landverkauf.clear();
        self.eingabe_landkauf.clear();
        self.eingabe_saatflaeche.clear();
        self.eingabe_nahrung.clear();
    }

    /// Validiert das aktuelle Eingabefeld. Bei Erfolg -> naechstes Feld.
    /// Nach dem letzten Feld -> Jahr auswerten (1:1 aus BASIC Zeilen 510-1090).
    fn feld_bestaetigen(&mut self) {
        self.fehler = None;
        let warn = egui::Color32::from_rgb(255, 180, 50);
        let err = egui::Color32::from_rgb(255, 80, 80);

        match self.aktives_feld {
            0 => {
                // BASIC Zeile 580: IF land - landverk < 0 THEN text1$: GOTO 560
                let landverk: i32 = self.eingabe_landverkauf.trim().parse().unwrap_or(0);
                if landverk < 0 || self.stand.land - landverk < 0 {
                    self.fehler = Some((TEXT1.to_string(), warn));
                    self.fokus_anfordern = true;
                    return;
                }
                self.aktives_feld = 1;
                self.fokus_anfordern = true;
            }
            1 => {
                // BASIC Zeilen 590-660:
                // 590: vorrat = vorrat + (landverk * preis)
                // 600: land = land - landverk
                // 640: IF landkauf * preis > vorrat THEN text2$: GOTO 620
                // 650: vorrat = vorrat - (landkauf * preis)
                // 660: land = land + landkauf
                let landverk: i32 = self.eingabe_landverkauf.trim().parse().unwrap_or(0);
                let landkauf: i32 = self.eingabe_landkauf.trim().parse().unwrap_or(0);
                // Nach Verkauf: vorrat hat sich erhoeht
                let vorrat_nach_verkauf = self.stand.vorrat + landverk * self.stand.preis;
                if landkauf < 0 || landkauf * self.stand.preis > vorrat_nach_verkauf {
                    self.fehler = Some((TEXT2.to_string(), warn));
                    self.fokus_anfordern = true;
                    return;
                }
                self.aktives_feld = 2;
                self.fokus_anfordern = true;
            }
            2 => {
                // BASIC Zeilen 700-730:
                // 700: IF saatfl > land THEN text5$: GOTO 680
                // 710: IF saatfl > vorrat THEN text3$: GOTO 680
                // 720: IF saatfl/10 > bev THEN text4$: GOTO 680
                // 730: vorrat = vorrat - saatfl
                let landverk: i32 = self.eingabe_landverkauf.trim().parse().unwrap_or(0);
                let landkauf: i32 = self.eingabe_landkauf.trim().parse().unwrap_or(0);
                let saatfl: i32 = self.eingabe_saatflaeche.trim().parse().unwrap_or(0);
                // Zustand nach Kauf/Verkauf (BASIC Zeilen 590-660)
                let land_aktuell = self.stand.land - landverk + landkauf;
                let vorrat_aktuell =
                    self.stand.vorrat + landverk * self.stand.preis - landkauf * self.stand.preis;

                if saatfl < 0 || saatfl > land_aktuell {
                    self.fehler = Some((TEXT5.to_string(), warn));
                    self.fokus_anfordern = true;
                    return;
                }
                if saatfl > vorrat_aktuell {
                    self.fehler = Some((TEXT3.to_string(), warn));
                    self.fokus_anfordern = true;
                    return;
                }
                if saatfl / 10 > self.stand.bev {
                    self.fehler = Some((TEXT4.to_string(), warn));
                    self.fokus_anfordern = true;
                    return;
                }
                self.aktives_feld = 3;
                self.fokus_anfordern = true;
            }
            3 => {
                // BASIC Zeilen 770-800:
                // 770: IF bev*10*0.7 > vorrat THEN text9$: GOTO 1590 (Game Over)
                // 780: IF nahrung > vorrat THEN text6$: GOTO 750
                // 790: IF nahrung < bev*10*0.7 THEN nahrung = bev*10*0.6: PRINT text10$
                // 800: vorrat = vorrat - nahrung
                let landverk: i32 = self.eingabe_landverkauf.trim().parse().unwrap_or(0);
                let landkauf: i32 = self.eingabe_landkauf.trim().parse().unwrap_or(0);
                let saatfl: i32 = self.eingabe_saatflaeche.trim().parse().unwrap_or(0);
                let mut nahrung: i32 = self.eingabe_nahrung.trim().parse().unwrap_or(0);

                let vorrat_aktuell =
                    self.stand.vorrat + landverk * self.stand.preis - landkauf * self.stand.preis;
                let vorrat_nach_saat = vorrat_aktuell - saatfl;

                // Zeile 770: Game-Over-Check
                if (self.stand.bev as f64 * 10.0 * 0.7) > vorrat_nach_saat as f64 {
                    self.ereignisse.push((TEXT9.to_string(), err));
                    self.phase = SpielPhase::GameOver;
                    return;
                }
                // Zeile 780: Nahrung > Vorrat
                if nahrung < 0 || nahrung > vorrat_nach_saat {
                    self.fehler = Some((TEXT6.to_string(), warn));
                    self.fokus_anfordern = true;
                    return;
                }
                // Zeile 790: Hungernde klauen - BASIC ersetzt nahrung!
                if nahrung < (self.stand.bev as f64 * 10.0 * 0.7) as i32 {
                    nahrung = (self.stand.bev as f64 * 10.0 * 0.6) as i32;
                    self.ereignisse.push((TEXT10.to_string(), warn));
                }

                // Ereignisse des Vorjahres loeschen (waren waehrend Eingabe sichtbar)
                self.ereignisse.clear();

                // ══════════════════════════════════════════════════════════
                // Eingaben in Rapport eintragen
                // ══════════════════════════════════════════════════════════
                let idx = self.historie.len() - 1;
                self.historie[idx].landverkauf = landverk;
                self.historie[idx].landkauf = landkauf;
                self.historie[idx].saatflaeche = saatfl;
                self.historie[idx].nahrung = nahrung;
                self.historie[idx].eingaben_fertig = true;

                // ══════════════════════════════════════════════════════════
                // BASIC Zeilen 590-800: Zustandsaenderungen durch Eingaben
                // ══════════════════════════════════════════════════════════
                // 590: vorrat = vorrat + (landverk * preis)
                // 600: land = land - landverk
                self.stand.vorrat += landverk * self.stand.preis;
                self.stand.land -= landverk;
                // 650: vorrat = vorrat - (landkauf * preis)
                // 660: land = land + landkauf
                self.stand.vorrat -= landkauf * self.stand.preis;
                self.stand.land += landkauf;
                // 730: vorrat = vorrat - saatfl
                self.stand.vorrat -= saatfl;
                // 800: vorrat = vorrat - nahrung
                self.stand.vorrat -= nahrung;

                // ══════════════════════════════════════════════════════════
                // BASIC Zeilen 840-870: Wetter (0.8 - 1.2)
                // ══════════════════════════════════════════════════════════
                let wetter = loop {
                    let w = self.rng_next() * 10.0;
                    let w = (w * 10.0).round() / 10.0;
                    if (0.8..=1.2).contains(&w) {
                        break w;
                    }
                };

                // ══════════════════════════════════════════════════════════
                // BASIC Zeile 880: ernteindex = nahrung / (bev * 10)
                // ══════════════════════════════════════════════════════════
                let mut ernteindex = nahrung as f64 / (self.stand.bev as f64 * 10.0);

                // BASIC Zeile 890: IF ernteindex < 0.7 THEN epedemie=1: ernteindex=0.7
                if ernteindex < 0.7 {
                    self.stand.epidemie = 1;
                    ernteindex = 0.7;
                    self.ereignisse.push((TEXT7.to_string(), err));
                }
                // BASIC Zeile 900: IF ernteindex > 1.3 THEN epedemie=2: ernteindex=0.7
                if ernteindex > 1.3 {
                    self.stand.epidemie = 2;
                    ernteindex = 0.7;
                    self.ereignisse.push((TEXT8.to_string(), err));
                }

                // BASIC Zeile 910: erntebed = (ernteindex + wetter) / 2
                self.stand.erntebed = (ernteindex + wetter) / 2.0;

                // ══════════════════════════════════════════════════════════
                // BASIC Zeilen 930-950: Neuer Preis (20-30)
                // ══════════════════════════════════════════════════════════
                self.stand.preis = loop {
                    let p = (self.rng_next() * 100.0) as i32;
                    if (20..=30).contains(&p) {
                        break p;
                    }
                };

                // BASIC Zeile 970: ernte = saatfl * erntebed * 3
                self.stand.ernte = (saatfl as f64 * self.stand.erntebed * 3.0) as i32;

                // ══════════════════════════════════════════════════════════
                // BASIC Zeilen 990-1020: Bevoelkerungsentwicklung
                // ══════════════════════════════════════════════════════════
                // 990: IF epedemie=1 THEN diff = ROUND(bev*-0.5): vorrat = vorrat*0.6
                // 1000: IF epedemie=2 THEN diff = ROUND(bev*-0.3): vorrat = vorrat*0.6
                // 1010: IF epedemie=0 THEN diff = ROUND(((bev*erntebed)-bev)/2)
                if self.stand.epidemie == 1 {
                    self.stand.diff = (self.stand.bev as f64 * -0.5).round() as i32;
                    self.stand.vorrat = (self.stand.vorrat as f64 * 0.6) as i32;
                } else if self.stand.epidemie == 2 {
                    self.stand.diff = (self.stand.bev as f64 * -0.3).round() as i32;
                    self.stand.vorrat = (self.stand.vorrat as f64 * 0.6) as i32;
                } else {
                    self.stand.diff = ((self.stand.bev as f64 * self.stand.erntebed
                        - self.stand.bev as f64)
                        / 2.0)
                        .round() as i32;
                }

                // BASIC Zeile 1020: bev = bev + diff
                self.stand.bev += self.stand.diff;

                // BASIC Zeile 1030: IF bev=0 THEN text11$: GOTO 1590
                if self.stand.bev <= 0 {
                    self.stand.bev = 0;
                    self.ereignisse.push((TEXT11.to_string(), err));
                    self.phase = SpielPhase::GameOver;
                    return;
                }

                // BASIC Zeile 1050: vorrat = vorrat + ernte
                self.stand.vorrat += self.stand.ernte;

                // BASIC Zeile 1060: IF vorrat > land/10*bev AND epedemie=0
                //   THEN vorrat = vorrat * 0.8
                let schwelle =
                    (self.stand.land as f64 / 10.0) * self.stand.bev as f64;
                if self.stand.vorrat as f64 > schwelle && self.stand.epidemie == 0 {
                    self.stand.vorrat = (self.stand.vorrat as f64 * 0.8) as i32;
                    self.ereignisse.push((TEXT_SCHIMMEL.to_string(), warn));
                }

                // BASIC Zeile 1080: epedemie = 0
                self.stand.epidemie = 0;

                // ══════════════════════════════════════════════════════════
                // Naechstes Jahr vorbereiten
                // ══════════════════════════════════════════════════════════
                // BASIC Zeile 380: jahr = jahr + 1
                self.stand.jahr += 1;

                // BASIC Zeile 500: IF jahr=10 THEN GOTO 1380 (Auswertung)
                // (BASIC prueft nach dem Anzeigen, wir pruefen hier nach Verarbeitung.
                //  Da BASIC bei Jahr 10 anzeigt und DANN zur Auswertung geht,
                //  brauchen wir den Rapport fuer Jahr 10+1 nicht.)
                if self.stand.jahr > 10 {
                    self.phase = SpielPhase::Auswertung;
                } else {
                    // Rapport fuer naechstes Jahr speichern (Zustand VOR Eingaben)
                    self.historie.push(self.snapshot_rapport());
                }

                self.eingaben_leeren();
                self.aktives_feld = 0;
                self.fokus_anfordern = true;
            }
            _ => {}
        }
    }

    fn berechne_noten(&self) -> (i32, i32, i32) {
        // BASIC Zeilen 1410-1520
        let bev = self.stand.bev;
        let land_pro_kopf = if bev > 0 {
            self.stand.land as f64 / bev as f64
        } else {
            0.0
        };

        let note1 = if bev > 120 {
            1
        } else if bev > 105 {
            2
        } else if bev > 95 {
            3
        } else if bev > 75 {
            4
        } else {
            5
        };

        let note2 = if land_pro_kopf > 12.0 {
            1
        } else if land_pro_kopf > 10.0 {
            2
        } else if land_pro_kopf > 9.0 {
            3
        } else if land_pro_kopf > 8.0 {
            4
        } else {
            5
        };

        // BASIC Zeile 1510: note3 = ((note1 + note1 + note2) / 3)  -- Integer-Division
        // BASIC Zeile 1520: IF note3 > 5 THEN note3 = 5
        let note3 = ((note1 + note1 + note2) / 3).min(5);

        (note1, note2, note3)
    }
}

// ── eframe::App ────────────────────────────────────────────────────────────

impl eframe::App for UtopiaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(std::time::Duration::from_secs(1));

        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::T)) {
            self.theme = self.theme.next(self.has_omarchy);
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::W)) {
            self.show_quit_dialog = true;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::N)) {
            let theme = self.theme;
            let has_omarchy = self.has_omarchy;
            *self = UtopiaApp::new(ctx);
            self.theme = theme;
            self.has_omarchy = has_omarchy;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::I)) {
            self.show_about_dialog = true;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::H)) {
            url_oeffnen("https://www.marcelzimmer.de");
        }

        self.input_text_color = None;
        self.label_color = None;
        match self.theme {
            Theme::Hell => ctx.set_visuals(egui::Visuals::light()),
            Theme::Dunkel => {
                let mut visuals = egui::Visuals::dark();
                visuals.panel_fill = egui::Color32::BLACK;
                visuals.window_fill = egui::Color32::BLACK;
                visuals.extreme_bg_color = egui::Color32::BLACK;
                let white_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
                visuals.widgets.noninteractive.fg_stroke = white_stroke;
                visuals.widgets.inactive.fg_stroke = white_stroke;
                visuals.widgets.hovered.fg_stroke = white_stroke;
                visuals.widgets.active.fg_stroke = white_stroke;
                ctx.set_visuals(visuals);
            }
            Theme::CPCgruen => {
                // Amstrad CPC 464 GT65 Gruenmonitor (P1/P31 Phosphor)
                let mut visuals = egui::Visuals::dark();
                let dunkelgruen = egui::Color32::from_rgb(0x00, 0x18, 0x00);
                let gruen = egui::Color32::from_rgb(0x33, 0xFF, 0x33);
                visuals.panel_fill = dunkelgruen;
                visuals.window_fill = dunkelgruen;
                visuals.extreme_bg_color = dunkelgruen;
                let gruen_stroke = egui::Stroke::new(1.0, gruen);
                visuals.widgets.noninteractive.fg_stroke = gruen_stroke;
                visuals.widgets.inactive.fg_stroke = gruen_stroke;
                visuals.widgets.hovered.fg_stroke = gruen_stroke;
                visuals.widgets.active.fg_stroke = gruen_stroke;
                visuals.selection.bg_fill = egui::Color32::from_rgb(0x00, 0x66, 0x00);
                visuals.hyperlink_color = gruen;
                visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0x00, 0x33, 0x00);
                visuals.widgets.noninteractive.bg_stroke = gruen_stroke;
                visuals.widgets.inactive.bg_stroke = gruen_stroke;
                visuals.widgets.hovered.bg_stroke = gruen_stroke;
                visuals.widgets.active.bg_stroke = gruen_stroke;
                visuals.widgets.open.bg_stroke = gruen_stroke;
                visuals.widgets.open.fg_stroke = gruen_stroke;
                visuals.widgets.open.bg_fill = dunkelgruen;
                visuals.widgets.inactive.bg_fill = dunkelgruen;
                visuals.widgets.active.bg_fill = dunkelgruen;
                self.label_color = Some(gruen);
                self.input_text_color = Some(gruen);
                ctx.set_visuals(visuals);
            }
            Theme::CPCrot => {
                // Amstrad CPC 464 Rotmonitor
                let mut visuals = egui::Visuals::dark();
                let dunkelrot = egui::Color32::from_rgb(0x18, 0x00, 0x00);
                let rot = egui::Color32::from_rgb(0xFF, 0x33, 0x33);
                visuals.panel_fill = dunkelrot;
                visuals.window_fill = dunkelrot;
                visuals.extreme_bg_color = dunkelrot;
                let rot_strich = egui::Stroke::new(1.0, rot);
                visuals.widgets.noninteractive.fg_stroke = rot_strich;
                visuals.widgets.inactive.fg_stroke = rot_strich;
                visuals.widgets.hovered.fg_stroke = rot_strich;
                visuals.widgets.active.fg_stroke = rot_strich;
                visuals.widgets.noninteractive.bg_stroke = rot_strich;
                visuals.widgets.inactive.bg_stroke = rot_strich;
                visuals.widgets.hovered.bg_stroke = rot_strich;
                visuals.widgets.active.bg_stroke = rot_strich;
                visuals.widgets.open.bg_stroke = rot_strich;
                visuals.widgets.open.fg_stroke = rot_strich;
                visuals.widgets.open.bg_fill = dunkelrot;
                visuals.widgets.inactive.bg_fill = dunkelrot;
                visuals.widgets.active.bg_fill = dunkelrot;
                visuals.selection.bg_fill = egui::Color32::from_rgb(0x66, 0x00, 0x00);
                visuals.hyperlink_color = rot;
                visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0x40, 0x00, 0x00);
                self.label_color = Some(rot);
                self.input_text_color = Some(rot);
                ctx.set_visuals(visuals);
            }
            Theme::CPCblaugelb => {
                // Amstrad CPC 464 CTM644 Farbmonitor (Boot-Screen: Blau/Gelb)
                let mut visuals = egui::Visuals::dark();
                let blau = egui::Color32::from_rgb(0x00, 0x00, 0x80);
                let gelb = egui::Color32::from_rgb(0xFF, 0xFF, 0x00);
                visuals.panel_fill = blau;
                visuals.window_fill = blau;
                visuals.extreme_bg_color = blau;
                let gelb_stroke = egui::Stroke::new(1.0, gelb);
                visuals.widgets.noninteractive.fg_stroke = gelb_stroke;
                visuals.widgets.inactive.fg_stroke = gelb_stroke;
                visuals.widgets.hovered.fg_stroke = gelb_stroke;
                visuals.widgets.active.fg_stroke = gelb_stroke;
                visuals.widgets.noninteractive.bg_stroke = gelb_stroke;
                visuals.widgets.inactive.bg_stroke = gelb_stroke;
                visuals.widgets.hovered.bg_stroke = gelb_stroke;
                visuals.widgets.active.bg_stroke = gelb_stroke;
                visuals.widgets.inactive.bg_fill = blau;
                visuals.widgets.active.bg_fill = blau;
                visuals.selection.bg_fill = egui::Color32::from_rgb(0x80, 0x80, 0x00);
                visuals.hyperlink_color = gelb;
                visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0x00, 0x00, 0xB0);
                self.label_color = Some(gelb);
                self.input_text_color = Some(gelb);
                ctx.set_visuals(visuals);
            }
            Theme::Omarchy => {
                if let Some(colors) = omarchy_farben_laden() {
                    let bg     = colors.get("background").copied().unwrap_or(egui::Color32::from_rgb(26, 27, 37));
                    let fg     = colors.get("foreground").copied().unwrap_or(egui::Color32::from_gray(200));
                    let accent = colors.get("accent")    .copied().unwrap_or(egui::Color32::from_rgb(122, 162, 247));

                    // Light/Dark-Basis nach Hintergrund-Helligkeit wählen.
                    let mut visuals = if ist_hell(bg) {
                        egui::Visuals::light()
                    } else {
                        egui::Visuals::dark()
                    };

                    // Flächenfarben direkt aus colors.toml — auch Widget-Flächen auf bg,
                    // damit die App sich nahtlos ins Desktop-Theme einfügt.
                    visuals.panel_fill = bg;
                    visuals.window_fill = bg;
                    visuals.extreme_bg_color = bg;
                    visuals.widgets.noninteractive.bg_fill = bg;
                    visuals.widgets.inactive.bg_fill = bg;
                    visuals.widgets.active.bg_fill = bg;
                    visuals.widgets.open.bg_fill = bg;

                    // Primärtext folgt dem foreground der Theme-Datei.
                    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, fg);
                    self.label_color = Some(fg);
                    self.input_text_color = Some(fg);

                    // Trennlinien zwischen Bereichen aus fg/bg-Blend.
                    // inactive/hovered/active/open.bg_stroke bleiben auf egui-Default,
                    // damit Textfelder und Buttons keinen expliziten Rahmen bekommen.
                    let trenn = mischen(bg, fg, 0.18);
                    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, trenn);

                    // Interaktive Widgets: Akzent als Strich.
                    let akzent_strich = egui::Stroke::new(1.0, accent);
                    visuals.widgets.inactive.fg_stroke = akzent_strich;
                    visuals.widgets.hovered.fg_stroke  = akzent_strich;
                    visuals.widgets.active.fg_stroke   = akzent_strich;
                    visuals.widgets.open.fg_stroke     = akzent_strich;

                    // Selektion direkt aus colors.toml, sonst Akzent.
                    visuals.selection.bg_fill = colors
                        .get("selection_background")
                        .copied()
                        .unwrap_or(accent);
                    if let Some(sel_fg) = colors.get("selection_foreground").copied() {
                        visuals.selection.stroke = egui::Stroke::new(1.0, sel_fg);
                    }

                    visuals.hyperlink_color = accent;

                    // Hover-Fläche dezent mit Akzent tönen [funktioniert für hell und dunkel].
                    visuals.widgets.hovered.bg_fill = mischen(bg, accent, 0.20);

                    ctx.set_visuals(visuals);
                } else {
                    // Fallback, wenn ~/.config/omarchy/current/theme/colors.toml fehlt.
                    let mut visuals = egui::Visuals::dark();
                    visuals.panel_fill = egui::Color32::from_rgb(26, 27, 37);
                    visuals.window_fill = egui::Color32::from_rgb(26, 27, 37);
                    ctx.set_visuals(visuals);
                }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // Toolbar oben rechts: X-Button + Hamburger-Menü
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                let menu_items: &[(&str, &str, i32)] = &[
                    ("Neu",           "Strg+N", 0),
                    ("",              "",       1), // separator
                    ("Theme ändern",  "Strg+T", 0),
                    ("",              "",       1), // separator
                    ("Hilfe",         "Strg+H", 0),
                    ("Über",          "Strg+I", 0),
                    ("",              "",       1), // separator
                    ("Beenden",       "Strg+W", 0),
                ];
                egui::menu::menu_button(ui, egui::RichText::new("☰").size(14.0), |ui| {
                    ui.set_width(180.0);
                    for &(label, shortcut, is_sep) in menu_items {
                        if is_sep == 1 {
                            ui.separator();
                            continue;
                        }
                        let w = ui.available_width();
                        let (rect, response) = ui.allocate_exact_size(
                            egui::vec2(w, 24.0),
                            egui::Sense::click(),
                        );
                        if ui.is_rect_visible(rect) {
                            if response.hovered() {
                                ui.painter().rect_filled(rect, 4.0, ui.visuals().widgets.hovered.bg_fill);
                            }
                            ui.painter().text(
                                rect.left_center() + egui::vec2(8.0, 0.0),
                                egui::Align2::LEFT_CENTER,
                                label,
                                egui::FontId::proportional(13.0),
                                ui.visuals().text_color(),
                            );
                            if !shortcut.is_empty() {
                                ui.painter().text(
                                    rect.right_center() - egui::vec2(8.0, 0.0),
                                    egui::Align2::RIGHT_CENTER,
                                    shortcut,
                                    egui::FontId::proportional(12.0),
                                    ui.visuals().weak_text_color(),
                                );
                            }
                        }
                        let clicked = response.clicked();
                        if clicked {
                            match label {
                                "Neu" => {
                                    let theme = self.theme;
                                    let has_omarchy = self.has_omarchy;
                                    *self = UtopiaApp::new(ctx);
                                    self.theme = theme;
                                    self.has_omarchy = has_omarchy;
                                }
                                "Theme ändern" => self.theme = self.theme.next(self.has_omarchy),
                                "Hilfe" => url_oeffnen("https://www.marcelzimmer.de"),
                                "Über" => self.show_about_dialog = true,
                                "Beenden" => self.show_quit_dialog = true,
                                _ => {}
                            }
                            ui.close_menu();
                        }
                    }
                });
            });

            egui::ScrollArea::both().show(ui, |ui| {
                match self.phase.clone() {
                    SpielPhase::Intro => self.zeige_intro(ui),
                    SpielPhase::Rapport => self.zeige_rapport(ui, false),
                    SpielPhase::Auswertung => self.zeige_auswertung(ui),
                    SpielPhase::GameOver => self.zeige_game_over(ui),
                }
            });
        });

        // CRT-Scanlines fuer Gruenmonitor und Rotmonitor
        if self.theme == Theme::CPCgruen || self.theme == Theme::CPCrot {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("scanlines"),
            ));
            let rect = ctx.screen_rect();
            let scanline_color = egui::Color32::from_rgba_premultiplied(0, 0, 0, 60);
            let mut y = rect.top();
            while y < rect.bottom() {
                painter.rect_filled(
                    egui::Rect::from_min_size(egui::pos2(rect.left(), y), egui::vec2(rect.width(), 2.0)),
                    0.0,
                    scanline_color,
                );
                y += 4.0;
            }
        }

        // Beenden-Dialog
        if self.show_quit_dialog {
            let bestaetigt = ctx.input(|i| {
                i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::J)
            });
            let abgebrochen = ctx.input(|i| {
                i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::N)
            });
            if bestaetigt {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if abgebrochen {
                self.show_quit_dialog = false;
            }
            egui::Window::new("Beenden")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Möchten Sie MZ-UTOPIA wirklich beenden?");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Ja").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        if ui.button("Nein").clicked() {
                            self.show_quit_dialog = false;
                        }
                    });
                });
        }

        // Über-Dialog
        if self.show_about_dialog {
            let mut open = true;
            egui::Window::new("Über MZ-UTOPIA")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.set_min_width(320.0);
                    ui.vertical_centered(|ui| {
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new("MZ-UTOPIA").strong().size(24.0));
                        ui.add_space(4.0);
                        ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
                        ui.add_space(16.0);
                        if ui.add(egui::Button::new("www.marcelzimmer.de").min_size(egui::vec2(220.0, 32.0))).clicked() {
                            url_oeffnen("https://www.marcelzimmer.de");
                        }
                        ui.add_space(4.0);
                        if ui.add(egui::Button::new("X @marcelzimmer").min_size(egui::vec2(220.0, 32.0))).clicked() {
                            url_oeffnen("https://www.x.com/marcelzimmer");
                        }
                        ui.add_space(4.0);
                        if ui.add(egui::Button::new("GitHub @marcelzimmer").min_size(egui::vec2(220.0, 32.0))).clicked() {
                            url_oeffnen("https://github.com/marcelzimmer");
                        }
                        ui.add_space(12.0);
                    });
                });
            if !open { self.show_about_dialog = false; }
        }
    }
}

// ── UI-Methoden ────────────────────────────────────────────────────────────

const COL_W: f32 = 60.0;
const LABEL_W: f32 = 160.0;

impl UtopiaApp {
    fn label_text(&self, ui: &mut egui::Ui, text: impl Into<String>) {
        let text = text.into();
        if let Some(color) = self.label_color {
            ui.colored_label(color, text);
        } else {
            ui.label(text);
        }
    }

    fn label_text_centered(&self, ui: &mut egui::Ui, text: impl Into<String>) {
        let text = text.into();
        ui.vertical_centered(|ui| {
            if let Some(color) = self.label_color {
                ui.colored_label(color, text);
            } else {
                ui.label(text);
            }
        });
    }

    fn grid_separator(ui: &mut egui::Ui, total_cols: usize) {
        ui.add_sized([LABEL_W, 8.0], egui::Separator::default().horizontal());
        for _ in 1..total_cols {
            ui.add_sized([COL_W, 8.0], egui::Separator::default().horizontal());
        }
        ui.end_row();
    }

    fn zeige_intro(&mut self, ui: &mut egui::Ui) {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new("M Z - U T O P I A").font(fette_schrift(36.0)));
        });
        ui.add_space(20.0);

        if self.intro_seite == 0 {
            self.label_text_centered(
                ui,
                "Guten Tag und herzlich willkommen im Reich 'MZ-UTOPIA'.\n\
                 In diesem Reich werden Sie 10 Jahre regieren. In dieser Zeit\n\
                 sollten Sie um das Wohlergehen der Bevoelkerung und um gesundes\n\
                 Wachstum besorgt sein.",
            );
            ui.add_space(10.0);
            self.label_text_centered(
                ui,
                "Als Ihr Helfer werde ich Euch zur Seite stehen\n\
                 und Euch Bericht erstatten.",
            );
            ui.add_space(10.0);
            self.label_text_centered(
                ui,
                "Nun wuensche ich Euch eine glueckliche Hand\n\
                 und verabschiede mich.",
            );
            ui.add_space(10.0);
            self.label_text_centered(ui, "Ergebenst, Euer HAMURABI");
            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                if ui.button("Weiter").clicked()
                    || ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    self.intro_seite = 1;
                }
            });
        } else {
            self.label_text_centered(ui, "Nun noch einige Hinweise:");
            ui.add_space(10.0);
            self.label_text_centered(
                ui,
                "Ihr koennt durch vier Entscheidungen, die Ihr vor jedem Jahr\n\
                 treffen muesst, die Entwicklung des Reiches MZ-UTOPIA beeinflussen.",
            );
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("LANDVERKAUF und LANDKAUF").font(fette_schrift(14.0)),
                );
            });
            self.label_text_centered(
                ui,
                "Hier koennt Ihr Land zu dem Preis, der in Anzahl Scheffel pro Hektar\n\
                 genannt ist, kaufen oder verkaufen. Das Land und der Gegenwert in\n\
                 Scheffel wird sofort im Bestand beruecksichtigt.",
            );
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("SAATFLAECHE").font(fette_schrift(14.0)));
            });
            self.label_text_centered(
                ui,
                "Hier gebt Ihr die Flaeche des Landes in Hektar ein, das von Euren\n\
                 Untertanen im Folgejahr bewirtschaftet werden soll. Ihr muesst\n\
                 beachten, dass Ihr pro Hektar 1 Scheffel Saatgut benoetigt, das\n\
                 sofort vom Vorrat abgerechnet wird.",
            );
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("NAHRUNG").font(fette_schrift(14.0)));
            });
            self.label_text_centered(
                ui,
                "Hier teilt Ihr der Bevoelkerung die Nahrungsmittel in Scheffel fuer\n\
                 das kommende Jahr zu. Beachtet, dass Menschen die unterernaehrt sind\n\
                 beim Bewirtschaften der Saatflaeche keinen guten Ertrag erzielen.\n\
                 Als Richtwert nehmt einen Nahrungsbedarf von ca. 10 Scheffel pro\n\
                 Person und Jahr.",
            );
            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                if ui.button("Spiel starten").clicked()
                    || ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    self.neues_spiel();
                }
            });
        }
    }

    fn zeige_rapport(&mut self, ui: &mut egui::Ui, nur_tabelle: bool) {
        let rapport_labels = [
            "Bev.wachstum",
            "ges. Bevoelkerung",
            "Landflaeche (ha)",
            "Ernteertrag in %",
            "Ernte (Scheffel)",
            "Vorrat (Scheffel)",
            "Landpreis",
        ];
        let eingabe_labels = [
            "Landverkauf (ha)",
            "Landkauf (ha)",
            "Saatflaeche (ha)",
            "Nahrung (Scheffel)",
        ];

        let hat_eingabe = !nur_tabelle;
        let num_cols = 1 + self.historie.len();

        let mut enter_pressed = false;

        egui::Grid::new(if nur_tabelle {
            "auswertung_tabelle"
        } else {
            "haupt_tabelle"
        })
        .num_columns(num_cols)
        .spacing([4.0, 2.0])
        .striped(true)
        .min_col_width(0.0)
        .show(ui, |ui| {
            // ── Kopfzeile: Jahres-Nummern ──
            ui.add_sized(
                [LABEL_W, 18.0],
                egui::Label::new(
                    egui::RichText::new("Rapport Jahr").font(fette_schrift(13.0)),
                ),
            );
            for r in &self.historie {
                ui.add_sized(
                    [COL_W, 18.0],
                    egui::Label::new(
                        egui::RichText::new(r.jahr.to_string()).font(fette_schrift(13.0)),
                    ),
                );
            }
            ui.end_row();

            // Trennlinie unter Jahres-Nummern
            Self::grid_separator(ui, num_cols);

            // ── Rapport-Datenzeilen (aus gespeichertem Snapshot) ──
            for (row, label) in rapport_labels.iter().enumerate() {
                ui.add_sized([LABEL_W, 18.0], egui::Label::new(*label));
                for r in &self.historie {
                    let val = match row {
                        0 => format!("{:+}", r.diff),
                        1 => r.bev.to_string(),
                        2 => r.land.to_string(),
                        3 => format!("{:.0}", r.erntebed * 100.0),
                        4 => r.ernte.to_string(),
                        5 => r.vorrat.to_string(),
                        6 => format!("{:.1}", r.preis as f64),
                        _ => String::new(),
                    };
                    ui.add_sized(
                        [COL_W, 18.0],
                        egui::Label::new(
                            egui::RichText::new(val).font(fette_schrift(12.0)),
                        ),
                    );
                }
                ui.end_row();
            }

            // Trennlinie zwischen Rapport und Eingaben
            Self::grid_separator(ui, num_cols);

            // ── Eingabe-Zeilen ──
            for (row, label) in eingabe_labels.iter().enumerate() {
                ui.add_sized([LABEL_W, 22.0], egui::Label::new(*label));

                for (col_idx, r) in self.historie.iter().enumerate() {
                    let is_current = hat_eingabe && col_idx == self.historie.len() - 1;

                    if is_current && !r.eingaben_fertig {
                        // Aktuelles Jahr: Eingabefelder oder bereits bestaetigt
                        let is_active = self.aktives_feld == row as u8;
                        let is_done = (row as u8) < self.aktives_feld;

                        if is_active {
                            let eingabe = match row {
                                0 => &mut self.eingabe_landverkauf,
                                1 => &mut self.eingabe_landkauf,
                                2 => &mut self.eingabe_saatflaeche,
                                3 => &mut self.eingabe_nahrung,
                                _ => unreachable!(),
                            };
                            let mut text_edit = egui::TextEdit::singleline(eingabe)
                                .font(egui::FontId::proportional(13.0));
                            if let Some(color) = self.input_text_color {
                                text_edit = text_edit.text_color(color);
                            }
                            let response = ui.add_sized([COL_W, 22.0], text_edit);
                            if response.changed() {
                                self.fehler = None;
                            }
                            if self.fokus_anfordern {
                                response.request_focus();
                                self.fokus_anfordern = false;
                            }
                            if response.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            {
                                enter_pressed = true;
                            }
                        } else if is_done {
                            let val = match row {
                                0 => &self.eingabe_landverkauf,
                                1 => &self.eingabe_landkauf,
                                2 => &self.eingabe_saatflaeche,
                                3 => &self.eingabe_nahrung,
                                _ => unreachable!(),
                            };
                            let display = if val.is_empty() {
                                "0".to_string()
                            } else {
                                val.clone()
                            };
                            ui.add_sized(
                                [COL_W, 22.0],
                                egui::Label::new(
                                    egui::RichText::new(display).font(fette_schrift(12.0)),
                                ),
                            );
                        } else {
                            ui.add_sized([COL_W, 22.0], egui::Label::new(""));
                        }
                    } else {
                        // Abgeschlossenes Jahr: Werte anzeigen
                        let val = match row {
                            0 => r.landverkauf.to_string(),
                            1 => r.landkauf.to_string(),
                            2 => r.saatflaeche.to_string(),
                            3 => r.nahrung.to_string(),
                            _ => String::new(),
                        };
                        ui.add_sized(
                            [COL_W, 22.0],
                            egui::Label::new(
                                egui::RichText::new(val).font(fette_schrift(12.0)),
                            ),
                        );
                    }
                }

                ui.end_row();
            }
        });

        if enter_pressed {
            self.feld_bestaetigen();
        }

        // ── Meldungsbereich (unten) ──
        let has_messages =
            !self.ereignisse.is_empty() || self.fehler.is_some();
        if has_messages {
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);

            // Persistente Ereignisse
            for (msg, color) in &self.ereignisse {
                let farbe = self.label_color.unwrap_or(*color);
                ui.colored_label(farbe, msg);
                ui.add_space(2.0);
            }

            // Aktueller Validierungsfehler
            if let Some((msg, color)) = &self.fehler {
                let farbe = self.label_color.unwrap_or(*color);
                ui.colored_label(farbe, msg);
            }
        }
    }

    fn zeige_auswertung(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("B E W E R T U N G").font(fette_schrift(24.0)));
        ui.add_space(6.0);

        self.zeige_rapport(ui, true);

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);

        let (note1, note2, note3) = self.berechne_noten();

        self.label_text(ui, BEW_BEV[(note1 - 1) as usize]);
        ui.add_space(10.0);
        self.label_text(ui, BEW_LAND[(note2 - 1) as usize]);
        ui.add_space(10.0);
        self.label_text(ui, BEW_GES[(note3 - 1) as usize]);
        ui.add_space(15.0);

        self.label_text(ui, "Ergebenst, Euer HAMURABI");

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("(N)ochmal spielen").clicked()
                || ui.input(|i| i.key_pressed(egui::Key::N))
            {
                self.intro_seite = 0;
                self.phase = SpielPhase::Intro;
            }
            if ui.button("(B)eenden").clicked()
                || ui.input(|i| i.key_pressed(egui::Key::B))
            {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }

    fn zeige_game_over(&mut self, ui: &mut egui::Ui) {
        ui.add_space(40.0);
        ui.label(egui::RichText::new("GAME OVER").font(fette_schrift(32.0)));
        ui.add_space(20.0);

        for (msg, color) in &self.ereignisse {
            let farbe = self.label_color.unwrap_or(*color);
            ui.colored_label(farbe, msg);
            ui.add_space(8.0);
        }

        ui.add_space(25.0);
        ui.horizontal(|ui| {
            if ui.button("(N)ochmal spielen").clicked()
                || ui.input(|i| i.key_pressed(egui::Key::N))
            {
                self.intro_seite = 0;
                self.phase = SpielPhase::Intro;
            }
            if ui.button("(B)eenden").clicked()
                || ui.input(|i| i.key_pressed(egui::Key::B))
            {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }
}

// ── main ───────────────────────────────────────────────────────────────────

fn main() -> eframe::Result {
    #[cfg(target_os = "macos")]
    let icon_bytes: &[u8] = include_bytes!("../assets/icon_macos.png");
    #[cfg(not(target_os = "macos"))]
    let icon_bytes: &[u8] = include_bytes!("../assets/icon.png");

    let icon = eframe::icon_data::from_png_bytes(icon_bytes).expect("Icon konnte nicht geladen werden");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 620.0])
            .with_app_id("mz-utopia")
            .with_icon(icon),
        vsync: false,
        ..Default::default()
    };
    eframe::run_native(
        "MZ-UTOPIA",
        options,
        Box::new(|cc| Ok(Box::new(UtopiaApp::new(&cc.egui_ctx)))),
    )
}
