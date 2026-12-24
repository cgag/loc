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
