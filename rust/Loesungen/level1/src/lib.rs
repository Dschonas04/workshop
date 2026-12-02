//! Level 1 -- Musterlösung.

/// AUFGABE 1.1
pub fn addiere(a: i32, b: i32) -> i32 {
    a + b
}

/// AUFGABE 1.2
/// iter().max() liefert schon eine Option mit einer Referenz,
/// copied() macht daraus den Wert.
pub fn groesster(zahlen: &[i32]) -> Option<i32> {
    zahlen.iter().max().copied()
}

/// AUFGABE 1.3
/// match über ein Tupel deckt alle vier Fälle übersichtlich ab.
pub fn fizz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

/// AUFGABE 1.4
/// len() wären Bytes; chars() geht Unicode-Zeichen durch.
pub fn zeichen(text: &str) -> usize {
    text.chars().count()
}

/// AUFGABE 1.5
pub fn ergaenze(text: &mut String, wort: &str) {
    if !text.is_empty() {
        text.push(' ');
    }
    text.push_str(wort);
}

/// AUFGABE 1.6
/// checked_div gibt bei null None zurück, statt abzustürzen.
pub fn rechne(a: i32, b: i32, op: char) -> Option<i32> {
    match op {
        '+' => Some(a + b),
        '-' => Some(a - b),
        '*' => Some(a * b),
        '/' => a.checked_div(b),
        _ => None,
    }
}
