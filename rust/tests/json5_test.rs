use momoa::ast::Node;
use momoa::{json, json5, jsonc, TokenKind};

fn body(text: &str) -> Node {
    match json5::parse(text).unwrap() {
        Node::Document(doc) => doc.body,
        _ => unreachable!(),
    }
}

#[test]
fn parses_json5_features() {
    let text = "{/* before */ f\\u006fo /* key */: 'a\\\r\nb\\x21\\v\\0', true: +0x10, \
        null: -.5, Infinity: 5., NaN: -Infinity, 𝑥: +NaN, list: [1,2,], } // end";
    let doc = json5::parse(text).unwrap();
    let Node::Document(doc) = doc else { panic!() };
    assert_eq!(doc.tokens.last().unwrap().kind, TokenKind::LineComment);
    let Node::Object(object) = doc.body else {
        panic!()
    };
    assert_eq!(object.members.len(), 7);
    let Node::Member(first) = &object.members[0] else {
        panic!()
    };
    let Node::Identifier(name) = &first.name else {
        panic!()
    };
    assert_eq!(name.name, "foo");
    let Node::String(value) = &first.value else {
        panic!()
    };
    assert_eq!(value.value, "ab!\u{000b}\0");
    let Node::Member(second) = &object.members[1] else {
        panic!()
    };
    let Node::Number(value) = &second.value else {
        panic!()
    };
    assert_eq!(value.value, 16.0);
    let Node::Member(last) = &object.members[5] else {
        panic!()
    };
    let Node::NaN(value) = &last.value else {
        panic!()
    };
    assert_eq!(value.sign, "+");
}

#[test]
fn parses_numbers_and_special_values() {
    for (text, expected) in [
        ("+1", 1.0),
        ("-.5", -0.5),
        ("5.", 5.0),
        ("1.e2", 100.0),
        ("-0Xff", -255.0),
    ] {
        let Node::Number(value) = body(text) else {
            panic!("{text}")
        };
        assert_eq!(value.value, expected);
    }
    for (text, sign) in [("Infinity", ""), ("+Infinity", "+"), ("-Infinity", "-")] {
        let Node::Infinity(value) = body(text) else {
            panic!("{text}")
        };
        assert_eq!(value.sign, sign);
    }
    for (text, sign) in [("NaN", ""), ("+NaN", "+"), ("-NaN", "-")] {
        let Node::NaN(value) = body(text) else {
            panic!("{text}")
        };
        assert_eq!(value.sign, sign);
    }
}

#[test]
fn accepts_json5_whitespace_and_tracks_locations() {
    let text = "\u{feff}{\u{2003}𝑥:'a\\\r\nb',}\u{2028}";
    let tokens = json5::tokenize(text).unwrap();
    assert_eq!(tokens[1].kind, TokenKind::Identifier);
    assert_eq!(
        &text[tokens[1].loc.start.offset..tokens[1].loc.end.offset],
        "𝑥"
    );
    assert_eq!(tokens[1].loc.end.column - tokens[1].loc.start.column, 2);
    assert_eq!(tokens[3].loc.end.line, 2);
    let Node::Document(doc) = json5::parse(text).unwrap() else {
        panic!()
    };
    assert_eq!(doc.loc.end.offset, text.len());
}

#[test]
fn rejects_invalid_json5_without_panicking() {
    for text in [
        ".",
        "-.",
        "+.e1",
        "01",
        "0x",
        "0x1g",
        "1e+",
        "1foo",
        "'\\x0'",
        "'\\u12xz'",
        "'\\01'",
        "'a\nb'",
        "{\\u0020:1}",
        "{a:1 b:2}",
        "[1 2]",
        "[1,,]",
        "{a:1,,}",
        "{+NaN:1}",
        "{1:2}",
        "{a:}",
        "foo",
        "[}",
        "{a /* comment */",
    ] {
        assert!(json5::parse(text).is_err(), "{text:?}");
    }
}

#[test]
fn json_and_jsonc_remain_strict() {
    for text in [
        "{key:1}",
        "'x'",
        "+1",
        "0x1",
        ".5",
        "Infinity",
        "\u{feff}null",
    ] {
        assert!(json::parse(text).is_err(), "{text:?}");
        assert!(jsonc::parse(text).is_err(), "{text:?}");
    }
    assert!(json::parse("[1,]").is_err());
    assert!(jsonc::parse("[1,]").is_err());
    assert!(json::parse_with_trailing_commas("[1 2]").is_err());
    assert!(jsonc::parse_with_trailing_commas("{\"a\":1 \"b\":2}").is_err());
}

#[test]
fn decodes_unicode_surrogate_pairs_and_escaped_quotes() {
    let Node::String(value) = body(r#"'\"hello\" \uD83D\uDE00'"#) else {
        panic!()
    };
    assert_eq!(value.value, "\"hello\" 😀");
    let Node::Document(doc) = json::parse(r#""\uD83D\uDE00""#).unwrap() else {
        panic!()
    };
    let Node::String(value) = doc.body else {
        panic!()
    };
    assert_eq!(value.value, "😀");
}

#[test]
fn allows_joiners_only_after_the_first_identifier_character() {
    for text in ["{a\u{200c}b:1}", "{a\u{200d}:1}", "{a\\u200d:1}"] {
        assert!(json5::parse(text).is_ok(), "{text:?}");
    }
    for text in [
        "{\u{200c}a:1}",
        "{\u{200d}a:1}",
        "{\\u200ca:1}",
        "{\\u200da:1}",
        "{a\\u005c:1}",
    ] {
        assert!(json5::parse(text).is_err(), "{text:?}");
    }
}

#[test]
fn terminates_line_comments_at_json5_line_terminators() {
    for terminator in ["\n", "\r", "\r\n", "\u{2028}", "\u{2029}"] {
        let text = format!("// comment{terminator}1");
        let tokens = json5::tokenize(&text).unwrap();
        assert_eq!(tokens.len(), 2, "{text:?}");
        assert_eq!(tokens[0].loc.end.offset, 10, "{text:?}");
        assert_eq!(tokens[1].kind, TokenKind::Number, "{text:?}");
    }

    // these characters don't end a line comment in JSONC
    let tokens = jsonc::tokenize("// comment\u{2028}1").unwrap();
    assert_eq!(tokens.len(), 1);
}

#[test]
fn rounds_large_hex_numbers_once() {
    for (text, expected) in [
        ("0xffffffffffffffff", 18446744073709551615.0),
        ("0x200000000000011", 144115188075855889.0),
        ("0x100000000000008000001", 1208925819614629308923905.0),
        ("-0x200000000000011", -144115188075855889.0),
    ] {
        let Node::Number(value) = body(text) else {
            panic!("{text}")
        };
        assert_eq!(value.value, expected, "{text}");
    }

    let Node::Number(value) = body(&format!("0x{}", "f".repeat(300))) else {
        panic!()
    };
    assert_eq!(value.value, f64::INFINITY);
}

#[test]
fn reports_the_unexpected_character_after_a_sign() {
    for (text, c) in [("+Info", 'I'), ("-Nope", 'N')] {
        assert_eq!(
            json5::parse(text).unwrap_err().to_string(),
            format!("Unexpected character {c:?} found. (1:2)")
        );
    }
}

#[test]
fn classifies_identifiers_like_the_javascript_package() {
    let text = std::fs::read_to_string("../fixtures/json5-identifiers.json").unwrap();
    let fixture: serde_json::Value = serde_json::from_str(&text).unwrap();

    for (key, expected) in [("valid", true), ("invalid", false)] {
        for identifier in fixture[key].as_array().unwrap() {
            let escaped = identifier.as_str().unwrap();
            // decode the escapes to check the literal characters, too
            let literal: String = serde_json::from_str(&format!("\"{escaped}\"")).unwrap();
            for name in [escaped, &literal] {
                let result = json5::parse(&format!("{{{name}:1}}"));
                assert_eq!(result.is_ok(), expected, "{name:?}");
            }
        }
    }
}

#[test]
fn pairs_surrogates_across_line_continuations() {
    for separator in ["\\\n", "\\\r", "\\\r\n", "\\\u{2028}", "\\\u{2029}", "\\\n\\\r\n"] {
        let text = format!(r"'\uD83D{separator}\uDE00'");
        let Node::String(value) = body(&text) else {
            panic!("{text:?}")
        };
        assert_eq!(value.value, "😀", "{text:?}");
    }

    let Node::String(value) = body("'\\uD83D\\\nx\\uDE00'") else {
        panic!()
    };
    assert_eq!(value.value, "\u{fffd}x\u{fffd}");
}
