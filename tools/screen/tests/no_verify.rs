#[allow(dead_code)]
#[path = "../../no_verify.rs"]
mod no_verify;

#[test]
fn only_one_skips_and_other_values_are_refused() {
    assert_eq!(no_verify::gate(Some("1")), Ok(true));
    assert_eq!(no_verify::gate(None), Ok(false));
    assert_eq!(no_verify::gate(Some("")), Ok(false));
    for v in ["0", "yes", "true", " 1", "1 "] {
        assert!(no_verify::gate(Some(v)).unwrap_err().contains(&format!("{v:?}")), "{v}");
    }
}
