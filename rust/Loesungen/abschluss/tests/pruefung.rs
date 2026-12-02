// Prüfung für den Abschluss. Nicht ändern: die Tests sind die Aufgabe.
use loesung_abschluss::*;

use std::collections::HashMap;
use std::thread;
use std::time::Duration;

struct Text(&'static str, &'static str);
impl Quelle for Text {
    fn name(&self) -> &str {
        self.0
    }
    fn text(&self) -> Result<String, String> {
        Ok(self.1.to_string())
    }
}

struct Kaputt(&'static str);
impl Quelle for Kaputt {
    fn name(&self) -> &str {
        self.0
    }
    fn text(&self) -> Result<String, String> {
        Err("nicht erreichbar".to_string())
    }
}

/// Braucht 30 ms, wie eine langsame Datei oder Webseite.
struct Langsam(&'static str);
impl Quelle for Langsam {
    fn name(&self) -> &str {
        self.0
    }
    fn text(&self) -> Result<String, String> {
        thread::sleep(Duration::from_millis(30));
        Ok("eins zwei".to_string())
    }
}

fn karte(paare: &[(&str, usize)]) -> HashMap<String, usize> {
    paare.iter().map(|(w, n)| (w.to_string(), *n)).collect()
}

#[test]
fn zaehle_woerter() {
    assert_eq!(
        zaehle("Der Hund und der Ball."),
        karte(&[("der", 2), ("hund", 1), ("und", 1), ("ball", 1)])
    );
    assert_eq!(zaehle("  (Tür)  tür!  TÜR  "), karte(&[("tür", 3)]));
    assert_eq!(zaehle("--- ... !!!"), HashMap::new());
    assert_eq!(zaehle(""), HashMap::new());
    assert_eq!(
        zaehle("Version 2 und 2.0"),
        karte(&[("version", 1), ("2", 1), ("und", 1), ("2.0", 1)])
    );
}

#[test]
fn haeufigste_woerter() {
    let a = karte(&[("b", 2), ("a", 2), ("c", 5), ("d", 1)]);
    assert_eq!(haeufigste(&a, 3), vec!["c", "a", "b"]);
    assert_eq!(haeufigste(&a, 10), vec!["c", "a", "b", "d"]);
    assert_eq!(haeufigste(&a, 0), Vec::<String>::new());
}

#[test]
fn quellen_zusammenfuehren() {
    let quellen: Vec<Box<dyn Quelle>> = vec![
        Box::new(Text("a", "Rot grün")),
        Box::new(Text("b", "grün blau")),
        Box::new(Text("c", "")),
    ];
    assert_eq!(
        zaehle_quellen(&quellen),
        Ok(karte(&[("rot", 1), ("grün", 2), ("blau", 1)]))
    );
    assert_eq!(zaehle_quellen(&[]), Ok(HashMap::new()));
}

#[test]
fn quellen_mit_fehler() {
    let quellen: Vec<Box<dyn Quelle>> = vec![
        Box::new(Text("gut", "eins")),
        Box::new(Kaputt("zweite")),
        Box::new(Kaputt("dritte")),
    ];
    let fehler = zaehle_quellen(&quellen).unwrap_err();
    assert_eq!(
        fehler,
        QuellFehler {
            quelle: "zweite".to_string(),
            grund: "nicht erreichbar".to_string()
        }
    );
    assert_eq!(fehler.to_string(), "Quelle zweite: nicht erreichbar");
}

#[test]
fn quellen_nebenlaeufig() {
    let quellen: Vec<Box<dyn Quelle>> = (0..8)
        .map(|_| Box::new(Langsam("langsam")) as Box<dyn Quelle>)
        .collect();
    let start = std::time::Instant::now();
    let ergebnis = zaehle_quellen(&quellen).unwrap();
    let dauer = start.elapsed();
    assert_eq!(ergebnis, karte(&[("eins", 8), ("zwei", 8)]));
    assert!(
        dauer < Duration::from_millis(200),
        "8 Quellen zu je 30 ms brauchten {dauer:?}: läuft jede Quelle in einem eigenen Thread?"
    );
}
