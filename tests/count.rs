extern crate loc;

use loc::*;

// Because I can.  Seems bad though. Need a test runner with better output, or neeed to learn
macro_rules! test_count {
    ($path:expr, $exp:expr, $count:ident, $code:ident, $comment:ident, $blank:ident, $lines:ident) => (
        #[test]
        fn $count() {
            assert_eq!($exp, count($path));
        }

        #[test]
        fn $code() {
            assert_eq!($exp.code, count($path).code)
        }

        #[test]
        fn $comment() {
            assert_eq!($exp.comment, count($path).comment)
        }

        #[test]
        fn $blank() {
            assert_eq!($exp.blank, count($path).blank)
        }

        #[test]
        fn $lines() {
            assert_eq!($exp.lines, count($path).lines)
        }
    )
}

const PLASMA: &'static str = "tests/data/plasma.c";
const PLASMA_EXPECTED: Count = Count {
    code: 32032,
    blank: 8848,
    comment: 3792,
    lines: 44672,
};

test_count![PLASMA, PLASMA_EXPECTED, t_plasma_count, t_plasma_code, t_plasma_comment, t_plasma_blank, t_plasma_lines];

const FE: &'static str = "tests/data/fe25519.c";
const FE_EXPECTED: Count = Count {
    code: 278,
    blank: 51,
    comment: 8,
    lines: 278 + 51 + 8,
};

test_count![FE, FE_EXPECTED, test_fe_count, test_fe_code, test_fe_comment, test_fe_blank, test_fe_lines];

const EBC: &'static str = "tests/data/ebcdic.c";
const EBC_EXPECTED: Count = Count {
    code: 165,
    blank: 18,
    comment: 101,
    lines: 165 + 18 + 101,
};

test_count![EBC, EBC_EXPECTED, ebc_count, ebc_code, ebc_comment, evc_blank, ebc_lines];

const DUMB: &'static str = "tests/data/dumb.c";
const DUMB_EXPECTED: Count = Count {
    code: 2,
    blank: 0,
    comment: 3,
    lines: 5,
};
test_count![DUMB, DUMB_EXPECTED, dumb_count, dumb_code, dumb_comment, dumb_blank, dumb_lines];

const IPL: &'static str = "tests/data/ipl_funcs.c";
const IPL_EXPECTED: Count = Count {
    code: 25,
    blank: 6,
    comment: 43,
    lines: 25 + 6 + 43,
};
test_count![IPL, IPL_EXPECTED, ipl_count, ipl_code, ipl_comment, ipl_blank, ipl_lines];

const LUA: &'static str = "tests/data/lua.lua";
const LUA_EXPECTED: Count = Count {
    code: 7,
    blank: 1,
    comment: 8,
    lines: 7 + 8 + 1,
};
test_count![LUA, LUA_EXPECTED, lua_count, lua_code, lua_comment, lua_blank, lua_lines];

const RUBY: &'static str = "tests/data/test.rb";
const RUBY_EXPECTED: Count = Count {
    code: 2,
    blank: 0,
    comment: 2,
    lines: 2+2,
};
test_count![RUBY, RUBY_EXPECTED, ruby_count, ruby_code, ruby_comment, ruby_blank, ruby_lines];

const OCAML: &'static str = "tests/data/ocaml.ml";
const OCAML_EXPECTED: Count = Count {
    code: 3,
    blank: 4,
    comment: 6,
    lines: 3+4+6,
};
test_count![OCAML, OCAML_EXPECTED, ocaml_count, ocaml_code, ocaml_comment, ocaml_blank, ocaml_lines];

const REASON: &'static str = "tests/data/reason.re";
const REASON_EXPECTED: Count = Count {
    code: 3,
    blank: 4,
    comment: 6,
    lines: 3+4+6,
};
test_count![REASON, REASON_EXPECTED, reason_count, reason_code, reason_comment, reason_blank, reason_lines];


// single only
const ADA: &'static str = "tests/data/ada.ada";
const ADA_EXPECTED: Count = Count {
    code: 4,
    blank: 0,
    comment: 3,
    lines: 4+3,
};
test_count![ADA, ADA_EXPECTED, ada_count, ada_code, ada_comment, ada_blank, ada_lines];

const GHERKIN: &'static str = "tests/data/gherkin.feature";
const GHERKIN_EXPECTED: Count = Count {
    code: 8,
    blank: 2,
    comment: 2,
    lines: 8+2+2,
};
test_count![GHERKIN, GHERKIN_EXPECTED, gherkin_count, gherkin_code, gherkin_comment, gherkin_blank, gherkin_lines];

const GROOVY: &'static str = "tests/data/test.groovy";
const GROOVY_EXPECTED: Count = Count {
    code: 6,
    blank: 1,
    comment: 10,
    lines: 6+1+10,
};
test_count![GROOVY, GROOVY_EXPECTED, groovy_count, groovy_code, groovy_comment, groovy_blank, groovy_lines];

const TERRAFORM: &'static str = "tests/data/test.tf";
const TERRAFORM_EXPECTED: Count = Count {
    code: 65,
    blank: 13,
    comment: 11,
    lines: 65+13+11,
};
test_count![TERRAFORM, TERRAFORM_EXPECTED, terraform_count, terraform_code, terraform_comment, terraform_blank, terraform_lines];

const ZIG: &'static str = "tests/data/zig.zig";
const ZIG_EXPECTED: Count = Count {
    code: 5,
    blank: 2,
    comment: 2,
    lines: 5+2+2,
};
test_count![ZIG, ZIG_EXPECTED, zig_count, zig_code, zig_comment, zig_blank, zig_lines];

const NIX: &'static str = "tests/data/test.nix";
const NIX_EXPECTED: Count = Count {
    code: 3,
    blank: 2,
    comment: 3,
    lines: 3+2+3,
};
test_count![NIX, NIX_EXPECTED, nix_count, nix_code, nix_comment, nix_blank, nix_lines];

const POWERSHELL: &'static str = "tests/data/test.ps1";
const POWERSHELL_EXPECTED: Count = Count {
    code: 2,
    blank: 1,
    comment: 6,
    lines: 2+1+6,
};
test_count![POWERSHELL, POWERSHELL_EXPECTED, powershell_count, powershell_code, powershell_comment, powershell_blank, powershell_lines];

const HANDLEBARS: &'static str = "tests/data/test.handlebars";
const HANDLEBARS_EXPECTED: Count = Count {
    code: 2,
    blank: 0,
    comment: 2,
    lines: 2+0+2,
};
test_count![HANDLEBARS,
            HANDLEBARS_EXPECTED,
            handlebars_count,
            handlebars_code,
            handlebars_comment,
            handlebars_blank,
            handlebars_lines];

const NESTED_HASKELL: &'static str = "tests/data/nested-comments.hs";
const NESTED_HASKELL_EXPECTED: Count = Count {
    code: 2,
    blank: 4,
    comment: 8,
    lines: 2+4+8,
};
test_count![NESTED_HASKELL,
            NESTED_HASKELL_EXPECTED,
            nested_haskell_count,
            nested_haskell_code,
            nested_haskell_comment,
            nested_haskell_blank,
            nested_haskell_lines];

const SOLIDITY: &'static str = "tests/data/test.sol";
const SOLIDITY_EXPECTED: Count = Count {
    code: 10,
    blank: 3,
    comment: 3,
    lines: 10+3+3,
};
test_count![SOLIDITY,
            SOLIDITY_EXPECTED,
            solidity_count,
            solidity_code,
            solidity_comment,
            solidity_blank,
            solidity_lines];

const PYTHON_DOCSTRING: &'static str = "tests/data/docstring.py";
const PYTHON_DOCSTRING_EXPECTED: Count = Count {
    code: 4,
    blank: 1,
    comment: 4,
    lines: 4+1+4,
};
test_count![PYTHON_DOCSTRING,
            PYTHON_DOCSTRING_EXPECTED,
            python_docstring_count,
            python_docstring_code,
            python_docstring_comment,
            python_docstring_blank,
            python_docstring_lines];

const PYTHON_DOUBLE_DOCSTRING: &'static str = "tests/data/docstring_double.py";
const PYTHON_DOUBLE_DOCSTRING_EXPECTED: Count = Count {
    code: 3,
    blank: 0,
    comment: 3,
    lines: 3+0+3,
};
test_count![PYTHON_DOUBLE_DOCSTRING,
            PYTHON_DOUBLE_DOCSTRING_EXPECTED,
            python_double_docstring_count,
            python_double_docstring_code,
            python_double_docstring_comment,
            python_double_docstring_blank,
            python_double_docstring_lines];

const STRINGS_C: &'static str = "tests/data/strings.c";
const STRINGS_C_EXPECTED: Count = Count {
    code: 9,
    blank: 1,
    comment: 3,
    lines: 9+1+3,
};
test_count![STRINGS_C,
            STRINGS_C_EXPECTED,
            strings_c_count,
            strings_c_code,
            strings_c_comment,
            strings_c_blank,
            strings_c_lines];

const STRINGS_RS: &'static str = "tests/data/strings.rs";
const STRINGS_RS_EXPECTED: Count = Count {
    code: 6,
    blank: 0,
    comment: 1,
    lines: 6+0+1,
};
test_count![STRINGS_RS,
            STRINGS_RS_EXPECTED,
            strings_rs_count,
            strings_rs_code,
            strings_rs_comment,
            strings_rs_blank,
            strings_rs_lines];

const STRINGS_JS: &'static str = "tests/data/strings.js";
const STRINGS_JS_EXPECTED: Count = Count {
    code: 4,
    blank: 0,
    comment: 2,
    lines: 4+0+2,
};
test_count![STRINGS_JS,
            STRINGS_JS_EXPECTED,
            strings_js_count,
            strings_js_code,
            strings_js_comment,
            strings_js_blank,
            strings_js_lines];

const STRINGS_PY: &'static str = "tests/data/strings.py";
const STRINGS_PY_EXPECTED: Count = Count {
    code: 3,
    blank: 0,
    comment: 3,
    lines: 3+0+3,
};
test_count![STRINGS_PY,
            STRINGS_PY_EXPECTED,
            strings_py_count,
            strings_py_code,
            strings_py_comment,
            strings_py_blank,
            strings_py_lines];

const TRAILING_C: &'static str = "tests/data/trailing.c";
const TRAILING_C_EXPECTED: Count = Count {
    code: 4,
    blank: 0,
    comment: 2,
    lines: 4+0+2,
};
test_count![TRAILING_C,
            TRAILING_C_EXPECTED,
            trailing_c_count,
            trailing_c_code,
            trailing_c_comment,
            trailing_c_blank,
            trailing_c_lines];

const TRAILING_PY: &'static str = "tests/data/trailing.py";
const TRAILING_PY_EXPECTED: Count = Count {
    code: 6,
    blank: 0,
    comment: 0,
    lines: 6+0+0,
};
test_count![TRAILING_PY,
            TRAILING_PY_EXPECTED,
            trailing_py_count,
            trailing_py_code,
            trailing_py_comment,
            trailing_py_blank,
            trailing_py_lines];

const TRAILING_LUA: &'static str = "tests/data/trailing.lua";
const TRAILING_LUA_EXPECTED: Count = Count {
    code: 3,
    blank: 0,
    comment: 1,
    lines: 3+0+1,
};
test_count![TRAILING_LUA,
            TRAILING_LUA_EXPECTED,
            trailing_lua_count,
            trailing_lua_code,
            trailing_lua_comment,
            trailing_lua_blank,
            trailing_lua_lines];

const TRAILING_HS: &'static str = "tests/data/trailing.hs";
const TRAILING_HS_EXPECTED: Count = Count {
    code: 3,
    blank: 0,
    comment: 1,
    lines: 3+0+1,
};
test_count![TRAILING_HS,
            TRAILING_HS_EXPECTED,
            trailing_hs_count,
            trailing_hs_code,
            trailing_hs_comment,
            trailing_hs_blank,
            trailing_hs_lines];

const ESCAPED_DOCSTRING: &'static str = "tests/data/escaped_docstring.py";
const ESCAPED_DOCSTRING_EXPECTED: Count = Count {
    code: 3,
    blank: 0,
    comment: 5,
    lines: 3+0+5,
};
test_count![ESCAPED_DOCSTRING,
            ESCAPED_DOCSTRING_EXPECTED,
            escaped_docstring_count,
            escaped_docstring_code,
            escaped_docstring_comment,
            escaped_docstring_blank,
            escaped_docstring_lines];

const TRIPLE_STRINGS_PY: &'static str = "tests/data/triple_strings.py";
const TRIPLE_STRINGS_PY_EXPECTED: Count = Count {
    code: 10,
    blank: 0,
    comment: 4,
    lines: 10+0+4,
};
test_count![TRIPLE_STRINGS_PY,
            TRIPLE_STRINGS_PY_EXPECTED,
            triple_strings_py_count,
            triple_strings_py_code,
            triple_strings_py_comment,
            triple_strings_py_blank,
            triple_strings_py_lines];

const NESTED_C: &'static str = "tests/data/nested.c";
const NESTED_C_EXPECTED: Count = Count {
    code: 2,
    blank: 0,
    comment: 4,
    lines: 2+0+4,
};
test_count![NESTED_C,
            NESTED_C_EXPECTED,
            nested_c_count,
            nested_c_code,
            nested_c_comment,
            nested_c_blank,
            nested_c_lines];

const NESTED_RS: &'static str = "tests/data/nested.rs";
const NESTED_RS_EXPECTED: Count = Count {
    code: 2,
    blank: 0,
    comment: 4,
    lines: 2+0+4,
};
test_count![NESTED_RS,
            NESTED_RS_EXPECTED,
            nested_rs_count,
            nested_rs_code,
            nested_rs_comment,
            nested_rs_blank,
            nested_rs_lines];

const NESTED_PY: &'static str = "tests/data/nested.py";
const NESTED_PY_EXPECTED: Count = Count {
    code: 1,
    blank: 0,
    comment: 3,
    lines: 1+0+3,
};
test_count![NESTED_PY,
            NESTED_PY_EXPECTED,
            nested_py_count,
            nested_py_code,
            nested_py_comment,
            nested_py_blank,
            nested_py_lines];

const NESTED_VUE: &'static str = "tests/data/nested.vue";
const NESTED_VUE_EXPECTED: Count = Count {
    code: 1,
    blank: 0,
    comment: 1,
    lines: 1+0+1,
};
test_count![NESTED_VUE,
            NESTED_VUE_EXPECTED,
            nested_vue_count,
            nested_vue_code,
            nested_vue_comment,
            nested_vue_blank,
            nested_vue_lines];

const LATIN1_C: &'static str = "tests/data/latin1.c";
const LATIN1_C_EXPECTED: Count = Count {
    code: 3,
    blank: 1,
    comment: 4,
    lines: 3+1+4,
};
test_count![LATIN1_C,
            LATIN1_C_EXPECTED,
            latin1_c_count,
            latin1_c_code,
            latin1_c_comment,
            latin1_c_blank,
            latin1_c_lines];

const GB18030_LUA: &'static str = "tests/data/gb18030.lua";
const GB18030_LUA_EXPECTED: Count = Count {
    code: 2,
    blank: 0,
    comment: 4,
    lines: 2+0+4,
};
test_count![GB18030_LUA,
            GB18030_LUA_EXPECTED,
            gb18030_lua_count,
            gb18030_lua_code,
            gb18030_lua_comment,
            gb18030_lua_blank,
            gb18030_lua_lines];

const LATIN1_SCRIPT: &'static str = "tests/data/latin1_script";
const LATIN1_SCRIPT_EXPECTED: Count = Count {
    code: 1,
    blank: 0,
    comment: 2,
    lines: 1+0+2,
};
test_count![LATIN1_SCRIPT,
            LATIN1_SCRIPT_EXPECTED,
            latin1_script_count,
            latin1_script_code,
            latin1_script_comment,
            latin1_script_blank,
            latin1_script_lines];

#[test]
fn latin1_script_lang() {
    assert_eq!(Lang::Python, lang_from_ext(LATIN1_SCRIPT));
}

const UTF16LE_XML: &'static str = "tests/data/utf16le.xml";
const UTF16_XML_EXPECTED: Count = Count {
    code: 4,
    blank: 1,
    comment: 4,
    lines: 4+1+4,
};
test_count![UTF16LE_XML,
            UTF16_XML_EXPECTED,
            utf16le_xml_count,
            utf16le_xml_code,
            utf16le_xml_comment,
            utf16le_xml_blank,
            utf16le_xml_lines];

const UTF16BE_XML: &'static str = "tests/data/utf16be.xml";
test_count![UTF16BE_XML,
            UTF16_XML_EXPECTED,
            utf16be_xml_count,
            utf16be_xml_code,
            utf16be_xml_comment,
            utf16be_xml_blank,
            utf16be_xml_lines];

const UTF8_BOM_C: &'static str = "tests/data/utf8_bom.c";
const UTF8_BOM_C_EXPECTED: Count = Count {
    code: 2,
    blank: 1,
    comment: 2,
    lines: 2+1+2,
};
test_count![UTF8_BOM_C,
            UTF8_BOM_C_EXPECTED,
            utf8_bom_c_count,
            utf8_bom_c_code,
            utf8_bom_c_comment,
            utf8_bom_c_blank,
            utf8_bom_c_lines];
