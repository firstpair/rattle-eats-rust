use std::collections::HashMap;

fn report(text: &str) -> Result<Vec<(&str, u8)>, &str> {
    let mut totals = HashMap::new();
    for word in text.split_whitespace() {
        let n = totals.entry(word).or_insert(0u8);
        *n = n.checked_add(1).ok_or(word)?;
    }
    let mut rows: Vec<_> = totals.into_iter().collect();
    rows.sort_unstable_by_key(|row| row.0);
    Ok(rows)
}

fn main() {
    match report("tea coffee tea") {
        Ok(rows) => {
            for (name, n) in rows {
                println!("{name} {n}");
            }
        }
        Err(name) => eprintln!("too many orders for {name}"),
    }
}

#[test]
fn exactly_one_byte() {
    assert_eq!(report(""), Ok(vec![]));
    assert_eq!(report("tea Coffee tea"), Ok(vec![("Coffee", 1), ("tea", 2)]));
    assert_eq!(report(&"tea ".repeat(255)), Ok(vec![("tea", 255)]));
    assert_eq!(report(&"tea ".repeat(256)), Err("tea"));
}
