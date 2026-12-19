pub fn admit(n: u8) -> Option<u8> {
    n.checked_add(1)
}

#[test]
fn all_inputs() {
    for n in 0..=u8::MAX {
        let expected = if n == 255 { None } else { Some(n + 1) };
        assert_eq!(admit(n), expected);
    }
}
