// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Reads the text or value of a token from the source it was lexed from.
//!
//! Each helper returns an empty value when the token kind does not match the helper, or when the
//! token's span is not valid for `source`. It never panics.

use std::borrow::Cow;

use super::{Token, TokenKind};

/// The name of an identifier, keyword or quoted identifier.
///
/// - `Identifier` and `Keyword`: the text, ASCII-lowercased. Borrowed when already lowercase.
/// - `QuotedIdentifier`: the text without its quotes, with `""` replaced by `"`. Borrowed when
///   there is no escape.
///
/// Any other kind gives `""`.
pub fn identifier_text<'a>(source: &'a str, token: &Token) -> Cow<'a, str> {
    let text = slice(source, token);
    match token.kind {
        TokenKind::Identifier | TokenKind::Keyword(_) => fold_ascii_lowercase(text),
        TokenKind::QuotedIdentifier => unquote(text, "\"\"", "\""),
        _ => Cow::Borrowed(""),
    }
}

/// The value of a string literal: the text without quotes, with `''` replaced by `'`. Borrowed
/// when there is no escape. Any other kind gives `""`.
pub fn string_value<'a>(source: &'a str, token: &Token) -> Cow<'a, str> {
    match token.kind {
        TokenKind::String => unquote(slice(source, token), "''", "'"),
        _ => Cow::Borrowed(""),
    }
}

/// The bytes of a blob literal, decoded from its hex digits. Any other kind gives an empty
/// vector.
pub fn blob_value(source: &str, token: &Token) -> Vec<u8> {
    if token.kind != TokenKind::Blob {
        return Vec::new();
    }
    // Strip the `X'` prefix and the closing quote.
    let hex = slice(source, token)
        .get(2..)
        .and_then(|s| s.strip_suffix('\''))
        .unwrap_or("");
    // The lexer guarantees an even number of hex digits, so no digit is left over.
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .filter_map(|&[high, low]| Some((hex_digit(high)? << 4) | hex_digit(low)?))
        .collect()
}

/// The token's text, or `""` if its span does not lie in `source`.
fn slice<'a>(source: &'a str, token: &Token) -> &'a str {
    token.span.slice(source).unwrap_or("")
}

fn fold_ascii_lowercase(text: &str) -> Cow<'_, str> {
    if text.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(text.to_ascii_lowercase())
    } else {
        Cow::Borrowed(text)
    }
}

/// Strips the outer quotes from `text` and replaces each doubled quote with a single one.
/// `doubled` and `single` are the escape and its replacement.
fn unquote<'a>(text: &'a str, doubled: &str, single: &str) -> Cow<'a, str> {
    let body = text.get(1..text.len().saturating_sub(1)).unwrap_or("");
    if body.contains(doubled) {
        Cow::Owned(body.replace(doubled, single))
    } else {
        Cow::Borrowed(body)
    }
}

fn hex_digit(b: u8) -> Option<u8> {
    (b as char).to_digit(16).map(|d| d as u8)
}
