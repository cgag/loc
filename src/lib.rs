extern crate memchr;
extern crate smallvec;

use std::path::Path;
use std::fs::File;
use std::cmp::{max, min};
use std::fmt;
use std::io::prelude::*;
use std::io::BufReader;

use memchr::memchr;
use smallvec::*;

pub mod mapping;

// Why is it called partialEq?
#[derive(Debug, PartialEq, Default, Clone)]
pub struct Count {
    pub code:    u32,
    pub comment: u32,
    pub blank:   u32,
    pub lines:   u32,
}

impl Count {
    pub fn merge(&mut self, o: &Count) {
        self.code    += o.code;
        self.comment += o.comment;
        self.blank   += o.blank;
        self.lines   += o.lines;
    }
}

pub struct LangTotal {
    pub files: u32,
    pub count: Count,
}

// Defines `Lang` and `Lang::ALL`, every variant in order, so names can be looked up.
macro_rules! langs {
    ($($lang:ident,)*) => {
        #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Copy, Clone)]
        pub enum Lang {
            $($lang,)*
        }

        impl Lang {
            pub const ALL: &'static [Lang] = &[$(Lang::$lang,)*];
        }
    };
}

langs! {
    ActionScript,
    AsciiDoc,
    Ada,
    Agda,
    AmbientTalk,
    Asp,
    AspNet,
    Assembly,
    Autoconf,
    Awk,
    Batch,
    BourneShell,
    C,
    CCppHeader,
    CMake,
    CSharp,
    CShell,
    Clojure,
    ClojureScript,
    ClojureC,
    CoffeeScript,
    ColdFusion,
    ColdFusionScript,
    Coq,
    Cpp,
    Crystal,
    Css,
    Cython,
    CUDA,
    CUDAHeader,
    D,
    Dart,
    Dhall,
    DeviceTree,
    Docker,
    Elixir,
    Elm,
    Erlang,
    Forth,
    GDScript,
    FortranLegacy,
    FortranModern,
    FSharp,
    Gherkin,
    Glsl,
    Go,
    Groovy,
    Handlebars,
    Haskell,
    Hex,
    Hlsl,
    Html,
    INI,
    Idris,
    IntelHex,
    Isabelle,
    Jai,
    Jsp,
    Java,
    JavaScript,
    Json,
    Jsx,
    Julia,
    Kotlin,
    Less,
    LinkerScript,
    Lean,
    Lisp,
    Liquid,
    Lua,
    Mojo,
    Make,
    Makefile,
    Markdown,
    Mustache,
    Nim,
    Nix,
    Nushell,
    OCaml,
    ObjectiveC,
    ObjectiveCpp,
    OpenCl,
    Oz,
    Pascal,
    Perl,
    Php,
    Polly,
    PowerShell,
    Prolog,
    Protobuf,
    Puppet,
    Pug,
    PureScript,
    Pyret,
    Python,
    Qcl,
    Qml,
    R,
    Razor,
    Reason,
    Ron,
    ReStructuredText,
    Ruby,
    RubyHtml,
    Rust,
    SaltStack,
    Slim,
    Sass,
    Scala,
    Sml,
    Solidity,
    Sql,
    Stylus,
    Svelte,
    Swift,
    SystemVerilog,
    Tcl,
    Terraform,
    Tex,
    Text,
    Toml,
    TypeScript,
    Tsx,
    Twig,
    UnrealScript,
    Verilog,
    VimScript,
    Vhdl,
    Vue,
    Wolfram,
    Wenyan,
    XML,
    Yacc,
    Yaml,
    Zig,
    Zsh,
    Haxe,
    Unrecognized,
}
use self::Lang::*;

impl Lang {
    /// The language named `name`, ignoring case: either the name loc shows, like
    /// "Plain Text" or "C++", or its one-word form, like "Text" or "Cpp".
    pub fn from_name(name: &str) -> Option<Lang> {
        let name = name.trim();
        Lang::ALL.iter().cloned().find(|&lang| {
            lang != Unrecognized
                && (lang.to_s().eq_ignore_ascii_case(name)
                    || format!("{:?}", lang).eq_ignore_ascii_case(name))
        })
    }

    pub fn to_s(&self) -> &str {
        match *self {
            ActionScript     => "ActionScript",
            AsciiDoc         => "AsciiDoc",
            Ada              => "Ada",
            Agda             => "Agda",
            AmbientTalk      => "AmbientTalk",
            Asp              => "ASP",
            AspNet           => "ASP.NET",
            Assembly         => "Assembly",
            Autoconf         => "Autoconf",
            Awk              => "Awk",
            Batch            => "Batch",
            BourneShell      => "Bourne Shell",
            C                => "C",
            CCppHeader       => "C/C++ Header",
            CMake            => "CMake",
            CSharp           => "C#",
            CShell           => "C Shell",
            Clojure          => "Clojure",
            ClojureScript    => "ClojureScript",
            ClojureC         => "ClojureC",
            CoffeeScript     => "CoffeeScript",
            ColdFusion       => "ColdFusion",
            ColdFusionScript => "ColdFusionScript",
            Coq => "Coq",
            Cpp => "C++",
            Crystal => "Crystal",
            Css => "CSS",
            Cython => "Cython",
            CUDA => "CUDA",
            CUDAHeader => "CUDA Header",
            D => "D",
            Dart => "Dart",
            Dhall => "Dhall",
            DeviceTree => "DeviceTree",
            Docker => "Docker",
            Elixir => "Elixir",
            Elm => "Elm",
            Erlang => "Erlang",
            Forth => "Forth",
            GDScript => "GDScript",
            FortranLegacy => "FORTRAN Legacy",
            FortranModern => "FORTRAN Modern",
            FSharp => "F#",
            Gherkin => "Gherkin",
            Glsl => "GLSL",
            Go => "Go",
            Groovy => "Groovy",
            Handlebars => "Handlebars",
            Haskell => "Haskell",
            Hex => "Hex",
            Hlsl => "HLSL",
            Html => "HTML",
            INI => "INI",
            Idris => "Idris",
            IntelHex => "Intel Hex",
            Isabelle => "Isabelle",
            Jai => "Jai",
            Jsp => "JSP",
            Java => "Java",
            JavaScript => "JavaScript",
            Json => "JSON",
            Jsx => "Jsx",
            Julia => "Julia",
            Kotlin => "Kotlin",
            Less => "Less",
            LinkerScript => "LinkerScript",
            Lean => "Lean",
            Lisp => "Lisp",
            Liquid => "Liquid",
            Lua => "Lua",
            Mojo => "Mojo",
            Make => "Make",
            Makefile => "Makefile",
            Markdown => "Markdown",
            Mustache => "Mustache",
            Nim => "Nim",
            Nix => "Nix",
            Nushell => "Nushell",
            OCaml => "OCaml",
            ObjectiveC => "Objective-C",
            ObjectiveCpp => "Objective-C++",
            OpenCl => "OpenCL",
            Oz => "Oz",
            Pascal => "Pascal",
            Perl => "Perl",
            Php => "PHP",
            Polly => "Polly",
            PowerShell => "PowerShell",
            Prolog => "Prolog",
            Protobuf => "Protobuf",
            Puppet => "Puppet",
            Pug => "Pug",
            PureScript => "PureScript",
            Pyret => "Pyret",
            Python => "Python",
            Qcl => "Qcl",
            Qml => "Qml",
            R => "R",
            Razor => "Razor",
            Reason           => "Reason",
            Ron              => "RON",
            ReStructuredText => "reStructuredText",
            Ruby             => "Ruby",
            RubyHtml         => "RubyHtml",
            Rust             => "Rust",
            SaltStack        => "SaltStack",
            Slim             => "Slim",
            Sass             => "Sass",
            Scala            => "Scala",
            Sml              => "SML",
            Solidity         => "Solidity",
            Sql              => "SQL",
            Stylus           => "Stylus",
            Svelte           => "Svelte",
            Swift            => "Swift",
            SystemVerilog    => "SystemVerilog",
            Tcl              => "Tcl",
            Terraform        => "Terraform",
            Tex              => "TeX",
            Text             => "Plain Text",
            Toml             => "Toml",
            TypeScript       => "TypeScript",
            Tsx              => "Typescript JSX",
            Twig             => "Twig",
            UnrealScript     => "UnrealScript",
            Verilog          => "Verilog",
            VimScript        => "VimL",
            Vhdl             => "VHDL",
            Vue              => "Vue",
            Wolfram          => "Wolfram",
            Wenyan           => "Wenyan",
            XML              => "XML",
            Yacc             => "Yacc",
            Yaml             => "YAML",
            Zig              => "Zig",
            Zsh              => "Z Shell",
            Haxe             => "Haxe",
            Unrecognized     => "Unrecognized",
        }
    }
}

impl fmt::Display for Lang {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(self.to_s())
    }
}

/// Languages that share a file extension. The first one is what we count the
/// files as unless the user has said otherwise for the project (see mapping.rs).
pub fn ambiguous_langs(ext: &str) -> Option<&'static [Lang]> {
    match ext {
        "pl" => Some(&[Perl, Prolog]),
        "fs" => Some(&[FSharp, Glsl]),
        "v" => Some(&[Coq, Verilog]),
        _ => None,
    }
}

/// The language of a file: from its name, or for scripts without a known extension,
/// like `bin/deploy` or `tool.cgi`, from the interpreter their #! line names.
pub fn lang_from_ext(filepath: &str) -> Lang {
    let path = Path::new(filepath);
    // Without an extension, the #! line says more than the name, as for a script called `r`.
    if path.extension().is_none() {
        if let Some(ext) = shebang_ext(path) {
            return lang_for_ext(ext);
        }
    }
    match lang_from_name(filepath) {
        Unrecognized if path.extension().is_some() => {
            shebang_ext(path).map_or(Unrecognized, lang_for_ext)
        }
        lang => lang,
    }
}

/// The language of a file from its name alone, without reading it.
pub fn lang_from_name(filepath: &str) -> Lang {
    let path = Path::new(filepath);
    let file_name_lower = path.file_name()
        .expect("no filename?")
        .to_str()
        .expect("to_str")
        .to_lowercase();

    let ext = if file_name_lower.contains("makefile") {
        String::from("makefile")
    } else if file_name_lower == "dockerfile" {
        String::from("docker")
    } else if file_name_lower == "cmakelists.txt" {
        String::from("cmake")
    } else {
        match path.extension() {
            Some(os_str) => os_str.to_str().expect("path to_str").to_lowercase(),
            None => file_name_lower,
        }
    };
    lang_for_ext(&ext)
}

fn lang_for_ext(ext: &str) -> Lang {
    // NOTE(cgag): while we lifted most of this from tokei, we support a few
    // more extensions in some places, can't just assume it's the same.
    match ext {
        "4th" | "forth" | "fr" | "frt" | "fth" | "f83" | "fb" | "fpm" | "e4" | "rx" | "ft" => Forth,
        "ada" | "adb" | "ads" | "pad" => Ada,
        "agda" => Agda,
        "as" => ActionScript,
        "at" => AmbientTalk,
        "awk" => Awk,
        "bat" | "btm" | "cmd" => Batch,
        "c" | "ec" | "pgc" => C,
        "cc" | "cpp" | "cxx" | "c++" | "pcc" => Cpp,
        "cfc" => ColdFusionScript,
        "cmake" => CMake,
        "cl" => OpenCl,
        "coffee" => CoffeeScript,
        "cr" => Crystal,
        "cs" | "csx" => CSharp,
        "csh" => CShell,
        "css" | "pcss" | "sss" | "postcss" => Css,
        "cu" => CUDA,
        "cuh" => CUDAHeader,
        "d" => D,
        "dart" => Dart,
        "dhall" => Dhall,
        "dts" | "dtsi" => DeviceTree,
        "docker" | "dockerfile" => Docker,
        "el" | "lisp" | "lsp" | "scm" | "ss" | "rkt" => Lisp,
        "ex" | "exs" => Elixir,
        "elm" => Elm,
        "erl" | "hrl" => Erlang,
        "feature" => Gherkin,
        "fs" | "fsi" | "fsx" => FSharp,
        "vert" | "tesc" | "tese" | "geom" | "frag" | "comp" | "vs" => Glsl,
        "go" => Go,
        "gradle" | "groovy" => Groovy,
        "h" | "hh" | "hpp" | "hxx" | "h++" | "inl" | "ipp" | "pch" => CCppHeader,
        "hbs" | "handlebars" => Handlebars,
        "hs" | "chs" => Haskell,
        "htm" | "html" | "xhtml" => Html,
        "idr" | "lidr" => Idris,
        "ini" => INI,
        "jai" => Jai,
        "java" => Java,
        "jl" => Julia,
        "cjs" | "js" | "mjs" => JavaScript,
        "jsx" => Jsx,
        "kt" | "kts" => Kotlin,
        "lds" => LinkerScript,
        "lean" | "hlean" => Lean,
        "less" => Less,
        "lua" => Lua,
        "m" => ObjectiveC,
        "ml" | "mli" => OCaml,
        "nb" | "wl" => Wolfram,
        "bash" | "ksh" | "sh" => BourneShell,
        "asa" | "asp" => Asp,
        "asax" | "ascx" | "asmx" | "aspx" | "master" | "sitemap" | "webinfo" => AspNet,
        "in" => Autoconf,
        "clj" | "edn" => Clojure,
        "cljs" => ClojureScript,
        "cljc" => ClojureC,
        "f" | "for" | "ftn" | "f77" | "pfo" => FortranLegacy,
        "f03" | "f08" | "f90" | "f95" => FortranModern,
        "makefile" | "mk" => Makefile,
        "mm" => ObjectiveCpp,
        "nim" => Nim,
        "nix" => Nix,
        "php" => Php,
        "pl" | "pm" => Perl,
        "pp" => Puppet,
        "qcl" => Qcl,
        "qml" => Qml,
        "cshtml" | "razor" => Razor,
        "mustache" => Mustache,
        "oz" => Oz,
        "p" | "pro" => Prolog,
        "pas" => Pascal,
        "hex" => Hex,
        "ihex" => IntelHex,
        "json" => Json,
        "markdown" | "md" | "mdx" | "rmd" => Markdown,
        "rst" => ReStructuredText,
        "text" | "txt" => Text,

        "polly" => Polly,
        "ps1" | "psd1" | "psm1" => PowerShell,
        "proto" => Protobuf,
        "purs" => PureScript,
        "arr" => Pyret,
        "py" | "pyi" | "pyw" => Python,
        "r" => R,
        "gemspec" | "rake" | "rb" | "ru" | "gemfile" | "rakefile" => Ruby,
        "re" | "rei" => Reason,
        "rhtml" | "erb" => RubyHtml,
        "ron" => Ron,
        "rs" => Rust,
        "s" | "asm" => Assembly,
        "sass" | "scss" => Sass,
        "sbt" | "sc" | "scala" => Scala,
        "sls" => SaltStack,
        "sml" => Sml,
        "sol" => Solidity,
        "sql" => Sql,
        "styl" => Stylus,
        "svelte" => Svelte,
        "swift" => Swift,
        "tcl" => Tcl,
        "tf" | "tfvars" => Terraform,
        "tex" | "sty" => Tex,
        "toml" => Toml,
        "cts" | "mts" | "ts" => TypeScript,
        "tsx" => Tsx,
        "thy" => Isabelle,
        "uc" | "uci" | "upkg" => UnrealScript,
        "v" => Coq,
        "vim" => VimScript,
        "vue" => Vue,
        "xml" | "xaml" | "csproj" | "fsproj" | "vbproj" => XML,
        "yaml" | "yml" => Yaml,
        "y" => Yacc,
        "zig" => Zig,
        "zsh" => Zsh,
        "hx" => Haxe,
        "pyx" | "pxd" | "pxi" => Cython,
        "gd" => GDScript,
        "nu" => Nushell,
        "liquid" => Liquid,
        "jsp" | "jspf" | "jspx" => Jsp,
        "adoc" | "asciidoc" => AsciiDoc,
        "twig" => Twig,
        "slim" => Slim,
        "pug" | "jade" => Pug,
        "hlsl" | "hlsli" | "fxh" | "cg" | "cginc" | "shader" => Hlsl,
        "vhd" | "vhdl" => Vhdl,
        "sv" | "svh" => SystemVerilog,
        "wy" => Wenyan,
        "mojo" | "🔥" => Mojo,
        "vh" => Verilog,
        // Probably dumb to just default to C.
        _ => Unrecognized,
    }
}

pub fn counter_config_for_lang<'a>(lang: Lang) -> (SmallVec<[&'a str; 3]>, SmallVec<[(&'a str, &'a str); 3]>) {
    let c_style      = (smallvec!["//"], smallvec![("/*", "*/")]);
    let html_style   = (smallvec![],     smallvec![("<!--", "-->")]);
    let ml_style     = (smallvec![],     smallvec![("(*", "*)")]);
    let no_comments  = (smallvec![],     smallvec![]);
    let prolog_style = (smallvec!["%"],  smallvec![("/*", "*/")]);
    let sh_style     = (smallvec!["#"],  smallvec![]);

    match lang {
        Ada            => (smallvec!["--"], smallvec![]),
        Batch          => (smallvec!["REM"], smallvec![]),
        Erlang | Tex   => (smallvec!["%"], smallvec![]),
        FortranModern  => (smallvec!["!"], smallvec![]),
        INI            => (smallvec![";"], smallvec![]),
        Protobuf | Zig => (smallvec!["//"], smallvec![]),
        VimScript      => (smallvec!["\""], smallvec![]),
        Terraform      => (smallvec!["#"], smallvec![("/*", "*/")]),
        Nix            => (smallvec!["#"], smallvec![("/*", "*/")]),

        // TODO(cgag): Well, some architectures use ;, @, |, etc.  Figure out something
        // better?
        Assembly     => (smallvec!["#"], smallvec![("/*", "*/")]),
        CMake        =>  (smallvec!["#"], smallvec![("#[[", "]]")]),
        CoffeeScript => (smallvec!["#"], smallvec![("###", "###")]),
        Crystal      => (smallvec!["#"], smallvec![]),
        D            => (smallvec!["//"], smallvec![("/*", "*/")]),
        Docker       => (smallvec!["#"], smallvec![]),
        Forth        => (smallvec!["\\"], smallvec![("(", ")")]),
        FSharp       => (smallvec!["//"], smallvec![("(*", "*)")]),
        Julia        => (smallvec!["#"], smallvec![("#=", "=#")]),
        Lisp         => (smallvec![";"], smallvec![("#|", "|#")]),
        Lean         => (smallvec!["--"], smallvec![("/-", "-/")]),
        Lua          => (smallvec!["--"], smallvec![("--[[", "]]")]),
        // which one is right? = or =pod?
        // Perl => SM("#""=", "=cut"),
        Perl   => (smallvec!["#"], smallvec![("=pod", "=cut")]),
        Puppet => (smallvec!["#"], smallvec![]),
        Pyret  => (smallvec!["#"], smallvec![("#|", "|#")]),
        Python | Cython | Mojo => (smallvec!["#"], smallvec![("'''", "'''"), ("\"\"\"", "\"\"\"")]),
        Ruby   => (smallvec!["#"], smallvec![("=begin", "=end")]),
        Sql    => (smallvec!["--"], smallvec![("/*", "*/")]),

        Dhall | Haskell | Idris | Agda | PureScript | Elm => (smallvec!["--"], smallvec![("{-", "-}")]),

        ColdFusion    => (smallvec![],   smallvec![("<!---", "--->")]),
        Mustache      => (smallvec![],   smallvec![("{{!", "}}")]),
        Asp           => (smallvec!["'", "REM"], smallvec![]),
        AspNet        => (smallvec![],   smallvec![("<!--", "-->"), ("<%--", "-->")]),
        Autoconf      => (smallvec!["#", "dnl"], smallvec![]),
        FortranLegacy => (smallvec!["c", "C", "!", "*"], smallvec![]),
        Handlebars    => (smallvec![],   smallvec![("<!--", "-->"), ("{{!", "}}")]),
        Php           => (smallvec!["#", "//"], smallvec![("/*", "*/")]),
        PowerShell    => (smallvec!["#"], smallvec![("<#", "#>")]),

        Clojure | ClojureScript | ClojureC => (smallvec![";"], smallvec![]),

        Isabelle => {
            (
                smallvec!["--"],
                // Is that angle bracket utf8?  What's going to happen with that?
                smallvec![
                    ("{*", "*}"),
                    ("(*", "*)"),
                    ("‹", "›"),
                    ("\\<open>", "\\<close>"),
                ],
            )
        }

        Razor  => (smallvec![], smallvec![("<!--", "-->"), ("@*", "*@")]),
        Pascal => (smallvec!["//", "(*"], smallvec![("{", "}")]),
        Vue    => (smallvec!["//"], smallvec![("/*", "*/"), ("<!--", "-->")]),
        Svelte    => (smallvec!["//"], smallvec![("/*", "*/"), ("<!--", "-->")]),
        Text | Markdown | Json | IntelHex | Hex | ReStructuredText => no_comments,

        Oz | Prolog => prolog_style,

        Coq | Sml | Wolfram | OCaml => ml_style,

        Html | Polly | RubyHtml | XML => html_style,

        BourneShell | Make | Awk | CShell | Gherkin | Makefile | Nim | R | SaltStack | Tcl
        | Toml | Yaml | Zsh | Elixir => sh_style,


        // TODO(cgag): not 100% sure that yacc belongs here.
        AmbientTalk | C | CCppHeader | Rust | Yacc | ActionScript | ColdFusionScript | Css | Cpp | CUDA
        | CUDAHeader | CSharp | Dart | DeviceTree | Glsl | Go | Jai | Java | JavaScript | Jsx
        | Kotlin | Less | LinkerScript | ObjectiveC | ObjectiveCpp | OpenCl | Qcl | Sass | Scala | Swift
        | TypeScript | Tsx | UnrealScript | Stylus | Qml | Haxe | Groovy | Reason | Solidity | Ron => c_style,

        GDScript => sh_style,
        Nushell => sh_style,
        Liquid => (smallvec![], smallvec![("{% comment %}", "{% endcomment %}"), ("<!--", "-->")]),
        Jsp => (smallvec![], smallvec![("<%--", "--%>"), ("<!--", "-->")]),
        AsciiDoc => (smallvec!["//"], smallvec![("////", "////")]),
        Twig => (smallvec![], smallvec![("{#", "#}"), ("<!--", "-->")]),
        Slim => (smallvec!["/"], smallvec![]),
        Pug => (smallvec!["//"], smallvec![]),
        Hlsl => c_style,
        Vhdl => (smallvec!["--"], smallvec![]),
        SystemVerilog => c_style,
        Wenyan => no_comments,
        Verilog => c_style,

        Unrecognized => unreachable!(),
    }
}

/// A quote that opens a literal, inside which comment markers mean nothing.
/// Literals are only recognized when they end on the same line.
#[derive(Clone, Copy)]
enum Quote {
    /// A string closed by the same byte, with or without backslash escapes.
    Str(u8, bool),
    /// `'` opening a char literal, only when one follows (`'x'`, `'\n'`, `'\u{1F600}'`),
    /// so Rust lifetimes, Haskell primes and C++ digit separators stay plain code.
    Char,
}

fn quotes_for_lang(lang: Lang) -> &'static [Quote] {
    use Quote::*;
    const DQ: Quote = Str(b'"', true);
    const SQ: Quote = Str(b'\'', true);
    const BT: Quote = Str(b'`', true);

    match lang {
        AmbientTalk | C | CCppHeader | Cpp | CUDA | CUDAHeader | CSharp | D | DeviceTree | Glsl
        | Hlsl | Jai | Java | Julia | Kotlin | Lean | LinkerScript | ObjectiveC | ObjectiveCpp
        | OpenCl | Qcl | Reason | Ron | Rust | Scala | Swift | SystemVerilog | UnrealScript
        | Verilog | Yacc
        | Agda | Dhall | Elm | Haskell | Idris | PureScript
        | Coq | FSharp | OCaml | Sml => &[DQ, Char],

        Go => &[DQ, Char, Str(b'`', false)],

        JavaScript | Jsx | TypeScript | Tsx | Qml | Vue | Svelte => &[DQ, SQ, BT],

        ActionScript | CoffeeScript | ColdFusionScript | Css | Cython | Dart | Groovy | Haxe | Less
        | Lua | Mojo | Php | PowerShell | Python | Ruby | Sass | Solidity | Stylus => &[DQ, SQ],

        CMake | Nix | Terraform | Wolfram => &[DQ],

        Pascal | Sql => &[Str(b'\'', false), Str(b'"', false)],

        _ => &[],
    }
}

/// Whether a block comment start inside a block comment opens a nested one.
/// In C, Java, JS and most others it doesn't: `/* /* */` is one whole comment.
fn nested_comments_for_lang(lang: Lang) -> bool {
    match lang {
        Rust | Ron | Swift | Scala | Kotlin | Dart | Lean | Julia | Lisp | Isabelle
        | Agda | Dhall | Elm | Haskell | Idris | PureScript
        | Coq | FSharp | OCaml | Sml | Wolfram => true,
        _ => false,
    }
}

/// Whether a single-line comment marker after code on the same line starts a comment.
/// Only for languages whose literals are skipped, so "http://" isn't taken for one.
fn trailing_comments_for_lang(lang: Lang) -> bool {
    match lang {
        // CSS has no // comments, and url(http://...) needn't be quoted in any of these.
        // Vue and Svelte templates hold prose with bare links. Pascal lists (* as a single.
        Css | Less | Sass | Stylus | Vue | Svelte | Pascal | LinkerScript => false,
        _ => quotes_for_lang(lang).len() > 0,
    }
}

/// Whether `rest` starts with a single-line comment.
fn starts_single_comment(rest: &[u8], singles: &[&str], lang: Lang) -> bool {
    singles.iter().any(|single| {
        if !rest.starts_with(single.as_bytes()) {
            return false;
        }
        match lang {
            // In Haskell -- followed by a symbol, like --> or --|, is an operator.
            Agda | Dhall | Elm | Haskell | Idris | PureScript if *single == "--" => {
                let after = rest.iter().skip_while(|&&c| c == b'-').next();
                !matches!(after, Some(c) if b"!#$%&*+./<=>?@\\^|~:".contains(c))
            }
            _ => true,
        }
    })
}

/// If a literal opens at `pos`, returns the index just past its end.
fn skip_literal(line: &[u8], pos: usize, quotes: &[Quote]) -> Option<usize> {
    let b = line[pos];
    for quote in quotes {
        match *quote {
            Quote::Str(q, escapes) if q == b => {
                let mut i = pos + 1;
                while i < line.len() {
                    let c = line[i];
                    if c == q {
                        return Some(i + 1);
                    }
                    i += if escapes && c == b'\\' { 2 } else { 1 };
                }
                return None;
            }
            Quote::Char if b == b'\'' => {
                let next = *line.get(pos + 1)?;
                if next == b'\\' {
                    // pos + 2 is the escaped char, which may itself be a quote
                    let limit = min(pos + 12, line.len());
                    return line.get(pos + 3..limit)?
                        .iter()
                        .position(|&c| c == b'\'')
                        .map(|i| pos + 3 + i + 1);
                }
                if next == b'\'' {
                    return None;
                }
                let char_len = match next {
                    0x00..=0x7F => 1,
                    0xC0..=0xDF => 2,
                    0xE0..=0xEF => 3,
                    _ => 4,
                };
                let close = pos + 1 + char_len;
                return if line.get(close) == Some(&b'\'') { Some(close + 1) } else { None };
            }
            _ => {}
        }
    }
    None
}

struct ByteLinesState<'a> {
    buf: &'a [u8],
    pos: usize,
}

struct ByteLines<'a>(&'a [u8]);

impl<'a> ByteLines<'a> {
    fn lines(&self) -> ByteLinesState {
        ByteLinesState {
            buf: self.0,
            pos: 0,
        }
    }
}

impl<'a> Iterator for ByteLinesState<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<&'a [u8]> {
        match memchr(b'\n', &self.buf[self.pos..self.buf.len()]) {
            Some(n) => {
                let start = self.pos;
                self.pos = self.pos + n + 1;
                // - 1 to drop \n char
                Some(&self.buf[start..(self.pos - 1)])
            }
            None => {
                if self.pos == self.buf.len() {
                    return None;
                }
                let start = self.pos;
                self.pos = self.buf.len();
                Some(&self.buf[start..self.pos])
            }
        }
    }
}

// TODO(cgag): do we have to worry about the case of single line comments being nested in multis?
// I dn't think so but i should think about it.
pub fn count(filepath: &str) -> Count {
    count_lang(filepath, lang_from_ext(filepath))
}

pub fn count_lang(filepath: &str, lang: Lang) -> Count {
    let (singles, multis) = counter_config_for_lang(lang);
    let quotes = quotes_for_lang(lang);
    let trailing_comments = trailing_comments_for_lang(lang);
    let nested_comments = nested_comments_for_lang(lang);
    // Python's ''' and """ "comments" are strings, where \""" doesn't close them.
    // Only one that starts a line is a docstring; anywhere else it's code.
    let triple_quoted_strings = matches!(lang, Python | Cython | Mojo);

    let mfile = File::open(filepath);
    let mut file = match mfile {
        Ok(file) => file,
        Err(_) => {
            return Count::default();
        }
    };
    // TODO(cgag): set the size of this vec to size of the file + a byte? a reddit comment
    // somewhere says fs::read will do this ofr you.
    let mut bytes = vec![];
    file.read_to_end(&mut bytes).expect("nani?!");
    let bytes = without_bom(bytes);

    let mut c = Count::default();
    let mut multi_stack: Vec<(&str, &str)> = vec![];
    // The closing delimiter of a triple-quoted string that isn't a docstring.
    let mut open_string: Option<&str> = None;

    'line: for byte_line in ByteLines(&bytes).lines() {
        // Files in other ASCII-compatible encodings, like Latin-1 or GB18030, still count:
        // their invalid bytes become U+FFFD, and comment markers are ASCII.
        let decoded = String::from_utf8_lossy(byte_line);
        c.lines += 1;

        let line = decoded.trim_start();
        // should blanks within a comment count as blank or comment? This counts them as blank.
        if line.is_empty() {
            c.blank += 1;
            continue;
        };

        // if we match a single line comment, count it and go onto next line
        // TODO(cgag): is the multiline comment start symbol ever the shorter one?
        // if multi_stack.is_empty, then we're not currently in a multiline comment
        if multi_stack.is_empty() && open_string.is_none() {
            for single_start in singles.iter() {
                if line.starts_with(single_start) {
                    // if this single_start is a prefix of a multi_start,
                    // make sure that the line doesn't actually start with the multi_start
                    // TODO(cgag): donm't do this check here
                    // TODO(cgag): this assumption that the multi-line comment is always the longer one
                    //             may well be a terrible one
                    if multis.iter().any(|(m_start, _)| line.starts_with(m_start)) {
                        break;
                    }

                    c.comment += 1;
                    continue 'line;
                }
            }

            if multis.is_empty() {
                c.code += 1;
                continue 'line;
            }
        }

        if multi_stack.is_empty() && !multis.iter().any(|(start, end)| line.contains(start) || line.contains(end)) {
            c.code += 1;
            continue 'line;
        }

        let mut pos = 0;
        let mut found_code = if open_string.is_some() { multis.len() } else { 0 };
        let line_len = line.len();
        let contains_utf8 = (0..line_len).any(|i| !line.is_char_boundary(i));

        // A string prefix doesn't stop a docstring starting the line, as in r"""...""".
        if triple_quoted_strings && multi_stack.is_empty() && open_string.is_none() {
            let bytes = line.as_bytes();
            if matches!(bytes[0], b'r' | b'R' | b'u' | b'U')
                && multis.iter().any(|(start, _)| bytes[1..].starts_with(start.as_bytes()))
            {
                pos = 1;
            }
        }
        let line_start = pos;

        'outer: while pos < line_len {
            if let Some(end) = open_string {
                if line.as_bytes()[pos] == b'\\' {
                    pos += 2;
                } else if line.as_bytes()[pos..].starts_with(end.as_bytes()) {
                    pos += end.len();
                    open_string = None;
                } else {
                    pos += 1;
                }
                continue 'outer;
            }

            // Check for the end of the current comment before looking for starts, so
            // comments whose start and end are the same (like ''' in Python) can close.
            if let Some((_, end)) = multi_stack.last() {
                if triple_quoted_strings && line.as_bytes()[pos] == b'\\' {
                    pos += 2;
                    continue 'outer;
                }
                if line.as_bytes()[pos..].starts_with(end.as_bytes()) {
                    pos += end.len();
                    let _ = multi_stack.pop();
                    continue 'outer;
                }
                if !nested_comments {
                    pos += 1;
                    continue 'outer;
                }
            }

            // Skip string and char literals so a "/*" in one doesn't open a comment,
            // and stop at a trailing // comment so a "/*" in that doesn't either.
            // Starts are checked first, so Python's ''' still opens a docstring
            // and Lua's --[[ isn't taken for a -- comment.
            if multi_stack.is_empty() && quotes.len() > 0 {
                let rest = &line.as_bytes()[pos..];
                let maybe_literal = matches!(rest[0], b'"' | b'\'' | b'`');
                let maybe_single = trailing_comments
                    && singles.iter().any(|single| single.as_bytes()[0] == rest[0]);
                if (maybe_literal || maybe_single)
                    && !multis.iter().any(|(start, _)| rest.starts_with(start.as_bytes()))
                {
                    if maybe_single && starts_single_comment(rest, &singles, lang) {
                        break 'outer;
                    }
                    if maybe_literal {
                        if let Some(end) = skip_literal(line.as_bytes(), pos, quotes) {
                            pos = end;
                            found_code = multis.len();
                            continue 'outer;
                        }
                    }
                }
            }

            for multi in multis.iter() {
                let (start, end) = multi;
                let start_len = start.len();
                let end_len   = end.len();

                // TODO(cgag): this is almost ceratinly giving us incorrect results.  Say the
                // first multi is the longest.  If we advance position because the final byte
                // position of that multi hits unicode, we might have skipped over a perfectly
                // valid comment start that was unaffected by the unicode.
                if contains_utf8 {
                    for i in pos..pos + min(max(start_len, end_len) + 1, line_len - pos) {
                        if !line.is_char_boundary(i) {
                            pos += 1;
                            continue 'outer;
                        }
                    }
                }

                if pos + start_len <= line_len && &line[pos..pos + start_len] == *start {
                    pos += start_len;
                    if triple_quoted_strings && multi_stack.is_empty() && pos - start_len != line_start {
                        open_string = Some(*end);
                        found_code = multis.len();
                    } else {
                        multi_stack.push(*multi);
                    }
                    continue 'outer;
                }

                if multi_stack.is_empty() && pos < line_len && !&line[pos..pos + 1].chars().next().expect("whitespace check").is_whitespace() {
                    found_code += 1;
                }
            }
            pos += 1;
        }

        // TODO(cgag): can this ever be greater or was that just defensive coding
        if found_code >= multis.len() {
            c.code += 1;
        } else {
            c.comment += 1;
        }
    }

    c
}

/// A file's contents without its byte order mark, if it has one, and as UTF-8 if
/// the mark says UTF-16. Otherwise a mark at the start of the first line would hide
/// a comment there, and UTF-16's zero bytes would hide every comment and blank line.
fn without_bom(mut bytes: Vec<u8>) -> Vec<u8> {
    let big_endian = match bytes.get(..3) {
        Some(&[0xEF, 0xBB, 0xBF]) => {
            bytes.drain(..3);
            return bytes;
        }
        _ => match bytes.get(..2) {
            Some(&[0xFF, 0xFE]) => false,
            Some(&[0xFE, 0xFF]) => true,
            _ => return bytes,
        },
    };
    let pairs = bytes[2..].chunks_exact(2);
    let odd_byte = !pairs.remainder().is_empty();
    let mut units: Vec<u16> = pairs
        .map(|pair| {
            let pair = [pair[0], pair[1]];
            if big_endian { u16::from_be_bytes(pair) } else { u16::from_le_bytes(pair) }
        })
        .collect();
    if odd_byte {
        units.push(0xFFFD);
    }
    String::from_utf16_lossy(&units).into_bytes()
}

/// The extension of the language a script's #! line runs it with: "py" for
/// `#!/usr/bin/env python3`, `#!/usr/local/bin/python3.12 -u` or
/// `#!/usr/bin/env -S python3 -u`.
fn shebang_ext(path: &Path) -> Option<&'static str> {
    let file = File::open(path).ok()?;
    let mut first_line = vec![];
    BufReader::new(file.take(1024)).read_until(b'\n', &mut first_line).ok()?;
    let line = String::from_utf8_lossy(&first_line);
    let mut words = line.strip_prefix("#!")?.split_whitespace();
    let program_name = |word: &str| word.rsplit('/').next().unwrap_or(word).to_lowercase();
    let mut program = program_name(words.next()?);
    if program == "env" {
        // Skip env's options, like -S, and variables it sets, like PATH=/bin.
        program = program_name(words.find(|w| !w.starts_with('-') && !w.contains('='))?);
    }
    // python3.12 is python, tclsh8.6 is tclsh.
    let ext = match program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.') {
        "python" | "pypy" => "py",
        "sh" | "bash" | "dash" | "ash" | "ksh" | "mksh" => "sh",
        "zsh" => "zsh",
        "csh" | "tcsh" => "csh",
        "perl" => "pm",
        "ruby" | "jruby" => "rb",
        "node" | "nodejs" => "js",
        "ts-node" => "ts",
        "php" => "php",
        "lua" | "luajit" => "lua",
        "tclsh" | "wish" => "tcl",
        "awk" | "gawk" | "mawk" | "nawk" => "awk",
        "rscript" => "r",
        "julia" => "jl",
        "elixir" => "exs",
        "runhaskell" | "runghc" | "stack" => "hs",
        "nu" => "nu",
        "pwsh" | "powershell" => "ps1",
        "make" | "gmake" => "makefile",
        "racket" | "guile" | "sbcl" | "clisp" => "lisp",
        "groovy" => "groovy",
        "scala" => "scala",
        "swift" => "swift",
        "dart" => "dart",
        "crystal" => "cr",
        _ => return None,
    };
    Some(ext)
}
