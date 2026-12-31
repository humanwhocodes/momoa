use crate::{Location, MomoaError, TokenKind};
use std::iter::Peekable;
use std::str::Chars;

fn error(it: &mut Peekable<Chars<'_>>, loc: Location) -> MomoaError {
    match it.peek() {
        Some(&c) => MomoaError::UnexpectedCharacter {
            c,
            line: loc.line,
            column: loc.column,
        },
        None => MomoaError::UnexpectedEndOfInput {
            line: loc.line,
            column: loc.column,
        },
    }
}

fn take(it: &mut Peekable<Chars<'_>>, loc: &mut Location) -> char {
    let c = it.next().unwrap();
    *loc = loc.advance_char(c);
    c
}

pub(crate) fn identifier_start(c: char) -> bool {
    matches!(c, '$' | '_') || unicode_id_start::is_id_start(c)
}

fn identifier_part(c: char) -> bool {
    // ZWNJ and ZWJ are valid anywhere except as the first character
    matches!(c, '\u{200c}' | '\u{200d}')
        || identifier_start(c)
        || unicode_id_start::is_id_continue(c)
}

fn hex_digits(
    it: &mut Peekable<Chars<'_>>,
    loc: &mut Location,
    count: usize,
) -> Result<u32, MomoaError> {
    let mut value = 0;
    for _ in 0..count {
        match it.peek().and_then(|c| c.to_digit(16)) {
            Some(digit) => {
                take(it, loc);
                value = value * 16 + digit;
            }
            None => return Err(error(it, *loc)),
        }
    }
    Ok(value)
}

pub(crate) fn read_identifier(
    it: &mut Peekable<Chars<'_>>,
    start: Location,
) -> Result<(Location, TokenKind), MomoaError> {
    let mut loc = start;
    let mut value = String::new();
    let mut escaped = false;
    while let Some(&c) = it.peek() {
        let first = value.is_empty();
        let ch = if c == '\\' {
            escaped = true;
            let escape_loc = loc;
            take(it, &mut loc);
            if it.peek() != Some(&'u') {
                return Err(error(it, loc));
            }
            take(it, &mut loc);
            let code = hex_digits(it, &mut loc, 4)?;
            let ch = char::from_u32(code).ok_or(MomoaError::UnexpectedCharacter {
                c: '\\',
                line: escape_loc.line,
                column: escape_loc.column,
            })?;
            if !(if first {
                identifier_start(ch)
            } else {
                identifier_part(ch)
            }) {
                return Err(MomoaError::UnexpectedCharacter {
                    c: ch,
                    line: escape_loc.line,
                    column: escape_loc.column,
                });
            }
            ch
        } else if if first {
            identifier_start(c)
        } else {
            identifier_part(c)
        } {
            take(it, &mut loc)
        } else {
            break;
        };
        value.push(ch);
    }
    let kind = if escaped {
        TokenKind::Identifier
    } else {
        match value.as_str() {
            "true" | "false" => TokenKind::Boolean,
            "null" => TokenKind::Null,
            "Infinity" | "NaN" => TokenKind::Number,
            _ => TokenKind::Identifier,
        }
    };
    Ok((loc, kind))
}

pub(crate) fn read_string(
    it: &mut Peekable<Chars<'_>>,
    start: Location,
) -> Result<Location, MomoaError> {
    let mut loc = start;
    let quote = take(it, &mut loc);
    while let Some(&c) = it.peek() {
        if c == quote {
            take(it, &mut loc);
            return Ok(loc);
        }
        if c == '\n' || c == '\r' {
            return Err(error(it, loc));
        }
        take(it, &mut loc);
        if c != '\\' {
            continue;
        }
        let next = match it.peek() {
            Some(&next) => next,
            None => return Err(error(it, loc)),
        };
        match next {
            '\n' | '\r' => {
                take(it, &mut loc);
                if next == '\r' && it.peek() == Some(&'\n') {
                    take(it, &mut loc);
                }
                loc = Location::new(loc.line + 1, 1, loc.offset);
            }
            'u' | 'x' => {
                take(it, &mut loc);
                hex_digits(it, &mut loc, if next == 'u' { 4 } else { 2 })?;
            }
            '0' => {
                take(it, &mut loc);
                if it.peek().is_some_and(|c| c.is_ascii_digit()) {
                    return Err(error(it, loc));
                }
            }
            '1'..='9' => return Err(error(it, loc)),
            _ => {
                take(it, &mut loc);
            }
        }
    }
    Err(error(it, loc))
}

pub(crate) fn read_number(
    it: &mut Peekable<Chars<'_>>,
    start: Location,
) -> Result<Location, MomoaError> {
    let mut loc = start;
    if matches!(it.peek(), Some('+' | '-')) {
        take(it, &mut loc);
        if let Some(&c @ ('I' | 'N')) = it.peek() {
            let (end, kind) = read_identifier(it, loc)?;
            if kind == TokenKind::Number {
                return Ok(end);
            }
            return Err(MomoaError::UnexpectedCharacter {
                c,
                line: loc.line,
                column: loc.column,
            });
        }
    }
    let mut integer = false;
    if it.peek() == Some(&'0') {
        integer = true;
        take(it, &mut loc);
        if matches!(it.peek(), Some('x' | 'X')) {
            take(it, &mut loc);
            if !it.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                return Err(error(it, loc));
            }
            while it.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                take(it, &mut loc);
            }
            return number_end(it, loc);
        }
        if it.peek().is_some_and(|c| c.is_ascii_digit()) {
            return Err(error(it, loc));
        }
    } else {
        while it.peek().is_some_and(|c| c.is_ascii_digit()) {
            integer = true;
            take(it, &mut loc);
        }
    }
    if it.peek() == Some(&'.') {
        take(it, &mut loc);
        let mut fraction = false;
        while it.peek().is_some_and(|c| c.is_ascii_digit()) {
            fraction = true;
            take(it, &mut loc);
        }
        if !integer && !fraction {
            return Err(error(it, loc));
        }
    } else if !integer {
        return Err(error(it, loc));
    }
    if matches!(it.peek(), Some('e' | 'E')) {
        take(it, &mut loc);
        if matches!(it.peek(), Some('+' | '-')) {
            take(it, &mut loc);
        }
        if !it.peek().is_some_and(|c| c.is_ascii_digit()) {
            return Err(error(it, loc));
        }
        while it.peek().is_some_and(|c| c.is_ascii_digit()) {
            take(it, &mut loc);
        }
    }
    number_end(it, loc)
}

fn number_end(it: &mut Peekable<Chars<'_>>, loc: Location) -> Result<Location, MomoaError> {
    if it
        .peek()
        .is_some_and(|&c| identifier_start(c) || c == '\\' || c.is_ascii_digit() || c == '.')
    {
        Err(error(it, loc))
    } else {
        Ok(loc)
    }
}
