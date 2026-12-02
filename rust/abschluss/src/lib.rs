//! Abschluss -- dein Wortzähler.
//!
//! Die Aufgabenstellung steht in Aufgabenstellung.txt. Ersetze jedes
//! todo!() durch deinen Code. Prüfen mit:  ./pruefen.sh abschluss
#![allow(unused_variables, unused_imports)]

use std::collections::HashMap;
use std::fmt;
use std::thread;

/// Eine Textquelle, zum Beispiel eine Datei oder eine Webseite.
pub trait Quelle: Send + Sync {
    fn name(&self) -> &str;
    fn text(&self) -> Result<String, String>;
}

/// Eine Quelle ließ sich nicht lesen.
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

/// Aufgabe 1: Wörter zählen.
pub fn zaehle(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// Aufgabe 2: Die n häufigsten Wörter.
pub fn haeufigste(anzahl: &HashMap<String, usize>, n: usize) -> Vec<String> {
    todo!()
}

/// Aufgabe 3: Mehrere Quellen nebenläufig zählen.
pub fn zaehle_quellen(quellen: &[Box<dyn Quelle>]) -> Result<HashMap<String, usize>, QuellFehler> {
    todo!()
}
