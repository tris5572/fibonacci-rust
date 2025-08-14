fn main() {
    let start = std::time::Instant::now();
    let _fib = fibonacci(44);
    let duration = start.elapsed();

    println!("{}ms", duration.as_millis());
    // println!("{}", fib);
}

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}
