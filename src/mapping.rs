//! Which language files with a given extension are, when that isn't loc's
//! built-in choice: for extensions loc doesn't know, ones it counts as something
//! else, and ones several languages use (see `ambiguous_langs`), which loc asks
//! about. Choices are read from `--map` and from ~/.config/loc-mapping.txt, one
//! per line, for one project or for all of them:
//!
//! ```text
//! .pl Prolog /Users/me/Projects/some-project
//! .circom C
//! ```

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use super::{ambiguous_langs, lang_from_ext, Lang};

type Key = (PathBuf, String);

pub enum Resolution {
    /// Not an ambiguous file, use `lang_from_ext`.
    NotAmbiguous,
    Known(Lang),
    /// The user has to be asked: call `ask` with the project and extension.
    Ask(PathBuf, String),
}

/// What loc-mapping.txt says.
#[derive(Default)]
pub struct Config {
    /// Languages of extensions in one project.
    pub per_project: HashMap<Key, Lang>,
    /// Languages of extensions everywhere.
    pub everywhere: HashMap<String, Lang>,
}

pub struct Mapping {
    config_path: Option<PathBuf>,
    config: Config,
    /// Extensions some project has a choice for: only these need the file's project.
    project_exts: HashSet<String>,
    /// Choices from --map, which win over the config file.
    overrides: HashMap<String, Lang>,
    interactive: bool,
    warned: HashSet<Key>,
}

pub fn config_path() -> Option<PathBuf> {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(|home| PathBuf::from(home).join(".config").join("loc-mapping.txt"))
}

fn lang_named(ext: &str, name: &str) -> Option<Lang> {
    ambiguous_langs(ext)?
        .iter()
        .find(|lang| lang.to_s().eq_ignore_ascii_case(name))
        .cloned()
}

/// Parse the config file. Lines that can't be understood are reported on stderr and skipped.
pub fn parse(text: &str) -> Config {
    let mut config = Config::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match parse_line(line) {
            Some((ext, lang, Some(project))) => {
                config.per_project.insert((project, ext), lang);
            }
            Some((ext, lang, None)) => {
                config.everywhere.insert(ext, lang);
            }
            None => eprintln!("loc: ignoring unrecognized line in loc-mapping.txt: {}", line),
        }
    }
    config
}

/// `.<extension> <language> [<project directory>]`. Language names can contain
/// spaces, like "Plain Text", so the longest one that starts the rest is used.
fn parse_line(line: &str) -> Option<(String, Lang, Option<PathBuf>)> {
    let (ext, rest) = line.split_once(' ')?;
    let ext = ext.trim_start_matches('.').to_lowercase();
    if ext.is_empty() {
        return None;
    }
    let rest = rest.trim_start();
    let (lang, name_len) = Lang::ALL.iter()
        .filter(|&&lang| lang != Lang::Unrecognized)
        .flat_map(|&lang| vec![(lang, lang.to_s().to_string()), (lang, format!("{:?}", lang))])
        .filter(|&(_, ref name)| {
            rest.get(..name.len()).map_or(false, |start| start.eq_ignore_ascii_case(name))
                && rest[name.len()..].chars().next().map_or(true, |c| c == ' ')
        })
        .map(|(lang, name)| (lang, name.len()))
        .max_by_key(|&(_, len)| len)?;
    let project = rest[name_len..].trim();
    let project = if project.is_empty() { None } else { Some(PathBuf::from(project)) };
    Some((ext, lang, project))
}

pub fn format_line(project: &Path, ext: &str, lang: Lang) -> String {
    format!(".{} {} {}", ext, lang.to_s(), project.display())
}

/// The nearest directory above `file` that contains .git, or `fallback`.
pub fn project_root(file: &Path, fallback: &Path) -> PathBuf {
    if let Ok(file) = fs::canonicalize(file) {
        for dir in file.ancestors().skip(1) {
            if dir.join(".git").exists() {
                return dir.to_path_buf();
            }
        }
    }
    fallback.to_path_buf()
}

/// The directory to use as the project for files found under `target` when
/// they're not in a git repository.
pub fn fallback_root(target: &str) -> PathBuf {
    let path = fs::canonicalize(target).unwrap_or_else(|_| PathBuf::from(target));
    if path.is_file() {
        path.parent().map(Path::to_path_buf).unwrap_or(path)
    } else {
        path
    }
}

fn file_ext(filepath: &str) -> Option<String> {
    Some(Path::new(filepath).extension()?.to_str()?.to_lowercase())
}

/// Special file names, like Makefile.PL or CMakeLists.txt, win over their extension.
fn named_specially(filepath: &str, ext: &str) -> bool {
    lang_from_ext(filepath) != lang_from_ext(&format!("x.{}", ext))
}

impl Mapping {
    /// The config file's choices, with `overrides` (from --map) winning over them.
    pub fn load(overrides: HashMap<String, Lang>) -> Mapping {
        let config_path = config_path();
        let config = config_path
            .as_ref()
            .and_then(|path| fs::read_to_string(path).ok())
            .map(|text| parse(&text))
            .unwrap_or_default();
        Mapping {
            config_path,
            project_exts: config.per_project.keys().map(|&(_, ref ext)| ext.clone()).collect(),
            config,
            overrides,
            interactive: io::stdin().is_terminal() && io::stderr().is_terminal(),
            warned: HashSet::new(),
        }
    }

    pub fn resolve(&mut self, filepath: &str, fallback: &Path) -> Resolution {
        let ext = match file_ext(filepath) {
            Some(ext) => ext,
            None => return Resolution::NotAmbiguous,
        };
        let has_choice = self.overrides.contains_key(&ext)
            || self.project_exts.contains(&ext)
            || self.config.everywhere.contains_key(&ext)
            || ambiguous_langs(&ext).is_some();
        if !has_choice || named_specially(filepath, &ext) {
            return Resolution::NotAmbiguous;
        }
        if let Some(&lang) = self.overrides.get(&ext) {
            return Resolution::Known(lang);
        }
        let mut project = None;
        if self.project_exts.contains(&ext) {
            let key = (project_root(Path::new(filepath), fallback), ext.clone());
            if let Some(&lang) = self.config.per_project.get(&key) {
                return Resolution::Known(lang);
            }
            project = Some(key.0);
        }
        if let Some(&lang) = self.config.everywhere.get(&ext) {
            return Resolution::Known(lang);
        }
        let langs = match ambiguous_langs(&ext) {
            Some(langs) => langs,
            None => return Resolution::NotAmbiguous,
        };
        let project = project.unwrap_or_else(|| project_root(Path::new(filepath), fallback));
        let key = (project, ext);
        if self.interactive {
            return Resolution::Ask(key.0, key.1);
        }
        if self.warned.insert(key.clone()) {
            let names: Vec<&str> = langs.iter().map(|lang| lang.to_s()).collect();
            eprintln!(
                "loc: .{} files in {} could be {}; counting them as {}. Run loc in a terminal to choose{}.",
                key.1,
                key.0.display(),
                names.join(" or "),
                langs[0],
                match self.config_path {
                    Some(ref path) => format!(", or add a line to {}", path.display()),
                    None => String::new(),
                }
            );
        }
        Resolution::Known(langs[0])
    }

    /// Ask which language `.ext` files in `project` are, remember the answer and
    /// save it. Asks only once per project and extension.
    pub fn ask(&mut self, project: &Path, ext: &str, example: &str) -> Lang {
        let key = (project.to_path_buf(), ext.to_string());
        if let Some(lang) = self.config.per_project.get(&key) {
            return *lang;
        }
        let langs = ambiguous_langs(ext).expect("ask called for an unambiguous extension");
        let lang = match prompt(project, ext, langs, example) {
            Some(lang) => {
                self.save(project, ext, lang);
                lang
            }
            // No answer (stdin closed): use the default for this run only.
            None => langs[0],
        };
        self.config.per_project.insert(key, lang);
        lang
    }

    fn save(&self, project: &Path, ext: &str, lang: Lang) {
        let path = match self.config_path {
            Some(ref path) => path,
            None => return,
        };
        let result = (|| -> io::Result<()> {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            let is_new = !path.exists();
            let mut file = OpenOptions::new().create(true).append(true).open(path)?;
            if is_new {
                writeln!(file, "# loc: languages of file extensions, in one project or, without a directory, everywhere.")?;
                writeln!(file, "# Format: .<extension> <language> [<project directory>]")?;
            }
            writeln!(file, "{}", format_line(project, ext, lang))
        })();
        match result {
            Ok(()) => eprintln!("Saved to {}", path.display()),
            Err(e) => eprintln!("loc: could not save to {}: {}", path.display(), e),
        }
    }
}

fn prompt(project: &Path, ext: &str, langs: &[Lang], example: &str) -> Option<Lang> {
    let example = fs::canonicalize(example)
        .ok()
        .and_then(|path| path.strip_prefix(project).ok().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from(example));
    eprintln!();
    eprintln!(".{} files in {} (like {}) could be:", ext, project.display(), example.display());
    for (i, lang) in langs.iter().enumerate() {
        eprintln!("  {}) {}", i + 1, lang);
    }
    let stdin = io::stdin();
    loop {
        eprint!("Which language does this project use? [1-{}]: ", langs.len());
        let _ = io::stderr().flush();
        let mut answer = String::new();
        match stdin.lock().read_line(&mut answer) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        let answer = answer.trim();
        if let Ok(n) = answer.parse::<usize>() {
            if n >= 1 && n <= langs.len() {
                return Some(langs[n - 1]);
            }
        }
        if let Some(lang) = lang_named(ext, answer) {
            return Some(lang);
        }
    }
}
