use super::valid_counter;

const COUNTER: &str =
    "https://github.com/sunrise-org/sunrise-mods/releases/download/collection-installs/Qm4tZ81c";

#[test]
fn accepts_the_collections_own_counter() {
    assert!(valid_counter("Qm4tZ81c", COUNTER));
}

#[test]
fn refuses_another_collections_counter() {
    assert!(!valid_counter("Zz9yX87w", COUNTER));
    assert!(!valid_counter("Qm4tZ81", COUNTER));
}

#[test]
fn refuses_another_host_or_plain_http() {
    let host = COUNTER.replace("https://github.com/", "https://example.com/");
    assert!(!valid_counter("Qm4tZ81c", &host));
    let lookalike = COUNTER.replace("github.com/", "github.com.example.com/");
    assert!(!valid_counter("Qm4tZ81c", &lookalike));
    let http = COUNTER.replace("https://", "http://");
    assert!(!valid_counter("Qm4tZ81c", &http));
}

#[test]
fn refuses_whitespace_and_odd_paths() {
    let space = COUNTER.replace("sunrise-mods", "sunrise mods");
    assert!(!valid_counter("Qm4tZ81c", &space));
    assert!(!valid_counter("Qm4tZ81c", &format!("{COUNTER}\n")));
    assert!(!valid_counter("Qm4tZ81c", &format!(" {COUNTER}")));
    let deep = COUNTER.replace("sunrise-org/", "sunrise-org/extra/");
    assert!(!valid_counter("Qm4tZ81c", &deep));
    let long = COUNTER.replace("sunrise-mods", &"a".repeat(300));
    assert!(!valid_counter("Qm4tZ81c", &long));
}
