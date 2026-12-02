//! Level 4 -- Musterlösung.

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
    pub fn auswerten(&self) -> i64 {
        match self {
            Ausdruck::Zahl(n) => *n,
            Ausdruck::Plus(a, b) => a.auswerten() + b.auswerten(),
            Ausdruck::Mal(a, b) => a.auswerten() * b.auswerten(),
        }
    }
}

pub type Geteilt = Rc<RefCell<Vec<String>>>;

/// AUFGABE 4.2
/// Rc::clone kopiert nur den Zeiger, die Liste gibt es einmal.
pub fn geteilte_liste() -> (Geteilt, Geteilt) {
    let a = Rc::new(RefCell::new(Vec::new()));
    let b = Rc::clone(&a);
    (a, b)
}

/// AUFGABE 4.3
/// Stückgröße aufrunden, damit es höchstens teile Stücke werden.
/// thread::scope erlaubt, zahlen auszuleihen statt zu kopieren.
pub fn summe_parallel(zahlen: &[u64], teile: usize) -> u64 {
    if zahlen.is_empty() {
        return 0;
    }
    let groesse = zahlen.len().div_ceil(teile.max(1));
    thread::scope(|s| {
        let griffe: Vec<_> = zahlen
            .chunks(groesse)
            .map(|stueck| s.spawn(move || stueck.iter().sum::<u64>()))
            .collect();
        griffe.into_iter().map(|g| g.join().unwrap()).sum()
    })
}

/// AUFGABE 4.4
pub fn zaehle_gemeinsam(threads: usize, je: usize) -> usize {
    let zaehler = Arc::new(Mutex::new(0));
    let griffe: Vec<_> = (0..threads)
        .map(|_| {
            let z = Arc::clone(&zaehler);
            thread::spawn(move || {
                for _ in 0..je {
                    *z.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for g in griffe {
        g.join().unwrap();
    }
    let stand = *zaehler.lock().unwrap();
    stand
}

/// AUFGABE 4.5
/// Der eigene Sender muss weg (drop), sonst wartet die Schleife über
/// den Empfänger ewig.
pub fn quadrate_ueber_kanal(n: u64) -> Vec<u64> {
    let (sender, empfaenger) = mpsc::channel();
    for i in 0..n {
        let s = sender.clone();
        thread::spawn(move || s.send(i * i).unwrap());
    }
    drop(sender);
    let mut alle: Vec<u64> = empfaenger.iter().collect();
    alle.sort_unstable();
    alle
}
