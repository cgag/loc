use std::process::Command;

fn loc(dir: &str, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_loc"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run loc");
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

fn loc_files(dir: &str, target: &str) -> Vec<String> {
    loc(dir, &["--files", target]).lines().map(String::from).collect()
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

#[test]
fn json_summary() {
    assert_eq!(loc("tests/data", &["--json", "nested.py", "nested.c"]), r#"{
  "languages": [
    {"language": "C", "files": 1, "lines": 6, "blank": 0, "comment": 4, "code": 2},
    {"language": "Python", "files": 1, "lines": 4, "blank": 0, "comment": 3, "code": 1}
  ],
  "total": {"files": 2, "lines": 10, "blank": 0, "comment": 7, "code": 3}
}
"#);
}

#[test]
fn json_files() {
    assert_eq!(loc("tests", &["--json", "--files", "./data/nested.py"]), r#"{
  "languages": [
    {"language": "Python", "files": 1, "lines": 4, "blank": 0, "comment": 3, "code": 1}
  ],
  "files": [
    {"path": "data/nested.py", "language": "Python", "lines": 4, "blank": 0, "comment": 3, "code": 1}
  ],
  "total": {"files": 1, "lines": 4, "blank": 0, "comment": 3, "code": 1}
}
"#);
}

#[test]
fn csv_summary_follows_sort() {
    // By code, Python would come first.
    assert_eq!(loc("tests/data", &["--csv", "--sort", "blank", "triple_strings.py", "latin1.c"]),
               "language,files,lines,blank,comment,code\n\
                C,1,8,1,4,3\n\
                Python,1,14,0,4,10\n");
}

#[test]
fn csv_files() {
    assert_eq!(loc("tests/data", &["--csv", "--files", "nested.py", "nested.c"]),
               "path,language,lines,blank,comment,code\n\
                nested.c,C,6,0,4,2\n\
                nested.py,Python,4,0,3,1\n");
}

#[cfg(unix)]
#[test]
fn json_and_csv_escape_paths() {
    let dir = concat!(env!("CARGO_TARGET_TMPDIR"), "/escape_paths");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(format!("{}/a \"b\", c\\d.py", dir), "x = 1\n").unwrap();

    let json = loc(dir, &["--json", "--files"]);
    assert!(json.contains(r#"{"path": "a \"b\", c\\d.py", "language": "Python""#), "{}", json);
    let csv = loc(dir, &["--csv", "--files"]);
    assert!(csv.contains("\n\"a \"\"b\"\", c\\d.py\",Python,1,0,0,1\n"), "{}", csv);
}

#[test]
fn table_shows_share_of_code() {
    assert_eq!(loc("tests/data", &["nested.py", "nested.c"]), "\
--------------------------------------------------------------------------------
 Language          Files      Lines      Blank    Comment       Code     % Code
--------------------------------------------------------------------------------
 C                     1          6          0          4          2      66.7%
 Python                1          4          0          3          1      33.3%
--------------------------------------------------------------------------------
 Total                 2         10          0          7          3     100.0%
--------------------------------------------------------------------------------
");
}

#[test]
fn table_share_follows_sort() {
    assert_eq!(loc("tests/data", &["--sort", "files", "nested.py", "docstring.py", "nested.c"]), "\
--------------------------------------------------------------------------------
 Language          Files      Lines      Blank    Comment       Code    % Files
--------------------------------------------------------------------------------
 Python                2         13          1          7          5      66.7%
 C                     1          6          0          4          2      33.3%
--------------------------------------------------------------------------------
 Total                 3         19          1         11          7     100.0%
--------------------------------------------------------------------------------
");
}

#[test]
fn table_share_of_files_rows() {
    assert_eq!(loc("tests/data", &["--files", "--sort", "comment", "trailing.py", "nested.py"]), "\
--------------------------------------------------------------------------------
 Language          Files      Lines      Blank    Comment       Code  % Comment
--------------------------------------------------------------------------------
--------------------------------------------------------------------------------
 Python                2         10          0          3          7     100.0%
--------------------------------------------------------------------------------
|nested.py                        4          0          3          1     100.0%
|trailing.py                      6          0          0          6       0.0%
");
}

#[test]
fn table_share_of_empty_column() {
    let out = loc("tests/data", &["--sort", "blank", "nested.py", "nested.c"]);
    let total = out.lines().find(|l| l.starts_with(" Total")).unwrap();
    assert!(total.ends_with(" -"), "{}", out);
}
