trait Greet {
    fn greet(&self) -> String;
}
struct User { name: String }
impl Greet for User {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name)
    }
}
