fn main() {
    let v = vec![1, 2, 3, 4, 5];
    let evens: Vec<_> = v.iter().filter(|&&x| x % 2 == 0).collect();
    let sum: i32 = v.iter().sum();
    println!("{:?} {}", evens, sum);
}
