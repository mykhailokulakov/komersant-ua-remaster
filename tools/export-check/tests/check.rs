use export_check::{rust_faults, toml_faults};

const SOURCE: &str = "//! inner\n/// outer\nfn f(a: u8) -> u8 {\n    // SAFETY: planted\n    let s = \"// kept\"; /* a /* nested */ b */\n    a + 1 // trailing\n}\n";
const STRIPPED: &str = "fn f(a: u8) -> u8 {\n    let s = \"// kept\";\n    a + 1\n}\n";

#[test]
fn a_correctly_stripped_file_passes() {
    assert_eq!(rust_faults(SOURCE, STRIPPED), Vec::<String>::new());
}

#[test]
fn a_comment_left_is_found_where_it_starts() {
    let left = STRIPPED.replace("a + 1", "a + 1 // SAFETY: left");
    assert_eq!(rust_faults(SOURCE, &left), ["3:11: text outside every token, a comment"]);
    let block = STRIPPED.replace("let s", "/* left */ let s");
    assert_eq!(rust_faults(SOURCE, &block), ["2:5: text outside every token, a comment"]);
}

#[test]
fn a_doc_comment_left_is_found() {
    let left = format!("/// left\n{STRIPPED}");
    assert_eq!(rust_faults(SOURCE, &left), ["a doc comment is left"]);
}

#[test]
fn a_changed_token_is_found() {
    assert_eq!(rust_faults(SOURCE, &STRIPPED.replace("a + 1", "a + 2")), ["its tokens differ from the source's without comments"]);
    let joined = rust_faults("fn g(mut a: u8) { a +/* c */= 1; }", "fn g(mut a: u8) { a += 1; }");
    assert_eq!(joined, ["its tokens differ from the source's without comments"]);
    assert_eq!(rust_faults("fn g(mut a: u8) { a +/* c */= 1; }", "fn g(mut a: u8) { a + = 1; }"), Vec::<String>::new());
}

#[test]
fn toml_comments_are_found_and_strings_kept() {
    let source = "# head\n[package]\nname = \"a#b\"  # trailing\n\n# alone\nv = 1\n";
    assert_eq!(toml_faults(source, "[package]\nname = \"a#b\"\n\nv = 1\n"), Vec::<String>::new());
    assert_eq!(toml_faults(source, "[package]\nname = \"a#b\" # left\nv = 1\n"), ["byte 23: a comment"]);
    assert_eq!(toml_faults(source, "[package]\nname = \"ab\"\nv = 1\n"), ["its tokens differ from the source's without comments"]);
    assert_eq!(toml_faults(source, "[package] name = \"a#b\"\nv = 1\n"), ["its tokens differ from the source's without comments"]);
}
