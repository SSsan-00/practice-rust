fn identity(x: i32) -> i32 {
    x
}

fn main() {
    assert_eq!(identity(42), 42);
    assert_eq!(identity(0), 0);
    assert_eq!(identity(-10), -10);

    println!("success!");
}
