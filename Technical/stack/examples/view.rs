//! cargo run -p openata-stack --example view -- [output.png]
fn main() {
    let file = std::env::args().nth(1).unwrap_or_else(|| "fx-stack.png".into());
    let path = std::path::absolute(file).unwrap();
    let saved = ct_test::screenshot(
        openata_stack::plugins()[0],
        Some("Studio path"),
        true,
        path.to_str().unwrap(),
    );
    println!("{}", saved.display());
}
