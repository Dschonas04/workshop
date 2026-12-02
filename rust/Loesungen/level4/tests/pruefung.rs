// Prüfung für Level 4. Nicht ändern: die Tests sind die Aufgabe.
use loesung_level4::*;

use std::rc::Rc;

fn zahl(n: i64) -> Box<Ausdruck> {
    Box::new(Ausdruck::Zahl(n))
}

#[test]
fn aufgabe_4_1_auswerten() {
    assert_eq!(Ausdruck::Zahl(7).auswerten(), 7);
    // (2 + 3) * 4
    let a = Ausdruck::Mal(Box::new(Ausdruck::Plus(zahl(2), zahl(3))), zahl(4));
    assert_eq!(a.auswerten(), 20);
    // 2 + 3 * -4
    let b = Ausdruck::Plus(zahl(2), Box::new(Ausdruck::Mal(zahl(3), zahl(-4))));
    assert_eq!(b.auswerten(), -10);
}

#[test]
fn aufgabe_4_2_geteilte_liste() {
    let (a, b) = geteilte_liste();
    assert!(a.borrow().is_empty());
    a.borrow_mut().push("eins".to_string());
    b.borrow_mut().push("zwei".to_string());
    assert_eq!(*a.borrow(), vec!["eins".to_string(), "zwei".to_string()]);
    assert_eq!(*a.borrow(), *b.borrow());
    assert!(
        Rc::ptr_eq(&a, &b),
        "beide Griffe müssen auf dieselbe Liste zeigen"
    );
    assert_eq!(Rc::strong_count(&a), 2);
}

#[test]
fn aufgabe_4_3_summe_parallel() {
    let zahlen: Vec<u64> = (1..=10_000).collect();
    for teile in [1, 2, 3, 7, 64] {
        assert_eq!(
            summe_parallel(&zahlen, teile),
            50_005_000,
            "bei {teile} Teilen"
        );
    }
    assert_eq!(summe_parallel(&[], 4), 0);
    assert_eq!(summe_parallel(&[5, 6], 10), 11);
}

#[test]
fn aufgabe_4_4_zaehle_gemeinsam() {
    assert_eq!(zaehle_gemeinsam(1, 10), 10);
    assert_eq!(zaehle_gemeinsam(8, 10_000), 80_000);
    assert_eq!(zaehle_gemeinsam(0, 5), 0);
}

#[test]
fn aufgabe_4_5_quadrate_ueber_kanal() {
    assert_eq!(quadrate_ueber_kanal(5), vec![0, 1, 4, 9, 16]);
    assert_eq!(quadrate_ueber_kanal(0), Vec::<u64>::new());
    let viele = quadrate_ueber_kanal(200);
    assert_eq!(viele.len(), 200);
    assert_eq!(viele[199], 199 * 199);
}
