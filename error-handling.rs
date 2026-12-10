use std::num::ParseIntError;
fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    s.parse::<i32>()
}
fn main() {
    match parse_number("42") {
        Ok(n) => println!("Parsed: {}", n),
        Err(e) => println!("Error: {}", e),
    }
}
