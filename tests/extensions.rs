extern crate loc;

use loc::{lang_from_ext, Lang};

#[test]
fn common_extensions_are_recognized() {
    let expected = [
        ("a.htm", Lang::Html), ("a.xhtml", Lang::Html),
        ("a.cjs", Lang::JavaScript), ("a.mts", Lang::TypeScript), ("a.cts", Lang::TypeScript),
        ("a.h++", Lang::CCppHeader), ("a.inl", Lang::CCppHeader), ("a.ipp", Lang::CCppHeader),
        ("a.pch", Lang::CCppHeader),
        ("a.bash", Lang::BourneShell), ("a.ksh", Lang::BourneShell),
        ("a.csx", Lang::CSharp), ("a.fsi", Lang::FSharp), ("a.edn", Lang::Clojure),
        ("a.razor", Lang::Razor), ("a.mdx", Lang::Markdown), ("a.rmd", Lang::Markdown),
        ("a.pyi", Lang::Python), ("a.gemspec", Lang::Ruby), ("a.ru", Lang::Ruby),
        ("tests/data/no/such/Gemfile", Lang::Ruby), ("tests/data/no/such/Rakefile", Lang::Ruby),
        ("a.sbt", Lang::Scala), ("a.gradle", Lang::Groovy), ("a.tfvars", Lang::Terraform),
        ("a.dockerfile", Lang::Docker),
        ("a.xaml", Lang::XML), ("a.csproj", Lang::XML), ("a.fsproj", Lang::XML), ("a.vbproj", Lang::XML),
        // Generated files stay skipped.
        ("a.svg", Lang::Unrecognized), ("a.plist", Lang::Unrecognized), ("a.xib", Lang::Unrecognized),
    ];
    for &(path, lang) in expected.iter() {
        assert_eq!(lang_from_ext(path), lang, "{}", path);
    }
}

#[test]
fn scripts_are_recognized_by_their_shebang() {
    let dir = concat!(env!("CARGO_TARGET_TMPDIR"), "/shebangs");
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let expected = [
        ("py-env", "#!/usr/bin/env python3", Lang::Python),
        ("py-version", "#!/usr/local/bin/python3.12 -u", Lang::Python),
        ("py-env-s", "#!/usr/bin/env -S python3 -u", Lang::Python),
        ("bash-env", "#!/usr/bin/env -i PATH=/bin bash", Lang::BourneShell),
        ("sh-space", "#! /bin/sh", Lang::BourneShell),
        ("sh-crlf", "#!/bin/sh\r", Lang::BourneShell),
        ("zsh", "#!/usr/bin/env zsh", Lang::Zsh),
        ("perl", "#!/usr/bin/perl -w", Lang::Perl),
        ("node", "#!/usr/bin/env node", Lang::JavaScript),
        ("tcl", "#!/usr/bin/env tclsh8.6", Lang::Tcl),
        ("make", "#!/usr/bin/make -f", Lang::Makefile),
        // The #! line wins over a name that looks like an extension.
        ("r", "#!/usr/bin/env python", Lang::Python),
        // And it's used for extensions loc doesn't know.
        ("tool.cgi", "#!/usr/bin/perl", Lang::Perl),
        // But not over ones it does.
        ("tool.rb", "#!/bin/sh", Lang::Ruby),
        ("deno", "#!/usr/bin/env deno", Lang::Unrecognized),
        ("plain", "no shebang", Lang::Unrecognized),
    ];
    for &(name, first_line, lang) in expected.iter() {
        let path = format!("{}/{}", dir, name);
        std::fs::write(&path, format!("{}\nx\n", first_line)).unwrap();
        assert_eq!(lang_from_ext(&path), lang, "{}", first_line);
    }
}
