// Lifetimes are not char literals.
fn first<'a>(s: &'a str) -> &'a str {
    let pattern = "*/ and /*";
    let q = '"'; let b = b'\''; /* comment */
    if s.starts_with("/*") { return &s[2..]; }
    s
}
