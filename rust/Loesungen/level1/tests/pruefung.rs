// Prüfung für Level 1. Nicht ändern: die Tests sind die Aufgabe.
use loesung_level1::*;

#[test]
fn aufgabe_1_1_addiere() {
    assert_eq!(addiere(2, 3), 5);
    assert_eq!(addiere(-4, 4), 0);
    assert_eq!(addiere(-2, -3), -5);
}

#[test]
fn aufgabe_1_2_groesster() {
    assert_eq!(groesster(&[3, 9, 2]), Some(9));
    assert_eq!(groesster(&[-5, -1, -7]), Some(-1));
    assert_eq!(groesster(&[42]), Some(42));
    assert_eq!(groesster(&[]), None);
}

#[test]
fn aufgabe_1_3_fizz() {
    assert_eq!(fizz(1), "1");
    assert_eq!(fizz(3), "Fizz");
    assert_eq!(fizz(10), "Buzz");
    assert_eq!(fizz(30), "FizzBuzz");
    assert_eq!(fizz(7), "7");
}

#[test]
fn aufgabe_1_4_zeichen() {
    assert_eq!(zeichen("Hallo"), 5);
    assert_eq!(zeichen("Grüße"), 5);
    assert_eq!(zeichen(""), 0);
    assert_eq!(zeichen("🦀"), 1);
}

#[test]
fn aufgabe_1_5_ergaenze() {
    let mut text = String::new();
    ergaenze(&mut text, "Hallo");
    assert_eq!(text, "Hallo");
    ergaenze(&mut text, "Welt");
    assert_eq!(text, "Hallo Welt");
}

#[test]
fn aufgabe_1_6_rechne() {
    assert_eq!(rechne(6, 3, '+'), Some(9));
    assert_eq!(rechne(6, 3, '-'), Some(3));
    assert_eq!(rechne(6, 3, '*'), Some(18));
    assert_eq!(rechne(6, 3, '/'), Some(2));
    assert_eq!(rechne(6, 0, '/'), None);
    assert_eq!(rechne(6, 3, '%'), None);
}
