use serde::{Deserialize, Serialize};

//-----------------------------------------------------------------------------
// Location
//-----------------------------------------------------------------------------

/// Represents the line, column, and offset in text.
///
/// The `line` and `column` are 1-based. The `column` is counted in UTF-16
/// code units so that it matches the JavaScript implementation. The `offset`
/// is a 0-based UTF-8 byte offset, so it can be used to slice the original
/// `&str` (for example, `&text[start.offset..end.offset]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

impl Location {
    pub(crate) fn new(line: usize, column: usize, offset: usize) -> Location {
        Location {
            line,
            column,
            offset,
        }
    }

    /// Advances the location by the given number of ASCII characters.
    pub(crate) fn advance(&self, char_count: usize) -> Location {
        Location {
            line: self.line,
            column: self.column + char_count,
            offset: self.offset + char_count,
        }
    }

    /// Advances the location past the given character on the same line.
    pub(crate) fn advance_char(&self, c: char) -> Location {
        Location {
            line: self.line,
            column: self.column + c.len_utf16(),
            offset: self.offset + c.len_utf8(),
        }
    }

    pub(crate) fn advance_new_line(&self) -> Location {
        Location {
            line: self.line + 1,
            column: 1,
            offset: self.offset + 1,
        }
    }
}

// impl fmt::Debug for Location {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         f.write_fmt(format_args!("({:?}:{:?})", self.line, self.column))
//     }
// }

//-----------------------------------------------------------------------------
// LocationRange
//-----------------------------------------------------------------------------

/// Represents the start and end location inside the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocationRange {
    pub start: Location,
    pub end: Location,
}
