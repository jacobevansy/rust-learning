fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 moved
    // println!("{}", s1); // error
    println!("{}", s2);
}
