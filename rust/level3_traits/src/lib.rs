//! Level 3 -- deine Übung.
//!
//! Die Aufgabenstellung steht in Aufgabenstellung.txt. Ersetze jedes
//! todo!() durch deinen Code. Prüfen mit:  ./pruefen.sh 3
#![allow(unused_variables)]

/// AUFGABE 3.1
pub trait Beschreibung {
    fn beschreibe(&self) -> String;

    /// Vorgabe: höchstens zehn Zeichen, mit "..." wenn gekürzt.
    fn kurz(&self) -> String {
        let voll = self.beschreibe();
        if voll.chars().count() <= 10 {
            voll
        } else {
            let anfang: String = voll.chars().take(10).collect();
            format!("{anfang}...")
        }
    }
}

pub struct Buch {
    pub titel: String,
    pub autor: String,
}

pub struct Film {
    pub titel: String,
    pub minuten: u32,
}

impl Beschreibung for Buch {
    fn beschreibe(&self) -> String {
        todo!()
    }
}

impl Beschreibung for Film {
    fn beschreibe(&self) -> String {
        todo!()
    }
}

/// AUFGABE 3.2
pub fn groesstes<T: PartialOrd + Copy>(werte: &[T]) -> Option<T> {
    todo!()
}

/// AUFGABE 3.3
pub fn laengstes<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

/// AUFGABE 3.4
pub fn gerade_quadrate(zahlen: &[i32]) -> Vec<i32> {
    todo!()
}

/// AUFGABE 3.5
pub fn anwenden<F: Fn(i32) -> i32>(werte: &[i32], f: F) -> Vec<i32> {
    todo!()
}

/// AUFGABE 3.6
pub fn zaehler() -> impl FnMut() -> u32 {
    // Ersetze todo!() durch eine Closure, die 1, 2, 3, ... liefert.
    #[allow(unreachable_code)]
    || -> u32 { todo!() }
}
