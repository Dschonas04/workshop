//! Level 4 -- deine Übung.
//!
//! Die Aufgabenstellung steht in Aufgabenstellung.txt. Ersetze jedes
//! todo!() durch deinen Code. Prüfen mit:  ./pruefen.sh 4
#![allow(unused_variables, unused_imports)]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

/// AUFGABE 4.1
#[derive(Debug, Clone, PartialEq)]
pub enum Ausdruck {
    Zahl(i64),
    Plus(Box<Ausdruck>, Box<Ausdruck>),
    Mal(Box<Ausdruck>, Box<Ausdruck>),
}

impl Ausdruck {
    /// Rechnet den Baum aus.
    pub fn auswerten(&self) -> i64 {
        todo!()
    }
}

/// Eine Liste mit mehreren Besitzern, die sich ändern lässt.
pub type Geteilt = Rc<RefCell<Vec<String>>>;

/// AUFGABE 4.2
/// Zwei Griffe auf dieselbe, anfangs leere Liste.
pub fn geteilte_liste() -> (Geteilt, Geteilt) {
    todo!()
}

/// AUFGABE 4.3
/// Summe über teile Threads.
pub fn summe_parallel(zahlen: &[u64], teile: usize) -> u64 {
    todo!()
}

/// AUFGABE 4.4
/// threads Threads erhöhen einen gemeinsamen Zähler je-mal.
pub fn zaehle_gemeinsam(threads: usize, je: usize) -> usize {
    todo!()
}

/// AUFGABE 4.5
/// Je Zahl ein Thread, Quadrate über einen Kanal, sortiert zurück.
pub fn quadrate_ueber_kanal(n: u64) -> Vec<u64> {
    todo!()
}
