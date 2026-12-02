// Prüfung für Level 2. Nicht ändern: die Tests sind die Aufgabe.
use loesung_level2::*;

fn ungefaehr(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn aufgabe_2_1_person() {
    let mut p = Person::neu("Mia", 17);
    assert_eq!(
        p,
        Person {
            name: "Mia".to_string(),
            alter: 17
        }
    );
    assert!(!p.ist_erwachsen());
    p.altere();
    assert_eq!(p.alter, 18);
    assert!(p.ist_erwachsen());
}

#[test]
fn aufgabe_2_2_flaeche() {
    assert!(ungefaehr(
        Form::Kreis { radius: 1.0 }.flaeche(),
        std::f64::consts::PI
    ));
    assert!(ungefaehr(
        Form::Kreis { radius: 2.0 }.flaeche(),
        4.0 * std::f64::consts::PI
    ));
    assert!(ungefaehr(
        Form::Rechteck {
            breite: 3.0,
            hoehe: 4.0
        }
        .flaeche(),
        12.0
    ));
    assert!(ungefaehr(
        Form::Dreieck {
            grundseite: 3.0,
            hoehe: 4.0
        }
        .flaeche(),
        6.0
    ));
}

#[test]
fn aufgabe_2_3_lies_alter() {
    assert_eq!(lies_alter("42"), Ok(42));
    assert_eq!(lies_alter("  7 "), Ok(7));
    assert_eq!(lies_alter("0"), Ok(0));
    assert_eq!(lies_alter("   "), Err(AlterFehler::Leer));
    assert_eq!(
        lies_alter(" zwölf "),
        Err(AlterFehler::KeineZahl("zwölf".to_string()))
    );
    assert_eq!(lies_alter("-3"), Err(AlterFehler::Negativ(-3)));
}

#[test]
fn aufgabe_2_4_summe_alter() {
    assert_eq!(summe_alter(&["10", "20", " 12"]), Ok(42));
    assert_eq!(summe_alter(&[]), Ok(0));
    assert_eq!(
        summe_alter(&["10", "x", "-1"]),
        Err(AlterFehler::KeineZahl("x".to_string()))
    );
    assert_eq!(
        summe_alter(&["10", "-1", "x"]),
        Err(AlterFehler::Negativ(-1))
    );
}
