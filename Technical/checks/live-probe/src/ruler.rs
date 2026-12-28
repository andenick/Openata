//! Texts whose last visible sign tells how many signs fit: 1 to 9, then A for ten, 1 to 9, B for twenty.

fn sign(n: usize) -> char {
    match n % 10 {
        0 => (b'A' + (n / 10 - 1) as u8) as char,
        ones => (b'0' + ones as u8) as char,
    }
}

/// `start`, filled up with signs that count, `len` signs long.
pub fn fill(start: &str, len: usize) -> String {
    let n = start.chars().count();
    start.chars().chain((n + 1..).map(sign)).take(len).collect()
}

#[test]
fn the_last_sign_tells_the_length() {
    assert_eq!(fill("37 ", 24), "37 456789A123456789B1234");
    assert_eq!(fill("37 ", 4), "37 4");
    assert_eq!(fill("Openata Probe 128 ", 50), "Openata Probe 128 9B123456789C123456789D123456789E");
    assert_eq!(fill("Name ", 3), "Nam");
}
