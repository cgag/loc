extern crate loc;

use std::fs;
use std::path::{Path, PathBuf};

use loc::Lang;
use loc::mapping::*;

#[test]
fn parse_config() {
    let entries = parse("# comment\n\
                         \n\
                         .pl Prolog /home/me/some project\n\
                         pl perl /home/me/other\n\
                         .pl Python /home/me/bad\n\
                         .rs Rust /home/me/bad\n\
                         .pl\n");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[&(PathBuf::from("/home/me/some project"), "pl".to_string())], Lang::Prolog);
    assert_eq!(entries[&(PathBuf::from("/home/me/other"), "pl".to_string())], Lang::Perl);
}

#[test]
fn format_line_round_trips() {
    let project = Path::new("/home/me/some project");
    let entries = parse(&format_line(project, "pl", Lang::Prolog));
    assert_eq!(entries[&(project.to_path_buf(), "pl".to_string())], Lang::Prolog);
}

#[test]
fn project_root_is_nearest_git_dir() {
    let base = fs::canonicalize(".").unwrap().join("tmp/test_project_root");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("repo/.git")).unwrap();
    fs::create_dir_all(base.join("repo/src")).unwrap();
    fs::write(base.join("repo/src/a.pl"), "").unwrap();
    fs::create_dir_all(base.join("plain")).unwrap();
    fs::write(base.join("plain/b.pl"), "").unwrap();

    let fallback = Path::new("/fallback");
    assert_eq!(project_root(&base.join("repo/src/a.pl"), fallback), base.join("repo"));
    // Outside a repo we use the fallback, but the loc repo itself is a git repo,
    // so check from a path that doesn't exist instead.
    assert_eq!(project_root(Path::new("/does/not/exist.pl"), fallback), fallback);

    fs::remove_dir_all(&base).unwrap();
}
