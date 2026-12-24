extern crate loc;

use std::fs;
use std::path::{Path, PathBuf};

use loc::Lang;
use loc::mapping::*;

#[test]
fn parse_config() {
    let config = parse("# comment\n\
                        \n\
                        .pl Prolog /home/me/some project\n\
                        pl perl /home/me/other\n\
                        .rs Rust /home/me/third\n\
                        .circom C\n\
                        .cfg plain text\n\
                        .conf Plain Text /home/me/four\n\
                        .sh BourneShell\n\
                        .pl Klingon /home/me/bad\n\
                        .pl\n");
    let project = |dir: &str, ext: &str| config.per_project[&(PathBuf::from(dir), ext.to_string())];
    assert_eq!(config.per_project.len(), 4);
    assert_eq!(project("/home/me/some project", "pl"), Lang::Prolog);
    assert_eq!(project("/home/me/other", "pl"), Lang::Perl);
    assert_eq!(project("/home/me/third", "rs"), Lang::Rust);
    assert_eq!(project("/home/me/four", "conf"), Lang::Text);
    assert_eq!(config.everywhere.len(), 3);
    assert_eq!(config.everywhere["circom"], Lang::C);
    assert_eq!(config.everywhere["cfg"], Lang::Text);
    assert_eq!(config.everywhere["sh"], Lang::BourneShell);
}

#[test]
fn format_line_round_trips() {
    let project = Path::new("/home/me/some project");
    let config = parse(&format_line(project, "pl", Lang::Prolog));
    assert_eq!(config.per_project[&(project.to_path_buf(), "pl".to_string())], Lang::Prolog);
}

#[test]
fn lang_from_name() {
    assert_eq!(Lang::from_name("c"), Some(Lang::C));
    assert_eq!(Lang::from_name("Plain Text"), Some(Lang::Text));
    assert_eq!(Lang::from_name("text"), Some(Lang::Text));
    assert_eq!(Lang::from_name("C++"), Some(Lang::Cpp));
    assert_eq!(Lang::from_name("cpp"), Some(Lang::Cpp));
    assert_eq!(Lang::from_name("Klingon"), None);
    assert_eq!(Lang::from_name("Unrecognized"), None);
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
