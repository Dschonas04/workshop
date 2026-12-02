// Prüfung für Level 3. Nicht ändern: die Tests sind die Aufgabe.
use loesung_level3::*;

#[test]
fn aufgabe_3_1_beschreibung() {
    let b = Buch {
        titel: "Momo".to_string(),
        autor: "Michael Ende".to_string(),
    };
    let f = Film {
        titel: "Metropolis".to_string(),
        minuten: 153,
    };
    assert_eq!(b.beschreibe(), "Momo von Michael Ende");
    assert_eq!(f.beschreibe(), "Metropolis (153 min)");
    assert_eq!(b.kurz(), "Momo von M...");
    // über den Trait, ohne den genauen Typ zu kennen
    let alles: Vec<Box<dyn Beschreibung>> = vec![Box::new(b), Box::new(f)];
    assert_eq!(alles.len(), 2);
    assert_eq!(alles[1].beschreibe(), "Metropolis (153 min)");
}

#[test]
fn aufgabe_3_2_groesstes() {
    assert_eq!(groesstes(&[3, 8, 1]), Some(8));
    assert_eq!(groesstes(&[2.5, -1.0, 9.75]), Some(9.75));
    assert_eq!(groesstes(&['a', 'z', 'q']), Some('z'));
    assert_eq!(groesstes::<i32>(&[]), None);
}

#[test]
fn aufgabe_3_3_laengstes() {
    assert_eq!(laengstes("Haus", "Garten"), "Garten");
    assert_eq!(laengstes("Tür", "Tor"), "Tür");
    assert_eq!(laengstes("Grüße", "Hallo"), "Grüße");
    let langes = String::from("Dachboden");
    let ergebnis;
    {
        let kurz = "Keller";
        ergebnis = laengstes(&langes, kurz);
    }
    assert_eq!(ergebnis, "Dachboden");
}

#[test]
fn aufgabe_3_4_gerade_quadrate() {
    assert_eq!(gerade_quadrate(&[1, 2, 3, 4, 5, 6]), vec![4, 16, 36]);
    assert_eq!(gerade_quadrate(&[-2, 7]), vec![4]);
    assert_eq!(gerade_quadrate(&[]), Vec::<i32>::new());
}

#[test]
fn aufgabe_3_5_anwenden() {
    assert_eq!(anwenden(&[1, 2, 3], |x| x * 10), vec![10, 20, 30]);
    let plus = 5;
    assert_eq!(anwenden(&[1, -1], |x| x + plus), vec![6, 4]);
}

#[test]
fn aufgabe_3_6_zaehler() {
    let mut a = zaehler();
    let mut b = zaehler();
    assert_eq!(a(), 1);
    assert_eq!(a(), 2);
    assert_eq!(b(), 1);
    assert_eq!(a(), 3);
}
