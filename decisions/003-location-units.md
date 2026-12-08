# Location Columns and Offsets Use Native String Units

Date: 2026-12-08

Status: accepted

## Context

Every node and token has a location made of a line, a column, and an offset. The JavaScript package counts columns and offsets in UTF-16 code units because that is how JavaScript strings are indexed. The Rust crate counted both in Unicode characters (`char`s), which are not valid indices into a Rust `&str`. When the input contained a multi-byte character, such as `é`, `₹`, or `🎉`, slicing the source text with a token's offsets produced the wrong text or panicked, including inside the Rust parser itself (see [#204](https://github.com/humanwhocodes/momoa/pull/204)).

Both packages are meant to produce the same AST, but a single offset unit cannot be valid for slicing in both languages: JavaScript strings are UTF-16 and Rust strings are UTF-8.

## Decision

* `line` is 1-based and counted the same way in both packages.
* `column` is 1-based and counted in UTF-16 code units in both packages, so line and column always match between JavaScript and Rust. This is also the column unit used by JavaScript tooling such as ESLint and by the Language Server Protocol by default.
* `offset` (and `range` in JavaScript) is the native string index for each language: UTF-16 code units in JavaScript and UTF-8 bytes in Rust. Slicing the source text with a location's offsets always returns the text of that node or token.

## Consequences

For ASCII input, the two packages still produce identical ASTs, so the shared fixtures in `fixtures/` continue to work for both. Input with non-ASCII characters produces the same lines and columns but different offsets, so tests for that input live in each package's own tests instead of the shared fixtures.

Rust consumers that converted offsets from characters to bytes themselves need to stop doing so. Rust columns for characters outside the Basic Multilingual Plane, such as emoji, now advance by two instead of one.
