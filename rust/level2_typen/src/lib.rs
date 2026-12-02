//! Level 2 -- deine Übung.
//!
//! Die Aufgabenstellung steht in Aufgabenstellung.txt. Ersetze jedes
//! todo!() durch deinen Code. Prüfen mit:  ./pruefen.sh 2
#![allow(unused_variables)]

/// AUFGABE 2.1
#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    pub name: String,
    pub alter: u32,
}

impl Person {
    /// Legt eine Person an.
    pub fn neu(name: &str, alter: u32) -> Person {
        todo!()
    }

    /// Wahr ab 18.
    pub fn ist_erwachsen(&self) -> bool {
        todo!()
    }

    /// Erhöht das Alter um eins.
    pub fn altere(&mut self) {
        todo!()
    }
}

/// AUFGABE 2.2
#[derive(Debug, Clone, PartialEq)]
pub enum Form {
    Kreis { radius: f64 },
    Rechteck { breite: f64, hoehe: f64 },
    Dreieck { grundseite: f64, hoehe: f64 },
}

impl Form {
    /// Fläche der Form.
    pub fn flaeche(&self) -> f64 {
        todo!()
    }
}

/// AUFGABE 2.3
#[derive(Debug, Clone, PartialEq)]
pub enum AlterFehler {
    Leer,
    KeineZahl(String),
    Negativ(i64),
}

/// Wandelt Text in ein Alter, siehe Aufgabenstellung.
pub fn lies_alter(text: &str) -> Result<u32, AlterFehler> {
    todo!()
}

/// AUFGABE 2.4
/// Summe aller Alter, beim ersten Fehler dieser Fehler.
pub fn summe_alter(zeilen: &[&str]) -> Result<u32, AlterFehler> {
    todo!()
}
