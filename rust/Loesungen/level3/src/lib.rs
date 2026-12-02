//! Level 3 -- Musterlösung.

/// AUFGABE 3.1
pub trait Beschreibung {
    fn beschreibe(&self) -> String;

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
        format!("{} von {}", self.titel, self.autor)
    }
}

impl Beschreibung for Film {
    fn beschreibe(&self) -> String {
        format!("{} ({} min)", self.titel, self.minuten)
    }
}

/// AUFGABE 3.2
/// PartialOrd statt Ord, damit auch f64 geht (NaN ist nicht vergleichbar,
/// deshalb gibt es für f64 kein max()).
pub fn groesstes<T: PartialOrd + Copy>(werte: &[T]) -> Option<T> {
    let mut iter = werte.iter().copied();
    let mut bester = iter.next()?;
    for w in iter {
        if w > bester {
            bester = w;
        }
    }
    Some(bester)
}

/// AUFGABE 3.3
pub fn laengstes<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.chars().count() > a.chars().count() {
        b
    } else {
        a
    }
}

/// AUFGABE 3.4
pub fn gerade_quadrate(zahlen: &[i32]) -> Vec<i32> {
    zahlen
        .iter()
        .filter(|z| *z % 2 == 0)
        .map(|z| z * z)
        .collect()
}

/// AUFGABE 3.5
pub fn anwenden<F: Fn(i32) -> i32>(werte: &[i32], f: F) -> Vec<i32> {
    werte.iter().map(|&w| f(w)).collect()
}

/// AUFGABE 3.6
/// move übernimmt stand in die Closure; jeder Aufruf von zaehler()
/// legt einen neuen Stand an.
pub fn zaehler() -> impl FnMut() -> u32 {
    let mut stand = 0;
    move || {
        stand += 1;
        stand
    }
}
