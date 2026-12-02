//! Level 2 -- Musterlösung.

/// AUFGABE 2.1
#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    pub name: String,
    pub alter: u32,
}

impl Person {
    pub fn neu(name: &str, alter: u32) -> Person {
        Person {
            name: name.to_string(),
            alter,
        }
    }

    pub fn ist_erwachsen(&self) -> bool {
        self.alter >= 18
    }

    pub fn altere(&mut self) {
        self.alter += 1;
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
    pub fn flaeche(&self) -> f64 {
        match self {
            Form::Kreis { radius } => std::f64::consts::PI * radius * radius,
            Form::Rechteck { breite, hoehe } => breite * hoehe,
            Form::Dreieck { grundseite, hoehe } => grundseite * hoehe / 2.0,
        }
    }
}

/// AUFGABE 2.3
#[derive(Debug, Clone, PartialEq)]
pub enum AlterFehler {
    Leer,
    KeineZahl(String),
    Negativ(i64),
}

/// Erst als i64 lesen, damit negative Zahlen als solche erkannt werden
/// und nicht als "keine Zahl" durchfallen.
pub fn lies_alter(text: &str) -> Result<u32, AlterFehler> {
    let t = text.trim();
    if t.is_empty() {
        return Err(AlterFehler::Leer);
    }
    let zahl: i64 = t
        .parse()
        .map_err(|_| AlterFehler::KeineZahl(t.to_string()))?;
    if zahl < 0 {
        return Err(AlterFehler::Negativ(zahl));
    }
    Ok(zahl as u32)
}

/// AUFGABE 2.4
/// ? gibt den ersten Fehler sofort weiter.
pub fn summe_alter(zeilen: &[&str]) -> Result<u32, AlterFehler> {
    let mut summe = 0;
    for z in zeilen {
        summe += lies_alter(z)?;
    }
    Ok(summe)
}
