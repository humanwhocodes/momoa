use momoa::*;
use test_case::test_case;

#[test_case("false", TokenKind::Boolean ; "tokenize_false")]
#[test_case("true", TokenKind::Boolean ; "tokenize_true")]
#[test_case("null", TokenKind::Null ; "tokenize_null")]
fn should_tokenize_keywords(code: &str, kind: TokenKind) {
    let result = json::tokenize(code).unwrap();
    assert_eq!(result[0].kind, kind);
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 1,
            offset: 0
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 1,
            column: code.len() + 1,
            offset: code.len()
        }
    );
}

#[test_case("43e2" ; "tokenize_e_number")]
#[test_case("41.3e+2" ; "tokenize_e_plus_number")]
#[test_case("238e-2" ; "tokenize_e_minus_number")]
#[test_case("250" ; "tokenize_integer")]
#[test_case("-123" ; "tokenize_negative_integer")]
#[test_case("0.1" ; "tokenize_float")]
#[test_case("-23.12" ; "tokenize_negative_float")]
#[test_case("0" ; "tokenize_zero")]
#[test_case("1" ; "tokenize_single_digit")]
#[test_case("-1345.98324978324780943" ; "tokenize_negative_long_float")]
fn should_tokenize_numbers(code: &str) {
    let result = json::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::Number);
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 1,
            offset: 0
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 1,
            column: code.len() + 1,
            offset: code.len()
        }
    );
}

#[test]
#[should_panic(expected = "Unexpected end of input found.")]
fn should_panic_unexpected_end_of_input_reading_minus() {
    json::tokenize("-").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected end of input found.")]
fn should_panic_unexpected_end_of_input_reading_float() {
    json::tokenize("5.").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character 'e' found. (1:3)")]
fn should_panic_decimal_point_without_digit_before_exponent() {
    json::tokenize("5.e2").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character ',' found. (1:3)")]
fn should_panic_decimal_point_without_digit_before_comma() {
    json::tokenize("5.,").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character '1' found.")]
fn should_panic_unexpected_start_of_number() {
    json::tokenize("01").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character 'e' found.")]
fn should_panic_unexpected_e() {
    json::tokenize("-e").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character '.' found.")]
fn should_panic_unexpected_start_with_dot() {
    json::tokenize(".1").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected end of input found.")]
fn should_panic_unexpected_end_after_e() {
    json::tokenize("25e").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected end of input found.")]
fn should_panic_unexpected_plus_after_e() {
    json::tokenize("3E+").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected end of input found.")]
fn should_panic_unexpected_minus_after_e() {
    json::tokenize("33e-").unwrap();
}

#[test_case("\"hello\"" ; "simple")]
#[test_case("\"hello\\u32AF\"" ; "unicode_escape")]
#[test_case("\"\\n\\r\\t\\f\\\"\\b\"" ; "normal_escapes")]
fn should_tokenize_strings(code: &str) {
    let result = json::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::String);
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 1,
            offset: 0
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 1,
            column: code.len() + 1,
            offset: code.len()
        }
    );
}

#[test]
fn should_reject_raw_control_characters_in_strings() {
    for code in 0..=0x1F_u32 {
        let character = char::from_u32(code).unwrap();
        let text = format!("\"a{}b\"", character);

        for tokenize in [json::tokenize, jsonc::tokenize] {
            let error = tokenize(&text).unwrap_err();
            assert!(
                matches!(error, MomoaError::UnexpectedCharacter { c, line: 1, column: 3 } if c == character),
                "U+{code:04X}: {error:?}"
            );
        }
    }
}

#[test]
fn should_tokenize_escaped_control_characters_in_strings() {
    for code in 0..=0x1F_u32 {
        let text = format!("\"a\\u{code:04X}b\"");

        for tokenize in [json::tokenize, jsonc::tokenize] {
            assert_eq!(tokenize(&text).unwrap()[0].kind, TokenKind::String);
        }
    }
}

#[test]
#[should_panic(expected = "Unexpected character 'X' found.")]
fn should_panic_unexpected_unicode_escape_character() {
    json::tokenize("\"hello\\u32AX\"").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character '\"' found.")]
fn should_panic_premature_unicode_escape_end() {
    json::tokenize("\"hello\\u32A\"").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected end of input found.")]
fn should_panic_unicode_escape_end_of_input() {
    json::tokenize("\"hello\\u32A").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected end of input found.")]
fn should_panic_unexpected_end_of_string() {
    json::tokenize("\"hello").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character 'x' found.")]
fn should_panic_invalid_escape() {
    json::tokenize("\"\\x\"").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character '/' found. (1:1)")]
fn should_panic_line_comment() {
    json::tokenize("// foo").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character '/' found. (1:1)")]
fn should_panic_block_comment() {
    json::tokenize("/* foo */").unwrap();
}

#[test]
#[should_panic(expected = "Unexpected character 'o' found. (1:2)")]
fn should_panic_invalid_keyword() {
    json::tokenize("no").unwrap();
}

#[test]
fn should_tokenize_string_with_space() {
    let code = " \"foo\" ";
    let result = json::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::String);
    assert_eq!(
        &code[result[0].loc.start.offset..result[0].loc.end.offset],
        "\"foo\""
    );
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 2,
            offset: 1
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 1,
            column: 7,
            offset: 6
        }
    );
}

//-----------------------------------------------------------------------------
// JSONC Tests
//-----------------------------------------------------------------------------

#[test]
fn should_tokenize_line_comment_without_eol() {
    let code = "// foo";
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::LineComment);
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 1,
            offset: 0
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 1,
            column: code.len() + 1,
            offset: code.len()
        }
    );
}

#[test]
fn should_tokenize_line_comment_with_eol() {
    let code = "// foo\n";
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::LineComment);
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 1,
            offset: 0
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 1,
            column: code.len(),
            offset: code.len() - 1
        }
    );
}

#[test]
fn should_tokenize_line_comment_with_eol_and_comma() {
    let code = "// foo\n,";
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::LineComment);
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 1,
            offset: 0
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 1,
            column: 7,
            offset: 6
        }
    );
    assert_eq!(result[1].kind, TokenKind::Comma);
    assert_eq!(
        result[1].loc.start,
        Location {
            line: 2,
            column: 1,
            offset: 7
        }
    );
    assert_eq!(
        result[1].loc.end,
        Location {
            line: 2,
            column: 2,
            offset: code.len()
        }
    );
}

#[test]
fn should_tokenize_block_comment_without_eol() {
    let code = "/* foo */";
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::BlockComment);
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 1,
            offset: 0
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 1,
            column: code.len() + 1,
            offset: code.len()
        }
    );
}

#[test]
fn should_tokenize_block_comment_with_eol() {
    let code = "/* foo */\n";
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::BlockComment);
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 1,
            offset: 0
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 1,
            column: code.len(),
            offset: code.len() - 1
        }
    );
}

#[test]
fn should_tokenize_block_comment_with_embedded_newline() {
    let code = "/* foo\nbar*/";
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::BlockComment);
    assert_eq!(
        result[0].loc.start,
        Location {
            line: 1,
            column: 1,
            offset: 0
        }
    );
    assert_eq!(
        result[0].loc.end,
        Location {
            line: 2,
            column: 6,
            offset: 12
        }
    );
}

#[test]
fn should_tokenize_array_with_embedded_comment() {
    let code = "[/* foo\n*/5]";
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(result[1].kind, TokenKind::BlockComment);
    assert_eq!(
        result[1].loc.start,
        Location {
            line: 1,
            column: 2,
            offset: 1
        }
    );
    assert_eq!(
        result[1].loc.end,
        Location {
            line: 2,
            column: 3,
            offset: 10
        }
    );
}

#[test]
#[should_panic(expected = "Unexpected end of input found. (1:8)")]
fn should_panic_incomplete_block_comment() {
    jsonc::tokenize("/* foo ").unwrap();
}

//-----------------------------------------------------------------------------
// Multi-byte Character Tests
//
// Offsets are UTF-8 byte offsets so they can be used to slice the input.
// Columns are counted in UTF-16 code units to match the JavaScript package.
//-----------------------------------------------------------------------------

fn loc(line: usize, column: usize, offset: usize) -> Location {
    Location {
        line,
        column,
        offset,
    }
}

#[test_case("\"café\"", 7, 7 ; "two_byte_char")]
#[test_case("\"₹100\"", 7, 8 ; "three_byte_char")]
#[test_case("\"hi🎉\"", 7, 8 ; "four_byte_char")]
#[test_case("\"héllo ₹100 🎉\"", 16, 20 ; "mixed_chars")]
fn should_tokenize_string_with_multi_byte_chars(code: &str, end_column: usize, end_offset: usize) {
    let result = json::tokenize(code).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].kind, TokenKind::String);
    assert_eq!(result[0].loc.start, loc(1, 1, 0));
    assert_eq!(result[0].loc.end, loc(1, end_column, end_offset));
    assert_eq!(
        &code[result[0].loc.start.offset..result[0].loc.end.offset],
        code
    );
}

#[test]
fn should_tokenize_tokens_after_multi_byte_string() {
    let code = "{\"Café\":\"Malé\"}";
    let result = json::tokenize(code).unwrap();
    let texts: Vec<&str> = result
        .iter()
        .map(|t| &code[t.loc.start.offset..t.loc.end.offset])
        .collect();

    assert_eq!(texts, vec!["{", "\"Café\"", ":", "\"Malé\"", "}"]);
    assert_eq!(result[2].loc.start, loc(1, 8, 8));
    assert_eq!(result[4].loc.end, loc(1, 16, 17));
}

#[test]
fn should_tokenize_line_comment_with_multi_byte_chars() {
    let code = "// 🎉 é\n\"x\"";
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::LineComment);
    assert_eq!(result[0].loc.start, loc(1, 1, 0));
    assert_eq!(result[0].loc.end, loc(1, 8, 10));
    assert_eq!(&code[result[0].loc.start.offset..result[0].loc.end.offset], "// 🎉 é");

    assert_eq!(result[1].kind, TokenKind::String);
    assert_eq!(result[1].loc.start, loc(2, 1, 11));
    assert_eq!(result[1].loc.end, loc(2, 4, 14));
    assert_eq!(&code[result[1].loc.start.offset..result[1].loc.end.offset], "\"x\"");
}

#[test]
fn should_tokenize_block_comment_with_multi_byte_chars() {
    let code = "/* 🎉\né */\"x\"";
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(result[0].kind, TokenKind::BlockComment);
    assert_eq!(result[0].loc.start, loc(1, 1, 0));
    assert_eq!(result[0].loc.end, loc(2, 5, 13));
    assert_eq!(&code[result[0].loc.start.offset..result[0].loc.end.offset], "/* 🎉\né */");

    assert_eq!(result[1].kind, TokenKind::String);
    assert_eq!(result[1].loc.start, loc(2, 5, 13));
    assert_eq!(result[1].loc.end, loc(2, 8, 16));
    assert_eq!(&code[result[1].loc.start.offset..result[1].loc.end.offset], "\"x\"");
}

#[test]
#[should_panic(expected = "Unexpected end of input found. (1:6)")]
fn should_report_utf16_column_for_incomplete_multi_byte_string() {
    json::tokenize("\"a🎉b").unwrap();
}

//-----------------------------------------------------------------------------
// Line Ending Tests
//
// Expected values are the output of the JavaScript package for the same
// input: \r\n is a single line ending, and a lone \r is a line ending.
//-----------------------------------------------------------------------------

fn describe_tokens(tokens: &[Token]) -> String {
    tokens
        .iter()
        .map(|t| {
            format!(
                "{:?}[{}:{}/{}-{}:{}/{}]",
                t.kind,
                t.loc.start.line,
                t.loc.start.column,
                t.loc.start.offset,
                t.loc.end.line,
                t.loc.end.column,
                t.loc.end.offset
            )
        })
        .collect::<Vec<String>>()
        .join(" ")
}

#[test_case("{\r}", "LBrace[1:1/0-1:2/1] RBrace[2:1/2-2:2/3]" ; "lone_cr")]
#[test_case("{\r\n}\r\n", "LBrace[1:1/0-1:2/1] RBrace[2:1/3-2:2/4]" ; "crlf")]
#[test_case("{\r\r\n\n}", "LBrace[1:1/0-1:2/1] RBrace[4:1/5-4:2/6]" ; "cr_crlf_lf")]
#[test_case("/*a\r\nb*/1", "BlockComment[1:1/0-2:4/8] Number[2:4/8-2:5/9]" ; "block_comment_crlf")]
#[test_case("/*a\rb*/1", "BlockComment[1:1/0-2:4/7] Number[2:4/7-2:5/8]" ; "block_comment_lone_cr")]
#[test_case("//a\r1", "LineComment[1:1/0-1:4/3] Number[2:1/4-2:2/5]" ; "line_comment_lone_cr")]
#[test_case("//a\r\n1", "LineComment[1:1/0-1:4/3] Number[2:1/5-2:2/6]" ; "line_comment_crlf")]
fn should_tokenize_cr_line_endings_like_javascript(code: &str, expected: &str) {
    let result = jsonc::tokenize(code).unwrap();
    assert_eq!(describe_tokens(&result), expected);
}
