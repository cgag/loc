use std::process::Command;

fn loc_files(dir: &str, target: &str) -> Vec<String> {
    let output = Command::new(env!("CARGO_BIN_EXE_loc"))
        .args(&["--files", target])
        .current_dir(dir)
        .output()
        .expect("failed to run loc");
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().lines().map(String::from).collect()
}

fn row<'a>(lines: &'a [String], start: &str) -> &'a str {
    lines.iter().find(|l| l.starts_with(start)).expect(start)
}

#[test]
fn files_shows_long_paths_in_full() {
    let lines = loc_files(".", "tests/data/escaped_docstring.py");
    let file = row(&lines, "|tests/data/escaped_docstring.py ");
    let lang = row(&lines, " Python ");
    // The numbers stay lined up with the language row's columns.
    assert_eq!(lang.len(), file.len());
    assert!(lines.iter().filter(|l| l.starts_with('-')).all(|l| l.len() == lang.len() + 1));
}

#[test]
fn files_keeps_80_columns_for_short_paths() {
    let lines = loc_files("tests/data", "nested.py");
    assert_eq!(80, lines[0].len());
    assert_eq!(row(&lines, " Python ").len(), row(&lines, "|nested.py ").len());
}

#[test]
fn files_drops_leading_dot_slash() {
    let lines = loc_files("tests", "./data/nested.py");
    row(&lines, "|data/nested.py ");
}
