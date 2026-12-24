extern crate loc;

#[macro_use]
extern crate clap;
extern crate deque;
extern crate num_cpus;
extern crate regex;
extern crate ignore;
extern crate edit_distance;

use clap::{Arg, App, AppSettings};
use ignore::WalkBuilder;

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::cmp::{max, min, Ordering};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::thread;
use std::str::FromStr;

use deque::{Stealer, Stolen};
use regex::Regex;
use edit_distance::edit_distance as distance;

use loc::*;
use loc::mapping::{Mapping, Resolution, fallback_root};

enum Work {
    File(String, Option<Lang>),
    Quit,
}

struct Worker {
    chan: Stealer<Work>,
    /// Whether to count skipped files, which --files reports.
    note_skipped: bool,
}

#[derive(Clone)]
struct FileCount {
    path: String,
    lang: Lang,
    count: Count,
}

// This concurrency pattern ripped directly from ripgrep
impl Worker {
    /// The counts, and how many files of each unrecognized extension were skipped.
    fn run(self) -> (Vec<FileCount>, HashMap<String, u32>) {
        let mut v: Vec<FileCount> = vec![];
        let mut skipped = HashMap::new();
        loop {
            match self.chan.steal() {
                // What causes these?
                Stolen::Empty | Stolen::Abort => continue,
                Stolen::Data(Work::Quit) => break,
                Stolen::Data(Work::File(path, lang)) => {
                    let lang = lang.unwrap_or_else(|| lang_from_ext(&path));
                    if lang != Lang::Unrecognized {
                        let count = count_lang(&path, lang);
                        v.push(FileCount {
                            lang,
                            path,
                            count,
                        });
                    } else if self.note_skipped {
                        let ext = Path::new(&path).extension().and_then(|e| e.to_str());
                        if let Some(ext) = ext {
                            if is_text(&path) {
                                *skipped.entry(ext.to_lowercase()).or_insert(0) += 1;
                            }
                        }
                    }
                }
            };
        }
        (v, skipped)
    }
}

#[derive(PartialEq)]
enum Sort {
    Code,
    Comment,
    Blank,
    Lines,
    // The following options are only used if the --files flag is NOT present
    Language,
    Files,
}

impl FromStr for Sort {
    /// A Some variant indicates a suggested value -- the given value was close (perhaps
    /// because of a typo) to a valid value. None indicates that the given value was not
    /// close to a correct value.
    type Err = Option<String>;
    fn from_str(s: &str) -> Result<Sort, Self::Err> {
        match s {
            "blank"    | "Blank"    => Ok(Sort::Blank),
            "code"     | "Code"     => Ok(Sort::Code),
            "comment"  | "Comment"  => Ok(Sort::Comment),
            "lines"    | "Lines"    => Ok(Sort::Lines),
            "language" | "Language" => Ok(Sort::Language),
            "files"    | "Files"    => Ok(Sort::Files),
            s if distance(&s.to_lowercase(), "blank")    <= 2  => Err(Some("Blank".into())),
            s if distance(&s.to_lowercase(), "code")     <= 2  => Err(Some("Code".into())),
            s if distance(&s.to_lowercase(), "comment")  <= 2  => Err(Some("Comment".into())),
            s if distance(&s.to_lowercase(), "lines")    <= 2  => Err(Some("Lines".into())),
            s if distance(&s.to_lowercase(), "language") <= 2  => Err(Some("Language".into())),
            s if distance(&s.to_lowercase(), "files")    <= 2  => Err(Some("Files".into())),
            _ => Err(None)
        }
    }
}

// TODO(cgag): tune smallvec array sizes
// TODO(cgag): try smallstring
// TODO(cgag): more tests for nested comments
fn main() {
    let matches = App::new("loc")
        .global_settings(&[AppSettings::ColoredHelp])
        .version(crate_version!())
        .author("Curtis Gagliardi <curtis@curtis.io>")
        .about("counts things quickly hopefully")
        .arg(Arg::with_name("exclude")
            .required(false)
            .multiple(true)
            .number_of_values(1)
            .long("exclude")
            .value_name("REGEX")
            .takes_value(true)
            .help("Rust regex of files to exclude"))
        .arg(Arg::with_name("include")
            .required(false)
            .multiple(true)
            .number_of_values(1)
            .long("include")
            .value_name("REGEX")
            .takes_value(true)
            .help("Rust regex matching files to include. Anything not matched will be excluded"))
        .arg(Arg::with_name("files")
             .required(false)
             .long("files")
             .short("f")
             .takes_value(false)
             .help("Show stats for individual files"))
        .arg(Arg::with_name("json")
             .required(false)
             .long("json")
             .takes_value(false)
             .conflicts_with("csv")
             .help("Print results as JSON"))
        .arg(Arg::with_name("csv")
             .required(false)
             .long("csv")
             .takes_value(false)
             .help("Print results as CSV"))
        .arg(Arg::with_name("map")
             .required(false)
             .multiple(true)
             .number_of_values(1)
             .long("map")
             .value_name("EXT=LANG")
             .takes_value(true)
             .help("Count files with extension EXT as language LANG, like --map circom=C"))
        .arg(Arg::with_name("sort")
            .required(false)
            .long("sort")
            .value_name("COLUMN")
            .takes_value(true)
            .help("Column to sort by"))
        .arg(Arg::with_name("unrestricted")
             .required(false)
             .multiple(true)
             .long("unrestricted")
             .short("u")
             .takes_value(false)
             .help("A single -u won't respect .gitignore (etc.) files. Two -u flags will additionally count hidden files and directories."))
        .arg(Arg::with_name("target")
            .multiple(true)
            .help("File or directory to count (multiple arguments accepted)"))
        .get_matches();

    let targets = match matches.values_of("target") {
        Some(targets) => targets.collect(),
        None => vec!["."]
    };

    let sort: Sort = match matches.value_of("sort") {
        Some(string) => match Sort::from_str(string) {
            Ok(sort) => sort,
            Err(err) => {
                if let Some(suggestion) = err {
                    println!("Error: invalid value for --sort: '{}', perhaps you meant '{}'?",
                             string, suggestion);
                } else {
                    println!("Error: invalid value for --sort: '{}'", string);
                }
                println!(" Hint: legal values are Code, Comment, Blank, Lines, Language, \
                          and Files");
                return
            },
        },
        // Default to sorting by lines of code
        None => Sort::Code,
    };

    let by_file: bool = matches.is_present("files");

    if by_file && (sort == Sort::Language || sort == Sort::Files) {
        println!("Error: cannot sort by Language or Files when --files is present");
        return
    }

    let (use_ignore, ignore_hidden) = match matches.occurrences_of("unrestricted") {
        0 => (true,  true),
        1 => (false, true),
        2 => (false, false),
        _ => (false, false),
    };
    let exclude_regex = match matches.values_of("exclude") {
        Some(regex_strs) => {
            let combined_regex = regex_strs.map(|r| format!("({})", r)).collect::<Vec<String>>().join("|");
            match Regex::new(&combined_regex) {
                Ok(r) => Some(r),
                Err(e) => {
                    println!("Error processing exclude regex: {}", e);
                    std::process::exit(1);
                }
            }
        }
        None => None,
    };
    let include_regex = match matches.values_of("include") {
        Some(regex_strs) => {
            let combined_regex = regex_strs.map(|r| format!("({})", r)).collect::<Vec<String>>().join("|");
            match Regex::new(&combined_regex) {
                Ok(r) => Some(r),
                Err(e) => {
                    println!("Error processing include regex: {}", e);
                    std::process::exit(1);
                }
            }
        }
        None => None,
    };

    let overrides = match matches.values_of("map") {
        Some(maps) => match parse_maps(maps) {
            Ok(overrides) => overrides,
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        },
        None => HashMap::new(),
    };

    let threads = num_cpus::get();
    let mut workers = vec![];
    let (workq, stealer) = deque::new();
    for _ in 0..threads {
        let worker = Worker { chan: stealer.clone(), note_skipped: by_file };
        workers.push(thread::spawn(|| worker.run()));
    }

    let mut mapping = Mapping::load(overrides);
    // Files whose language we have to ask the user about. We ask after the workers are
    // done, since they spin while waiting for work.
    let mut to_ask = vec![];

    for target in targets {
        let fallback = fallback_root(target);
        // TODO(cgag): use WalkParallel?
        let walker = WalkBuilder::new(target).ignore(use_ignore)
                                             .git_ignore(use_ignore)
                                             .git_exclude(use_ignore)
                                             .hidden(ignore_hidden)
                                             .build();
        let files = walker
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().expect("no filetype").is_file())
            .map(|entry| String::from(entry.path().to_str().unwrap()))
            .filter(|path| match include_regex {
                None => true,
                Some(ref include) => include.is_match(path),
            })
            .filter(|path| match exclude_regex {
                None => true,
                Some(ref exclude) => !exclude.is_match(path),
            });

        for path in files {
            match mapping.resolve(&path, &fallback) {
                Resolution::NotAmbiguous => workq.push(Work::File(path, None)),
                Resolution::Known(lang) => workq.push(Work::File(path, Some(lang))),
                Resolution::Ask(project, ext) => to_ask.push((path, project, ext)),
            }
        }
    }

    for _ in 0..workers.len() {
        workq.push(Work::Quit);
    }

    let mut filecounts: Vec<FileCount> = Vec::new();
    let mut skipped: HashMap<String, u32> = HashMap::new();
    for worker in workers {
        let (counts, worker_skipped) = worker.join().unwrap();
        filecounts.extend(counts);
        for (ext, n) in worker_skipped {
            *skipped.entry(ext).or_insert(0) += n;
        }
    }
    report_skipped(&skipped);

    for (path, project, ext) in to_ask {
        let lang = mapping.ask(&project, &ext, &path);
        let count = count_lang(&path, lang);
        filecounts.push(FileCount { path, lang, count });
    }

    // TODO(cgag): use insecure hashmaps or something
    let mut by_lang: HashMap<Lang, Vec<FileCount>> = HashMap::new();
    for fc in filecounts {
        match by_lang.entry(fc.lang) {
            Entry::Occupied(mut elem) => elem.get_mut().push(fc),
            Entry::Vacant(elem) => {
                elem.insert(vec![fc]);
            }
        };
    }

    let langs = sorted_langs(by_lang, &sort);
    if matches.is_present("json") || matches.is_present("csv") {
        let stdout = io::stdout();
        let mut out = io::BufWriter::new(stdout.lock());
        // An error here is a closed pipe, as in `loc --csv | head`: nothing to report.
        let _ = if matches.is_present("json") {
            write_json(&mut out, &langs, by_file)
        } else {
            write_csv(&mut out, &langs, by_file)
        }.and_then(|_| out.flush());
        return;
    }

    print_table(&langs, by_file, &sort);
}

/// The languages given with --map, by extension.
fn parse_maps<'a>(maps: impl Iterator<Item = &'a str>) -> Result<HashMap<String, Lang>, String> {
    let mut overrides = HashMap::new();
    for map in maps {
        let (ext, name) = match map.split_once('=') {
            Some((ext, name)) if !ext.trim().trim_start_matches('.').is_empty() => (ext, name),
            _ => return Err(format!("--map takes EXT=LANG, like --map circom=C, not '{}'", map)),
        };
        let lang = match Lang::from_name(name) {
            Some(lang) => lang,
            None => {
                let name = name.trim().to_lowercase();
                let closest = Lang::ALL.iter()
                    .filter(|&&lang| lang != Lang::Unrecognized)
                    .map(|&lang| {
                        let shown = distance(&lang.to_s().to_lowercase(), &name);
                        let word = distance(&format!("{:?}", lang).to_lowercase(), &name);
                        (min(shown, word), lang)
                    })
                    .min()
                    .filter(|&(d, _)| d <= 2);
                let hint = match closest {
                    Some((_, lang)) => format!(", perhaps you meant '{}'?", lang),
                    None => ". Use a language loc shows, like C, Python or \"Plain Text\".".to_string(),
                };
                return Err(format!("unknown language in --map {}{}", map, hint));
            }
        };
        overrides.insert(ext.trim().trim_start_matches('.').to_lowercase(), lang);
    }
    Ok(overrides)
}

/// Whether a file looks like text: no zero byte in its first 8 KB, as in ripgrep and git.
fn is_text(path: &str) -> bool {
    let mut start = [0; 8192];
    match File::open(path).and_then(|mut file| file.read(&mut start)) {
        Ok(n) => !start[..n].contains(&0),
        Err(_) => false,
    }
}

/// Tell the user which file extensions weren't counted, most common first, and how
/// to count them.
fn report_skipped(skipped: &HashMap<String, u32>) {
    if skipped.is_empty() {
        return;
    }
    let mut exts: Vec<(&String, &u32)> = skipped.iter().collect();
    exts.sort_by(|&(e1, n1), &(e2, n2)| n2.cmp(n1).then_with(|| e1.cmp(e2)));
    let total: u32 = skipped.values().sum();
    let shown: Vec<String> = exts.iter().take(5).map(|&(ext, n)| format!(".{} ({})", ext, n)).collect();
    let more = if exts.len() > 5 { format!(" and {} more", exts.len() - 5) } else { String::new() };
    eprintln!("loc: skipped {} {} with unknown extensions: {}{}. Use --map EXT=LANG to count them.",
              total, if total == 1 { "file" } else { "files" }, shown.join(", "), more);
}

/// Languages with their totals and files, sorted by `sort` with ties broken by name
/// or path, so --json and --csv print the same thing from run to run.
fn sorted_langs(by_lang: HashMap<Lang, Vec<FileCount>>, sort: &Sort)
                -> Vec<(Lang, LangTotal, Vec<FileCount>)> {
    let key = |c: &Count| match *sort {
        Sort::Code    => c.code,
        Sort::Comment => c.comment,
        Sort::Blank   => c.blank,
        Sort::Lines   => c.lines,
        Sort::Language | Sort::Files => 0,
    };
    let mut langs: Vec<_> = by_lang.into_iter().map(|(lang, mut files)| {
        let mut count = Count::default();
        for fc in &files {
            count.merge(&fc.count);
        }
        files.sort_by(|a, b| key(&b.count).cmp(&key(&a.count)).then_with(|| a.path.cmp(&b.path)));
        (lang, LangTotal { files: files.len() as u32, count }, files)
    }).collect();
    langs.sort_by(|&(l1, ref t1, _), &(l2, ref t2, _)| {
        let order = match *sort {
            Sort::Language => Ordering::Equal,
            Sort::Files    => t2.files.cmp(&t1.files),
            _              => key(&t2.count).cmp(&key(&t1.count)),
        };
        order.then_with(|| l1.to_s().cmp(l2.to_s()))
    });
    langs
}

fn write_json(out: &mut impl Write, langs: &[(Lang, LangTotal, Vec<FileCount>)], by_file: bool)
              -> io::Result<()> {
    fn counts(c: &Count) -> String {
        format!("\"lines\": {}, \"blank\": {}, \"comment\": {}, \"code\": {}",
                c.lines, c.blank, c.comment, c.code)
    }
    fn comma(i: usize, len: usize) -> &'static str {
        if i + 1 < len { "," } else { "" }
    }

    let mut total = LangTotal { files: 0, count: Count::default() };
    writeln!(out, "{{")?;
    writeln!(out, "  \"languages\": [")?;
    for (i, &(lang, ref lang_total, _)) in langs.iter().enumerate() {
        total.files += lang_total.files;
        total.count.merge(&lang_total.count);
        writeln!(out, "    {{\"language\": {}, \"files\": {}, {}}}{}",
                 json_string(lang.to_s()), lang_total.files, counts(&lang_total.count),
                 comma(i, langs.len()))?;
    }
    writeln!(out, "  ],")?;
    if by_file {
        let files: Vec<(Lang, &FileCount)> = langs.iter()
            .flat_map(|&(lang, _, ref files)| files.iter().map(move |fc| (lang, fc)))
            .collect();
        writeln!(out, "  \"files\": [")?;
        for (i, &(lang, fc)) in files.iter().enumerate() {
            writeln!(out, "    {{\"path\": {}, \"language\": {}, {}}}{}",
                     json_string(display_path(&fc.path)), json_string(lang.to_s()),
                     counts(&fc.count), comma(i, files.len()))?;
        }
        writeln!(out, "  ],")?;
    }
    writeln!(out, "  \"total\": {{\"files\": {}, {}}}", total.files, counts(&total.count))?;
    writeln!(out, "}}")
}

fn write_csv(out: &mut impl Write, langs: &[(Lang, LangTotal, Vec<FileCount>)], by_file: bool)
             -> io::Result<()> {
    if by_file {
        writeln!(out, "path,language,lines,blank,comment,code")?;
        for &(lang, _, ref files) in langs {
            for fc in files {
                let c = &fc.count;
                writeln!(out, "{},{},{},{},{},{}", csv_field(display_path(&fc.path)),
                         csv_field(lang.to_s()), c.lines, c.blank, c.comment, c.code)?;
            }
        }
    } else {
        writeln!(out, "language,files,lines,blank,comment,code")?;
        for &(lang, ref total, _) in langs {
            let c = &total.count;
            writeln!(out, "{},{},{},{},{},{}", csv_field(lang.to_s()), total.files,
                     c.lines, c.blank, c.comment, c.code)?;
        }
    }
    Ok(())
}

fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"'  => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn csv_field(s: &str) -> String {
    if s.contains(|c| c == ',' || c == '"' || c == '\n' || c == '\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// A path as --files shows it: without a leading ./ or .\, so all paths look alike.
fn display_path(path: &str) -> &str {
    path.strip_prefix("./")
        .or_else(|| path.strip_prefix(".\\"))
        .unwrap_or(path)
}

// Column widths in the table. Rows are 79 characters, under an 80 character line.
const LANG_WIDTH: usize = 17;
const FILES_WIDTH: usize = 5;
const COUNT_WIDTH: usize = 10;
const SHARE_WIDTH: usize = 10;
const TABLE_WIDTH: usize = 80;
/// The narrowest path column in --files output. A file row has no files column,
/// so its path takes the room of both, and its numbers line up with the language rows.
const PATH_WIDTH: usize = LANG_WIDTH + 1 + FILES_WIDTH;

/// The column the share column is a percentage of: the one sorted by, or code
/// when sorting by language. Takes a row's file count and counts.
fn share_of(sort: &Sort) -> (&'static str, fn(u32, &Count) -> u32) {
    match *sort {
        Sort::Code | Sort::Language => ("% Code", |_, c| c.code),
        Sort::Comment => ("% Comment", |_, c| c.comment),
        Sort::Blank => ("% Blank", |_, c| c.blank),
        Sort::Lines => ("% Lines", |_, c| c.lines),
        Sort::Files => ("% Files", |files, _| files),
    }
}

fn percent(part: u32, whole: u32) -> String {
    if whole == 0 {
        return "-".to_string();
    }
    format!("{:.1}%", f64::from(part) * 100.0 / f64::from(whole))
}

fn print_table(langs: &[(Lang, LangTotal, Vec<FileCount>)], by_file: bool, sort: &Sort) {
    let mut total = LangTotal { files: 0, count: Count::default() };
    for &(_, ref lang_total, _) in langs {
        total.files += lang_total.files;
        total.count.merge(&lang_total.count);
    }
    let (share_label, share_value) = share_of(sort);
    let whole = share_value(total.files, &total.count);

    // Paths are never truncated: the table widens to fit the longest one.
    let path_width = langs.iter()
        .flat_map(|&(_, _, ref files)| files)
        .filter(|_| by_file)
        .map(|fc| display_path(&fc.path).chars().count())
        .fold(PATH_WIDTH, max);
    let extra = path_width - PATH_WIDTH;
    let linesep = "-".repeat(TABLE_WIDTH + extra);

    let cells = |lines: &str, blank: &str, comment: &str, code: &str, share: &str| {
        format!(" {:>w$} {:>w$} {:>w$} {:>w$} {:>s$}",
                lines, blank, comment, code, share, w = COUNT_WIDTH, s = SHARE_WIDTH)
    };
    let count_cells = |files: u32, c: &Count| {
        cells(&c.lines.to_string(), &c.blank.to_string(), &c.comment.to_string(),
              &c.code.to_string(), &percent(share_value(files, c), whole))
    };
    let lang_row = |name: &str, files: &str, cells: String| {
        println!(" {:<l$} {:>f$}{}", name, files, cells, l = LANG_WIDTH + extra, f = FILES_WIDTH);
    };

    println!("{}", linesep);
    lang_row("Language", "Files", cells("Lines", "Blank", "Comment", "Code", share_label));
    println!("{}", linesep);

    if by_file {
        for &(lang, ref lang_total, ref files) in langs {
            println!("{}", linesep);
            lang_row(lang.to_s(), &lang_total.files.to_string(),
                     count_cells(lang_total.files, &lang_total.count));
            println!("{}", linesep);
            for fc in files {
                println!("|{:<p$}{}", display_path(&fc.path), count_cells(1, &fc.count),
                         p = path_width);
            }
        }
    } else {
        for &(lang, ref lang_total, _) in langs {
            lang_row(lang.to_s(), &lang_total.files.to_string(),
                     count_cells(lang_total.files, &lang_total.count));
        }
        println!("{}", linesep);
        lang_row("Total", &total.files.to_string(), count_cells(total.files, &total.count));
        println!("{}", linesep);
    }
}
