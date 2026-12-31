use crate::ast::*;
use crate::errors::MomoaError;
use crate::location::*;
use crate::tokens::*;
use crate::Mode;
use std::iter::Peekable;
use std::str::Chars;

/// Skips any JSON5 line continuations at the current position.
fn skip_line_continuations(chars: &mut Peekable<Chars<'_>>) {
    loop {
        let mut lookahead = chars.clone();
        if lookahead.next() != Some('\\') {
            return;
        }
        match lookahead.next() {
            Some('\r') => {
                if lookahead.peek() == Some(&'\n') {
                    lookahead.next();
                }
            }
            Some('\n' | '\u{2028}' | '\u{2029}') => {}
            _ => return,
        }
        *chars = lookahead;
    }
}

fn decode_string(text: &str) -> String {
    let mut result = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            result.push(c);
            continue;
        }
        match chars.next().unwrap() {
            kind @ ('u' | 'x') => {
                let mut code = 0;
                for _ in 0..if kind == 'u' { 4 } else { 2 } {
                    code = code * 16 + chars.next().unwrap().to_digit(16).unwrap();
                }
                if (0xd800..=0xdbff).contains(&code) {
                    let mut lookahead = chars.clone();
                    // line continuations don't add characters, so they can't split a pair
                    skip_line_continuations(&mut lookahead);
                    if lookahead.next() == Some('\\') && lookahead.next() == Some('u') {
                        let mut low = 0;
                        let mut valid = true;
                        for _ in 0..4 {
                            if let Some(digit) = lookahead.next().and_then(|c| c.to_digit(16)) {
                                low = low * 16 + digit;
                            } else {
                                valid = false;
                                break;
                            }
                        }
                        if valid && (0xdc00..=0xdfff).contains(&low) {
                            code = 0x10000 + ((code - 0xd800) << 10) + low - 0xdc00;
                            chars = lookahead;
                        }
                    }
                }
                result.push(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
            'b' => result.push('\u{0008}'),
            'f' => result.push('\u{000c}'),
            'n' => result.push('\n'),
            'r' => result.push('\r'),
            't' => result.push('\t'),
            'v' => result.push('\u{000b}'),
            '0' => result.push('\0'),
            '\r' => { if chars.peek() == Some(&'\n') { chars.next(); } }
            '\n' | '\u{2028}' | '\u{2029}' => {}
            c => result.push(c),
        }
    }
    result
}

/// Converts hexadecimal digits of any length into the nearest `f64`.
fn hex_to_f64(digits: &str) -> f64 {
    let mut mantissa: u64 = 0;
    let mut exponent = 0;

    for digit in digits.chars().map(|c| c.to_digit(16).unwrap() as u64) {
        if mantissa >> 60 == 0 {
            mantissa = mantissa << 4 | digit;
        } else {
            // Out of room, so only track whether any dropped digit was nonzero.
            // That way the value is rounded just once, in the cast below.
            mantissa |= (digit != 0) as u64;
            exponent += 4;
        }
    }

    mantissa as f64 * 2f64.powi(exponent)
}

/// Calculates the location at the end of the given text.
fn get_end_location(text: &str) -> Location {
    let mut line = 1;
    let mut column = 1;
    let mut last_char = '\0';

    for ch in text.chars() {
        match ch {
            // \r\n is a single line ending that was counted at the \r
            '\n' if last_char == '\r' => {}
            '\n' | '\r' => {
                line += 1;
                column = 1;
            }
            _ => {
                column += ch.len_utf16();
            }
        }

        last_char = ch;
    }
    
    Location {
        line,
        column,
        offset: text.len(),
    }
}

//-----------------------------------------------------------------------------
// Options
//-----------------------------------------------------------------------------
pub struct ParserOptions {
    pub allow_trailing_commas: bool,
}

impl Default for ParserOptions {
    fn default() -> Self {
        ParserOptions {
            allow_trailing_commas: false,
        }
    }
}

//-----------------------------------------------------------------------------
// Parser
//-----------------------------------------------------------------------------

struct Parser<'a> {
    text: &'a str,
    it: Tokens<'a>,
    loc: Location,
    tokens: Vec<Token>,
    peeked: Option<Token>,
    options: ParserOptions,
    mode: Mode,
}

impl<'a> Parser<'a> {
    pub fn new(text: &'a str, mode: Mode, options: Option<ParserOptions>) -> Self {
        Parser {
            text,
            it: Tokens::new(text, mode),
            tokens: Vec::new(),
            loc: Location {
                line: 1,
                column: 1,
                offset: 0,
            },
            peeked: None,
            options: if mode == Mode::Json5 {
                ParserOptions { allow_trailing_commas: true }
            } else {
                options.unwrap_or_default()
            },
            mode,
        }
    }

    fn get_value_loc(&self, value: &Node) -> LocationRange {
        match value {
            Node::Document(d) => d.loc,
            Node::Array(array) => array.loc,
            Node::Boolean(b) => b.loc,
            Node::Element(e) => e.loc,
            Node::Member(m) => m.loc,
            Node::Number(n) => n.loc,
            Node::Null(n) => n.loc,
            Node::Object(o) => o.loc,
            Node::String(s) => s.loc,
            Node::Identifier(i) => i.loc,
            Node::Infinity(n) | Node::NaN(n) => n.loc,
        }
    }

    /// Parses the text contained in the parser into a `Node`.
    pub fn parse(&mut self) -> Result<Node, MomoaError> {
        let body = self.parse_value()?;

        /*
         * For regular JSON, there should be no further tokens; JSONC may have
         * comments after the body.
         */
        if let Some(token_result) = self.peek_token() {
            return Err(match token_result {
                Ok(token) => MomoaError::UnexpectedToken {
                    unexpected: token.kind,
                    line: token.loc.start.line,
                    column: token.loc.start.column,
                },
                Err(error) => error,
            });
        }

        let text_end_location = get_end_location(self.text);
        let doc_loc = LocationRange {
            start: Location {
                line: 1,
                column: 1,
                offset: 0,
            },
            end: text_end_location,
        };

        Ok(Node::Document(Box::new(DocumentNode {
            body,
            loc: doc_loc,
            tokens: self.tokens.clone(),
        })))
    }

    fn parse_value(&mut self) -> Result<Node, MomoaError> {
        // while loop instead of if because we need to account for comments
        while let Some(token_result) = self.peek_token() {
            match token_result {
                Ok(token) => match token.kind {
                    TokenKind::LBrace => return self.parse_object(),
                    TokenKind::LBracket => return self.parse_array(),
                    TokenKind::Boolean => return self.parse_boolean(),
                    TokenKind::Number => return self.parse_number(),
                    TokenKind::Null => return self.parse_null(),
                    TokenKind::String => return self.parse_string(),
                    _ => return Err(MomoaError::UnexpectedToken {
                        unexpected: token.kind, line: token.loc.start.line, column: token.loc.start.column,
                    }),
                },
                Err(error) => return Err(error),
            }
        }

        // otherwise we've hit an unexpected end of input
        Err(MomoaError::UnexpectedEndOfInput {
            line: self.loc.line,
            column: self.loc.column,
        })
    }

    /// Advances to the next token without returning it.
    fn eat_token(&mut self) {
        self.next_token();
    }

    /// Advances to the next token and returns it or errors.
    fn next_token(&mut self) -> Option<Result<Token, MomoaError>> {
        if let Some(token) = self.peeked {
            self.peeked = None;
            return Some(Ok(token));
        }

        self.it.next()
    }

    /// Returns the next token or error without advancing the iterator.
    /// Muliple calls always return the same result.
    fn peek_token(&mut self) -> Option<Result<Token, MomoaError>> {
        // if there's a peeked token, return it and don't overwrite it
        if let Some(token) = self.peeked {
            return Some(Ok(token));
        }

        // if there's no peeked token, try to get a new one
        while let Some(token_result) = self.it.next() {
            match token_result {
                /*
                 * JSON vs. JSONC: Only the JSONC tokenization will return
                 * a comment. The JSON tokenization throws an error if it
                 * finds a comment, so it's safe to not verify if comments
                 * are allowed here.
                 */
                Ok(token)
                    if token.kind == TokenKind::LineComment
                        || token.kind == TokenKind::BlockComment =>
                {
                    self.loc = token.loc.start;
                    self.tokens.push(token);
                    continue;
                }
                Ok(token) => {
                    self.peeked = Some(token);
                    return Some(Ok(token));
                }
                Err(error) => {
                    return Some(Err(error));
                }
            }
        }

        None
    }

    /// Advance only if the next token matches the given `kind`.
    fn maybe_match(&mut self, kind: TokenKind) -> Option<Result<Token, MomoaError>> {
        // check to see if there's another result coming from the iterator
        while let Some(next_token_result) = self.peek_token() {
            match next_token_result {
                Ok(next_token) => match next_token.kind {
                    _k if _k == kind => {
                        self.eat_token();
                        self.loc = next_token.loc.start;
                        self.tokens.push(next_token);
                        return Some(Ok(next_token));
                    }
                    _ => return None,
                },
                Err(error) => return Some(Err(error)),
            }
        }

        // otherwise we didn't match anything
        None
    }

    /// Advance to the next token and throw an error if it doesn't match
    /// `kind`.
    fn must_match(&mut self, kind: TokenKind) -> Result<Token, MomoaError> {
        // check if there is a token first
        if let Some(next_token_result) = self.peek_token() {
            let next_token = next_token_result?;

            if next_token.kind == kind {
                self.eat_token();
                self.loc = next_token.loc.start;
                self.tokens.push(next_token);

                return Ok(next_token);
            }

            return Err(MomoaError::UnexpectedToken {
                unexpected: next_token.kind,
                line: next_token.loc.start.line,
                column: next_token.loc.start.column,
            });
        }

        Err(MomoaError::UnexpectedEndOfInput {
            line: self.loc.line,
            column: self.loc.column,
        })
    }

    fn get_text(&self, start: usize, end: usize) -> &str {
        &self.text[start..end]
    }

    fn parse_boolean(&mut self) -> Result<Node, MomoaError> {
        let token = self.must_match(TokenKind::Boolean)?;
        let text = self.get_text(token.loc.start.offset, token.loc.end.offset);
        let value = text == "true";

        return Ok(Node::Boolean(Box::new(ValueNode {
            value,
            loc: token.loc,
        })));
    }

    fn parse_number(&mut self) -> Result<Node, MomoaError> {
        let token = self.must_match(TokenKind::Number)?;
        let text = self.get_text(token.loc.start.offset, token.loc.end.offset);
        let unsigned = text.trim_start_matches(['+', '-']);
        if self.mode == Mode::Json5 && (unsigned == "Infinity" || unsigned == "NaN") {
            let sign = if text.starts_with('+') { "+" } else if text.starts_with('-') { "-" } else { "" };
            let node = Box::new(SignedNode { sign: sign.to_string(), loc: token.loc });
            return Ok(if unsigned == "NaN" { Node::NaN(node) } else { Node::Infinity(node) });
        }
        let value = if let Some(hex) = unsigned.strip_prefix("0x").or_else(|| unsigned.strip_prefix("0X")) {
            let value = hex_to_f64(hex);
            if text.starts_with('-') { -value } else { value }
        } else {
            text.parse::<f64>().unwrap()
        };

        return Ok(Node::Number(Box::new(ValueNode {
            value,
            loc: token.loc,
        })));
    }

    fn parse_null(&mut self) -> Result<Node, MomoaError> {
        let token = self.must_match(TokenKind::Null)?;

        return Ok(Node::Null(Box::new(NullNode { loc: token.loc })));
    }

    fn parse_string(&mut self) -> Result<Node, MomoaError> {
        let token = self.must_match(TokenKind::String)?;
        let text = self.get_text(token.loc.start.offset, token.loc.end.offset);

        let value = decode_string(&text[1..text.len() - 1]);

        return Ok(Node::String(Box::new(ValueNode {
            value,
            loc: token.loc,
        })));
    }

    fn parse_identifier(&mut self, token: Token) -> Result<Node, MomoaError> {
        self.must_match(token.kind)?;
        let text = self.get_text(token.loc.start.offset, token.loc.end.offset);
        Ok(Node::Identifier(Box::new(IdentifierNode {
            name: decode_string(text),
            loc: token.loc,
        })))
    }

    /// Parses arrays in the format of [value, value].
    fn parse_array(&mut self) -> Result<Node, MomoaError> {
        let start;
        let end;

        match self.must_match(TokenKind::LBracket) {
            Ok(token) => start = token.loc.start,
            Err(error) => return Err(error),
        }

        let mut elements = Vec::<Node>::new();
        let mut comma_dangle = false;

        while let Some(peek_token_result) = self.peek_token() {
            match peek_token_result {
                Ok(token) if token.kind == TokenKind::Comma => {
                    return Err(MomoaError::UnexpectedToken {
                        unexpected: token.kind,
                        line: token.loc.start.line,
                        column: token.loc.start.column,
                    })
                }
                Ok(token) if token.kind == TokenKind::RBracket => {
                    if comma_dangle && !self.options.allow_trailing_commas {
                        return Err(MomoaError::UnexpectedToken {
                            unexpected: token.kind,
                            line: token.loc.start.line,
                            column: token.loc.start.column,
                        });
                    }

                    break;
                }
                Ok(_) => {
                    let value = self.parse_value()?;
                    elements.push(Node::Element(Box::new(ValueNode {
                        loc: self.get_value_loc(&value),
                        value,
                    })));
                }
                Err(error) => return Err(error),
            }

            // only a comma or right bracket is valid here
            comma_dangle = match self.maybe_match(TokenKind::Comma) {
                Some(result) => { result?; true }
                None => false,
            };
            if !comma_dangle {
                break;
            }
        }

        // now there must be a right bracket
        let rbracket = self.must_match(TokenKind::RBracket)?;
        end = rbracket.loc.end;

        return Ok(Node::Array(Box::new(ArrayNode {
            elements,
            loc: LocationRange { start, end },
        })));
    }

    /// Parses objects in teh format of { "key": value, "key": value }.
    fn parse_object(&mut self) -> Result<Node, MomoaError> {
        let start;
        let end;

        let lbrace = self.must_match(TokenKind::LBrace)?;
        start = lbrace.loc.start;

        let mut members = Vec::<Node>::new();
        let mut comma_dangle = false;

        while let Some(peek_token_result) = self.peek_token() {
            match peek_token_result {
                Ok(token) if token.kind == TokenKind::Comma => {
                    return Err(MomoaError::UnexpectedToken {
                        unexpected: token.kind,
                        line: token.loc.start.line,
                        column: token.loc.start.column,
                    })
                }
                Ok(token) if token.kind == TokenKind::RBrace => {
                    if comma_dangle && !self.options.allow_trailing_commas {
                        return Err(MomoaError::UnexpectedToken {
                            unexpected: token.kind,
                            line: token.loc.start.line,
                            column: token.loc.start.column,
                        });
                    }

                    break;
                }
                Ok(token) => {
                    // name: value
                    let name = if self.mode == Mode::Json5 && matches!(token.kind, TokenKind::Identifier | TokenKind::Boolean | TokenKind::Null | TokenKind::Number)
                        && (token.kind != TokenKind::Number || matches!(self.get_text(token.loc.start.offset, token.loc.end.offset), "Infinity" | "NaN")) {
                        self.parse_identifier(token)?
                    } else {
                        self.parse_string()?
                    };
                    self.must_match(TokenKind::Colon)?;
                    let value = self.parse_value()?;

                    members.push(Node::Member(Box::new(MemberNode {
                        loc: LocationRange {
                            start: self.get_value_loc(&name).start,
                            end: self.get_value_loc(&value).end,
                        },
                        name,
                        value,
                    })));
                }
                Err(error) => return Err(error),
            }

            // only a comma or right bracket is valid here
            comma_dangle = match self.maybe_match(TokenKind::Comma) {
                Some(result) => { result?; true }
                None => false,
            };
            if !comma_dangle {
                break;
            }
        }

        // now there must be a right bracket
        let rbracket = self.must_match(TokenKind::RBrace)?;
        end = rbracket.loc.end;

        return Ok(Node::Object(Box::new(ObjectNode {
            members,
            loc: LocationRange { start, end },
        })));
    }
}

pub fn parse(text: &str, mode: Mode, options: Option<ParserOptions>) -> Result<Node, MomoaError> {
    let mut parser = Parser::new(text, mode, options);
    parser.parse()
}
