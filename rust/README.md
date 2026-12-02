# Rust-Workshop

[![Prüfung](https://github.com/Dschonas04/workshop/actions/workflows/rust.yml/badge.svg)](https://github.com/Dschonas04/workshop/actions/workflows/rust.yml)
[![Lizenz: CC BY-SA 4.0](https://img.shields.io/badge/Lizenz-CC%20BY--SA%204.0-lightgrey.svg)](../LICENSE)
[![Code: MIT](https://img.shields.io/badge/Code-MIT-blue.svg)](../LICENSE-CODE)

Rust in vier Leveln, geprüft von `cargo test` -- also mit demselben
Werkzeug, mit dem in Rust wirklich gearbeitet wird.

## Aufbau

Der Ordner ist ein Cargo-Workspace, jedes Level ist ein eigenes Paket:

| Datei                  | Zweck                                         |
| ---------------------- | --------------------------------------------- |
| `theorie.txt`          | Konzepte lesen und verstehen                  |
| `Aufgabenstellung.txt` | was zu tun ist, in Worten                     |
| `src/lib.rs`           | deine Lösung -- die Signaturen stehen schon da, ersetze jedes `todo!()` |
| `tests/pruefung.rs`    | die Tests. **Nicht ändern**, sie sind die Aufgabe |

Die Musterlösungen liegen gesammelt in [`Loesungen/`](Loesungen/) und
werden von denselben Tests geprüft. Wer nachsieht, bevor er es versucht
hat, betrügt sich selbst -- der Test sagt dir vorher schon genau, was
fehlt.

`todo!()` sorgt dafür, dass alles von Anfang an übersetzt: der Test
läuft an, stößt auf `todo!()` und meldet „not yet implemented“. Eine
leere Funktion mit falschem Rückgabetyp würde dagegen gar nicht erst
übersetzen, und die Fehlermeldung hätte nichts mit der Aufgabe zu tun.

## Los geht es

```bash
./pruefen.sh             # alle Level
./pruefen.sh 2           # nur Level 2
./pruefen.sh abschluss   # die Abschlussaufgabe
./pruefen.sh --loesung   # prüft die Musterlösungen, muss grün sein
```

Oder direkt mit Cargo:

```bash
cargo test -p uebung_level1                    # ein Level
cargo test -p uebung_level1 aufgabe_1_3        # ein einzelner Test
cargo test -p uebung_level2 -- --nocapture     # mit Ausgaben aus println!
```

## Level

| Level                                   | Thema                                               |
| --------------------------------------- | --------------------------------------------------- |
| [Level 1](level1_grundlagen/)           | Werte, Funktionen, match, Option, Besitz und Ausleihen, Text |
| [Level 2](level2_typen/)                | Structs, Methoden, Enums, Result, eigene Fehler, `?` |
| [Level 3](level3_traits/)               | Traits, Generics, Lebensdauern, Iteratoren, Closures |
| [Level 4](level4_nebenlaeufigkeit/)     | Box, Rc/RefCell, Threads, Arc/Mutex, Kanäle; Ausblick auf async und unsafe |
| [Abschluss](abschluss/)                 | ein Wortzähler über mehrere Quellen, nebenläufig    |

## Warum der Compiler hier mitprüft

In Go fängt der Race-Detector Datenwettläufe zur Laufzeit. In Rust
lassen sie sich gar nicht erst übersetzen: wer `Rc` oder eine
`&mut`-Referenz an einen zweiten Thread geben will, bekommt einen
Fehler beim Bauen. Level 4 und der Abschluss sind so angelegt, dass du
das selbst erlebst. Die Fehlermeldungen von `rustc` sind ausführlich und
schlagen meist schon die Lösung vor, es lohnt sich, sie ganz zu lesen.

## Voraussetzungen

Rust 1.80 oder neuer mit Cargo, am einfachsten über
[rustup](https://rustup.rs). Prüfen mit `cargo --version`. Für
`./pruefen.sh --loesung` zusätzlich Clippy (`rustup component add clippy`).

## Mitmachen

Fehler gefunden oder eine Idee für eine Aufgabe? Siehe
[CONTRIBUTING.md](CONTRIBUTING.md).

## Lizenz

Die Workshoptexte (Theorie, Aufgabenstellungen, README) stehen unter
[CC BY-SA 4.0](../LICENSE): frei nutzbar und veränderbar, mit Namensnennung
und unter gleichen Bedingungen. Der Code (Übungen, Tests, Musterlösungen,
Prüfer) steht unter der [MIT-Lizenz](../LICENSE-CODE).
