2019-10-07: I really haven't been on top of accepting pull requests or looking at issues, you guy should definitely look at [SCC](https://github.com/boyter/scc).  It's faster and more accurate than this, and Boyter has written a great series of blog posts detailing how it got this way:  [https://boyter.org/posts/sloc-cloc-code/](https://boyter.org/posts/sloc-cloc-code/)

2018-03-08:
I saw a bunch of stars pop up and thought I should mention that tokei is smarter and more accurate so please give that a look and see if there are any wild discrepancies (mostly for your benefit but please let me know if so).  Tokei is linked below but it's also rust so `cargo install tokei` is all you need.  Also these benchmarks are quite old. I doubt cloc has changed but tokei probably has. 

`loc` is a tool for counting lines of code. It's a rust implementation of [cloc](http://cloc.sourceforge.net/), but it's more than 100x faster. There's another rust code counting tool called [tokei](https://github.com/Aaronepower/tokei), loc is ~2-10x faster than tokei, depending on how many files are being counted.

I can count my 400k file `src` directory (thanks npm) in just under 7 seconds with loc, in a 1m14s with tokei, and I'm not even willing to try with cloc.

Counting just the dragonflybsd codebase (~9 million lines):
  - loc: 1.09 seconds
  - tokei: 5.3 seconds
  - cloc: 1 minute, 50 seconds

### Installation

There are binaries available on the [releases page](https://github.com/cgag/loc/releases), thanks to the wonderful rust-everywhere project and travisci. For anyone familiar with Rust there's `cargo install loc`.
If you want to install Rust/Cargo, this is probably the easiest way: [https://www.rustup.rs/](https://www.rustup.rs/).

#### Windows

`loc` should now compile on Windows, but you can also run it under Windows using linux emulation:

> You can run `loc` on Windows 10 Anniversary Update build 14393 or later using the [Windows Subsystem for Linux](https://msdn.microsoft.com/de-de/commandline/wsl/install_guide?f=255&MSPPError=-2147217396). Simply download the Linux distribution from the [releases page](https://github.com/cgag/loc/releases), and run it in `bash` using a WSL-compatible path (e.g. `/mnt/c/Users/Foo/Repo/` instead of `C:\Users\Foo\Repo`).

### Usage

By default, `loc` will count lines of code in a target directory:

``` shell
$ loc
--------------------------------------------------------------------------------
 Language          Files      Lines      Blank    Comment       Code     % Code
--------------------------------------------------------------------------------
 Lua                   4     387098      24193     193549     169356      98.1%
 Rust                  9       2469        210        113       2146       1.2%
 C                     8        733         77        168        488       0.3%
 Markdown              2        395         46          0        349       0.2%
 Terraform             1         89         13         11         65       0.0%
 Bourne Shell          3         84         18          7         59       0.0%
 Python                9         62          3         26         33       0.0%
 Ada                   2         53         12          9         32       0.0%
 Toml                  1         25          4          0         21       0.0%
 PowerShell            2         32          8          9         15       0.0%
 Solidity              1         16          3          3         10       0.0%
 Gherkin               1         12          2          2          8       0.0%
 Groovy                1         17          1         10          6       0.0%
 Haskell               2         18          4          9          5       0.0%
 Zig                   1          9          2          2          5       0.0%
 JavaScript            1          6          0          2          4       0.0%
 Nix                   1          8          2          3          3       0.0%
 OCaml                 1         13          4          6          3       0.0%
 Reason                1         13          4          6          3       0.0%
 Handlebars            1          4          0          2          2       0.0%
 Ruby                  1          4          0          2          2       0.0%
 Vue                   1          2          0          1          1       0.0%
--------------------------------------------------------------------------------
 Total                54     391162      24606     193940     172616     100.0%
--------------------------------------------------------------------------------
```

You can also pass one or many targets for it to inspect

``` shell
$ loc ci benches
--------------------------------------------------------------------------------
 Language          Files      Lines      Blank    Comment       Code     % Code
--------------------------------------------------------------------------------
 Bourne Shell          3         84         18          7         59      69.4%
 PowerShell            1         23          7          3         13      15.3%
 Rust                  1         17          4          0         13      15.3%
--------------------------------------------------------------------------------
 Total                 5        124         29         10         85     100.0%
--------------------------------------------------------------------------------
```

To see stats for *each file* parsed, pass the `--files` (or `-f`) flag:

```sh
$ loc --files src
--------------------------------------------------------------------------------
 Language          Files      Lines      Blank    Comment       Code     % Code
--------------------------------------------------------------------------------
--------------------------------------------------------------------------------
 Rust                  3       1777        138        102       1537     100.0%
--------------------------------------------------------------------------------
|src/lib.rs                    1035         79         61        895      58.2%
|src/main.rs                    513         42         24        447      29.1%
|src/mapping.rs                 229         17         17        195      12.7%
```

By default, the columns will be sorted by `Code` counted in descending order. You can select a different column to sort
using the `--sort` flag. The last column shows each row's share of the total for that column (of code when sorting by
`Language`):

``` shell
$ loc --files --sort Comment ci
--------------------------------------------------------------------------------
 Language          Files      Lines      Blank    Comment       Code  % Comment
--------------------------------------------------------------------------------
--------------------------------------------------------------------------------
 Bourne Shell          3         84         18          7         59      70.0%
--------------------------------------------------------------------------------
|ci/before_deploy.sh             33          9          3         21      30.0%
|ci/script.sh                    24          6          3         15      30.0%
|ci/install.sh                   27          3          1         23      10.0%
--------------------------------------------------------------------------------
 PowerShell            1         23          7          3         13      30.0%
--------------------------------------------------------------------------------
|ci/before_deploy.ps1            23          7          3         13      30.0%
```

For scripts and other tools, `--json` and `--csv` print the same counts in a machine-readable
format. Both work with `--files` and `--sort`:

```sh
$ loc --json src
{
  "languages": [
    {"language": "Rust", "files": 3, "lines": 1777, "blank": 138, "comment": 102, "code": 1537}
  ],
  "total": {"files": 3, "lines": 1777, "blank": 138, "comment": 102, "code": 1537}
}
```

```sh
$ loc --csv --files src
path,language,lines,blank,comment,code
src/lib.rs,Rust,1035,79,61,895
src/main.rs,Rust,513,42,24,447
src/mapping.rs,Rust,229,17,17,195
```

`loc` can also be called with regexes to match and/or exclude files.

``` shell
$ loc --include 'count'
--------------------------------------------------------------------------------
 Language          Files      Lines      Blank    Comment       Code     % Code
--------------------------------------------------------------------------------
 Rust                  2        534         53          2        479     100.0%
--------------------------------------------------------------------------------
 Total                 2        534         53          2        479     100.0%
--------------------------------------------------------------------------------
```

``` shell
loc --exclude 'sh$'
--------------------------------------------------------------------------------
 Language          Files      Lines      Blank    Comment       Code     % Code
--------------------------------------------------------------------------------
 Lua                   4     387098      24193     193549     169356      98.1%
 Rust                  9       2469        210        113       2146       1.2%
 C                     8        733         77        168        488       0.3%
 Markdown              2        395         46          0        349       0.2%
 Terraform             1         89         13         11         65       0.0%
 Python                9         62          3         26         33       0.0%
 Ada                   2         53         12          9         32       0.0%
 Toml                  1         25          4          0         21       0.0%
 PowerShell            2         32          8          9         15       0.0%
 Solidity              1         16          3          3         10       0.0%
 Gherkin               1         12          2          2          8       0.0%
 Groovy                1         17          1         10          6       0.0%
 Haskell               2         18          4          9          5       0.0%
 Zig                   1          9          2          2          5       0.0%
 JavaScript            1          6          0          2          4       0.0%
 Nix                   1          8          2          3          3       0.0%
 OCaml                 1         13          4          6          3       0.0%
 Reason                1         13          4          6          3       0.0%
 Handlebars            1          4          0          2          2       0.0%
 Ruby                  1          4          0          2          2       0.0%
 Vue                   1          2          0          1          1       0.0%
--------------------------------------------------------------------------------
 Total                51     391078      24588     193933     172557     100.0%
--------------------------------------------------------------------------------
```

Files with extensions loc doesn't know are skipped; `loc --files` lists how many it skipped of each. To count them
as a language loc knows, so its comments are recognized, use `--map EXT=LANG`. It can be repeated, and it also
overrides loc's own choices:

``` shell
$ loc --map circom=C --map hdbs=Handlebars
```

`LANG` is a name loc shows, in any case, like `C`, `Python` or `"Plain Text"`, or its one-word form, like `Text`
or `Cpp`. Mapping to `Text` counts the lines without looking for comments. To make a mapping stick, add it to
`~/.config/loc-mapping.txt`, for every project or for one:

```
.circom C
.hdbs Handlebars /Users/me/Projects/some-project
```

`--map` wins over the file, and a line for a project wins over one without.


### Known Issues
Fortran has a rule that comments must start with the first character of a line. I only check if it's the first non-whitespace character of a line. I don't know
how often this is a problem in real code.  I would think not often.

Comments inside string literals: You can get incorrect counts if your code has something like this:

```
x = "/* I haven't slept \
for 10 days \
because that would be too long \
*/";
```

loc counts the first line and last lines correctly as code, but the middle
lines will be incorrectly counted as comments.

Ignored and hidden files:

By default, loc respects .gitignore/.ignore files, and ignores hidden files and directories.  You can count disregard
ignore files with `loc -u`, and include hidden files/dirs with `loc -uu`.

Extensions shared by several languages:

Some extensions are used by more than one language, like `.pl` (Perl and Prolog). When loc finds such files in a
project it asks which language the project uses, and saves the answer in `~/.config/loc-mapping.txt`. A project
is the nearest directory with a `.git` in it, or the directory loc was run on. When loc isn't run in a terminal it
doesn't ask, and counts the files as the first language listed (Perl for `.pl`). The file has one line per choice,
and `--map pl=Prolog` overrides it for one run:

```
.pl Prolog /Users/me/Projects/some-project
```

### Supported Languages

- ActionScript
- Ada
- Agda
- AmbientTalk
- AsciiDoc
- ASP
- ASP.NET
- Assembly
- Autoconf
- Awk
- Batch
- Bourne Shell
- C
- C Shell
- C/C++ Header
- C#
- C++
- Clojure
- CoffeeScript
- ColdFusion
- ColdFusionScript
- Coq
- CSS
- CUDA
- CUDA Header
- Cython
- D
- Dart
- DeviceTree
- Erlang
- Forth
- FORTRAN Legacy
- FORTRAN Modern
- F# (Fsharp)
- GDScript
- GLSL
- Go
- Groovy
- Handlebars
- Haskell
- Hex
- HLSL
- HTML
- Idris
- INI
- Intel Hex
- Isabelle
- Jai
- Java
- JavaScript
- JSON
- JSP
- Jsx
- Julia
- Kotlin
- Lean
- Less
- LinkerScript
- Liquid
- Lisp
- Lua
- Make
- Makefile
- Markdown
- Mojo
- Mustache
- Nim
- Nix
- Nushell
- Objective-C
- Objective-C++
- OCaml
- OpenCL
- Oz
- Pascal
- Perl
- PHP
- Plain Text
- Polly
- PowerShell
- Prolog
- Protobuf
- Pug
- Pyret
- Python
- Qcl
- QML
- R
- Razor
- reStructuredText
- Ruby
- RubyHtml
- Rust
- SaltStack
- Sass
- Scala
- Slim
- SML
- Solidity
- SQL
- Stylus
- Swift
- SystemVerilog
- Tcl
- Terraform
- TeX
- Toml
- TypeScript
- Tsx
- Twig
- UnrealScript
- Verilog
- VHDL
- VimL
- Wenyan
- Wolfram
- XML
- Yacc
- YAML
- Zig
- Z Shell

## Attributions

This project contains code from [Tokei](https://github.com/Aaronepower/tokei) by [Aaronepower](https://github.com/Aaronepower) and [ripgrep](https://github.com/BurntSushi/ripgrep) by [BurntSushi](https://github.com/BurntSushi).

### Contributors
