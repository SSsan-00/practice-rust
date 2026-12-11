fn identity<T>(x: T) -> T {
    x
}

fn main() {
    assert_eq!(identity(42), 42);
    assert_eq!(identity(0), 0);
    assert_eq!(identity(-10), -10);
    assert_eq!(identity(3.14), 3.14);
    assert_eq!(identity(true), true);
    assert_eq!(identity("Hello"), "Hello");
    assert_eq!(identity(String::from("Rust")), String::from("Rust"));
    assert_eq!(identity(vec![1, 2, 3]), vec![1, 2, 3]);

    println!("success!");
}
