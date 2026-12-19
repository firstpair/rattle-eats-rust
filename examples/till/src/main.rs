fn main() {
    let mut cups = 254u8;
    for _ in 0..2 {
        match quota::admit(cups) {
            Some(n) => {
                cups = n;
                println!("accepted {}", cups);
            }
            None => println!("full"),
        }
    }
}
