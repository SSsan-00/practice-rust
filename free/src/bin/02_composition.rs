fn add_one(x: i32) -> i32 {
    x + 1
}

fn double(x: i32) -> i32 {
    x * 2
}

fn compose(f: fn(i32) -> i32, g: fn(i32) -> i32) -> impl Fn(i32) -> i32 {
    |_x: i32| -> i32 { todo!() }
}

fn main() {
    let composed = compose(add_one, double);

    assert_eq!(composed(3), 8);
    assert_eq!(composed(0), 2);
    assert_eq!(composed(-3), -4);

    println!("success!");
}

fn apply(f: fn(i32) -> i32, g: fn(i32) -> i32, x: i32) -> i32 {
    let intermediate = f(x);

    g(intermediate)
}
