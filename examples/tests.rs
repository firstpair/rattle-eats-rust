#[allow(dead_code)]
mod app {
    include!("counter/src/main.rs");

    #[test]
    fn boundary_cases() {
        assert_eq!(count(&[], "tea"), 0);
        assert_eq!(count(&["tea"], "tea"), 1);
        assert_eq!(count(&["tea", "coffee", "tea"], "tea"), 2);
        assert_eq!(count(&["Tea", "tea!"], "tea"), 0);
    }

    #[test]
    fn every_short_ticket_stream() {
        for n in 0..=8 {
            for mask in 0usize..(1 << n) {
                let words: Vec<_> = (0..n)
                    .map(|i| if mask & (1 << i) == 0 { "tea" } else { "coffee" })
                    .collect();
                let expected = mask.count_ones() as usize;
                assert_eq!(count(&words, "coffee"), expected);
                assert_eq!(count(&words, "tea"), n - expected);
                assert_eq!(count(&words, "milk"), 0);
                for k in 0..=n {
                    let (a, b) = words.split_at(k);
                    assert_eq!(count(a, "tea") + count(b, "tea"), n - expected);
                }
            }
        }
    }
}
