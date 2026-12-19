fn count(words: &[&str], wanted: &str) -> usize {
    let mut hits = 0;
    for &word in words {
        if word == wanted {
            hits += 1;
        }
    }
    hits
}

fn main() {
    let tickets = ["tea", "coffee", "tea"];
    println!("tea: {}", count(&tickets, "tea"));
    println!("milk: {}", count(&tickets, "milk"));
}
