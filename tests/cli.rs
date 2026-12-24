use std::fs;
use std::process::{Command, Output};

/// Runs loc with `home` as its home directory, so a loc-mapping.txt on the
/// machine running the tests doesn't change what they see.
fn run(dir: &str, args: &[&str], home: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_loc"))
        .args(args)
        .current_dir(dir)
        .env("HOME", home)
        .env_remove("USERPROFILE")
        .stdin(std::process::Stdio::null())
        .output()
        .expect("failed to run loc")
}

const EMPTY_HOME: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/empty_home");

fn loc(dir: &str, args: &[&str]) -> String {
    let output = run(dir, args, EMPTY_HOME);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

/// A project with files loc doesn't know, and a home directory for it.
fn custom_project(name: &str) -> (String, String) {
    let base = format!("{}/{}", env!("CARGO_TARGET_TMPDIR"), name);
    let _ = fs::remove_dir_all(&base);
    let dir = format!("{}/project", base);
    let home = format!("{}/home", base);
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(format!("{}/.config", home)).unwrap();
    fs::write(format!("{}/a.circom", dir), "pragma circom 2.0.0;\n// comment\n/* block */\ntemplate A() {}\n").unwrap();
    fs::write(format!("{}/Makefile.PL", dir), "all:\n\techo hi\n").unwrap();
    (dir, home)
}

fn csv(out: &Output) -> String {
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout.clone()).unwrap()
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

#[test]
fn map_counts_unknown_extension_as_language() {
    let (dir, home) = custom_project("map_flag");
    assert_eq!(csv(&run(&dir, &["--csv", "."], &home)), "language,files,lines,blank,comment,code\n\
                                                       Makefile,1,2,0,0,2\n");
    assert_eq!(csv(&run(&dir, &["--csv", "--map", ".CIRCOM=c", "."], &home)),
               "language,files,lines,blank,comment,code\n\
                C,1,4,0,2,2\n\
                Makefile,1,2,0,0,2\n");
}

#[test]
fn map_leaves_special_file_names_alone() {
    let (dir, home) = custom_project("map_special_names");
    let out = csv(&run(&dir, &["--csv", "--map", "pl=Prolog", "."], &home));
    assert!(out.contains("\nMakefile,1,"), "{}", out);
}

#[test]
fn map_rejects_unknown_language() {
    let (dir, home) = custom_project("map_unknown_language");
    let out = run(&dir, &["--map", "circom=pyhton", "."], &home);
    assert!(!out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stderr),
               "Error: unknown language in --map circom=pyhton, perhaps you meant 'Python'?\n");
    assert!(out.stdout.is_empty());
}

#[test]
fn config_file_maps_extensions_and_map_wins() {
    let (dir, home) = custom_project("map_config_file");
    fs::write(format!("{}/.config/loc-mapping.txt", home), ".circom C\n").unwrap();
    let out = csv(&run(&dir, &["--csv", "."], &home));
    assert!(out.contains("\nC,1,4,0,2,2\n"), "{}", out);
    let out = csv(&run(&dir, &["--csv", "--map", "circom=Plain Text", "."], &home));
    assert!(out.contains("\nPlain Text,1,4,0,0,4\n"), "{}", out);
}

#[test]
fn files_reports_skipped_extensions() {
    let (dir, home) = custom_project("map_skipped");
    fs::write(format!("{}/logo.png", dir), b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR").unwrap();
    let out = run(&dir, &["--files", "."], &home);
    assert_eq!(String::from_utf8_lossy(&out.stderr),
               "loc: skipped 1 file with unknown extensions: .circom (1). \
                Use --map EXT=LANG to count them.\n");
    let out = run(&dir, &["."], &home);
    assert!(out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn f_is_short_for_files() {
    assert_eq!(loc("tests/data", &["-f", "nested.py"]), loc("tests/data", &["--files", "nested.py"]));
}

#[test]
fn include_and_exclude_take_one_regex_each() {
    // The target after a regex is a target, not a second regex.
    assert_eq!(loc(".", &["--csv", "--include", "nested", "tests/data"]),
               loc("tests/data", &["--csv", "nested.c", "nested-comments.hs", "nested.py", "nested.rs",
                                   "nested.vue"]));
    // Several regexes are given by repeating the flag.
    assert_eq!(loc(".", &["--csv", "--exclude", r"\.(rs|hs)$", "--exclude", r"\.vue$", "--include", "nested",
                          "tests/data"]),
               loc("tests/data", &["--csv", "nested.c", "nested.py"]));
}
