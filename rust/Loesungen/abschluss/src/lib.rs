//! Abschluss -- Musterlösung.

use std::collections::HashMap;
use std::fmt;
use std::thread;

pub trait Quelle: Send + Sync {
    fn name(&self) -> &str;
    fn text(&self) -> Result<String, String>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuellFehler {
    pub quelle: String,
    pub grund: String,
}

impl fmt::Display for QuellFehler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Quelle {}: {}", self.quelle, self.grund)
    }
}

impl std::error::Error for QuellFehler {}

/// Aufgabe 1: Rand abschneiden, klein schreiben, leere Reste überspringen.
pub fn zaehle(text: &str) -> HashMap<String, usize> {
    let mut anzahl = HashMap::new();
    for roh in text.split_whitespace() {
        let wort = roh.trim_matches(|c: char| !c.is_alphanumeric());
        if wort.is_empty() {
            continue;
        }
        *anzahl.entry(wort.to_lowercase()).or_insert(0) += 1;
    }
    anzahl
}

/// Aufgabe 2: Absteigend nach Anzahl, bei Gleichstand alphabetisch.
pub fn haeufigste(anzahl: &HashMap<String, usize>, n: usize) -> Vec<String> {
    let mut paare: Vec<(&String, &usize)> = anzahl.iter().collect();
    paare.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    paare.into_iter().take(n).map(|(w, _)| w.clone()).collect()
}

/// Aufgabe 3: Jeder Thread liest und zählt seine Quelle. Die Ergebnisse kommen
/// in der Reihenfolge der Liste zurück, deshalb ist "die erste
/// fehlerhafte Quelle" eindeutig, egal welcher Thread zuerst fertig ist.
pub fn zaehle_quellen(quellen: &[Box<dyn Quelle>]) -> Result<HashMap<String, usize>, QuellFehler> {
    let teile: Vec<Result<HashMap<String, usize>, QuellFehler>> = thread::scope(|s| {
        let griffe: Vec<_> = quellen
            .iter()
            .map(|q| {
                s.spawn(move || {
                    q.text().map(|t| zaehle(&t)).map_err(|grund| QuellFehler {
                        quelle: q.name().to_string(),
                        grund,
                    })
                })
            })
            .collect();
        griffe.into_iter().map(|g| g.join().unwrap()).collect()
    });
    let mut gesamt = HashMap::new();
    for teil in teile {
        for (wort, n) in teil? {
            *gesamt.entry(wort).or_insert(0) += n;
        }
    }
    Ok(gesamt)
}
