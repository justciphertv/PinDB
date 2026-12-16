// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Lexer for PinSQL, following "Lexical structure" in `docs/SQL_GRAMMAR.md`.
//!
//! A [`Token`] is a kind plus a byte [`Span`]. Its text is read from the source on demand (see
//! [`identifier_text`], [`string_value`] and [`blob_value`]), so lexing allocates nothing per
//! token. Whitespace and comments produce no tokens.

mod keyword;
mod value;

#[cfg(test)]
mod tests;

pub use keyword::Keyword;
pub use value::{blob_value, identifier_text, string_value};

use crate::{Error, ErrorKind, Limits, Result, Span};

/// One lexical token. Its text is `span.slice(source)`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TokenKind {
    /// A reserved word, matched ASCII case-insensitively.
    Keyword(Keyword),
    /// An unquoted identifier that is not a reserved word.
    Identifier,
    /// `"..."`, quotes included.
    QuotedIdentifier,
    /// `'...'`, quotes included.
    String,
    /// `X'...'` or `x'...'`, prefix and quotes included. The hex digits are validated.
    Blob,
    /// An integer literal whose value fits in `u64`.
    Integer(u64),
    /// A decimal literal whose value is finite as an `f64`. The text is in the span.
    Decimal,
    /// `?` is `None`. `$N` is `Some(N)` with `1 <= N <= Limits::max_parameters`.
    Parameter(Option<u32>),
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Concat,
    LParen,
    RParen,
    Comma,
    Semicolon,
    Dot,
}

/// Lexes `source` into tokens.
///
/// Returns the first error encountered. Use [`Lexer`] to keep the tokens before an error.
pub fn tokenize(source: &str, limits: &Limits) -> Result<Vec<Token>> {
    let lexer = Lexer::new(source, limits)?;
    // About one token per three source bytes holds typical statements in one allocation
    // (collecting from a fallible iterator would start at four and grow). The cap keeps a large
    // source from reserving far ahead of its actual token count.
    let estimate = (source.len() / 3 + 1).min(limits.max_tokens).min(1_024);
    let mut tokens = Vec::with_capacity(estimate);
    for token in lexer {
        tokens.push(token?);
    }
    Ok(tokens)
}

/// Like [`tokenize`], but validates UTF-8 first. An invalid byte gives [`ErrorKind::InvalidUtf8`]
/// with a one-byte span at the first bad byte.
pub fn tokenize_bytes(source: &[u8], limits: &Limits) -> Result<Vec<Token>> {
    check_source_len(source.len(), limits)?;
    let text = std::str::from_utf8(source).map_err(|error| {
        let at = error.valid_up_to();
        Error::at(
            ErrorKind::InvalidUtf8,
            span_of(at, at + 1),
            "input is not valid UTF-8",
        )
    })?;
    tokenize(text, limits)
}

/// A streaming lexer. It yields tokens until the input ends. After it yields an error it yields
/// `None`, so the tokens before the error are still available.
#[derive(Debug)]
pub struct Lexer<'a> {
    source: &'a str,
    /// Byte offset of the next unread byte. Always on a character boundary.
    pos: usize,
    emitted: usize,
    limits: Limits,
    done: bool,
}

impl<'a> Lexer<'a> {
    /// Starts lexing `source`. Fails if the source exceeds `limits.max_sql_bytes`.
    pub fn new(source: &'a str, limits: &Limits) -> Result<Self> {
        check_source_len(source.len(), limits)?;
        Ok(Self {
            source,
            pos: 0,
            emitted: 0,
            limits: *limits,
            done: false,
        })
    }

    /// Returns the next token, or `None` at the end of input.
    fn scan(&mut self) -> Result<Option<Token>> {
        self.skip_trivia()?;
        let start = self.pos;
        if start == self.source.len() {
            return Ok(None);
        }
        let kind = self.scan_kind(start)?;
        let span = span_of(start, self.pos);
        self.emitted += 1;
        if self.emitted > self.limits.max_tokens {
            return Err(Error::at(
                ErrorKind::LimitExceeded,
                span,
                format!("more than {} tokens", self.limits.max_tokens),
            ));
        }
        Ok(Some(Token { kind, span }))
    }

    /// Lexes one token starting at `start` (which is in range) and advances past it.
    fn scan_kind(&mut self, start: usize) -> Result<TokenKind> {
        let source = self.source;
        let byte = source.as_bytes()[start];
        let next = source.as_bytes().get(start + 1).copied();
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => self.word(),
            b'0'..=b'9' => self.number(),
            // A `.` before a digit starts a decimal such as `.5`. Otherwise it is a separator
            // for `schema.table`.
            b'.' if next.is_some_and(|b| b.is_ascii_digit()) => self.number(),
            b'\'' => self.string(),
            b'"' => self.quoted_identifier(),
            b'$' => self.dollar_parameter(),
            b'?' => self.token(1, TokenKind::Parameter(None)),
            b'=' => self.token(1, TokenKind::Eq),
            b'<' => match next {
                Some(b'>') => self.token(2, TokenKind::NotEq),
                Some(b'=') => self.token(2, TokenKind::LtEq),
                _ => self.token(1, TokenKind::Lt),
            },
            b'>' => match next {
                Some(b'=') => self.token(2, TokenKind::GtEq),
                _ => self.token(1, TokenKind::Gt),
            },
            b'!' if next == Some(b'=') => self.token(2, TokenKind::NotEq),
            b'|' if next == Some(b'|') => self.token(2, TokenKind::Concat),
            // `--` and `/*` were consumed by `skip_trivia`, so these are single characters.
            b'+' => self.token(1, TokenKind::Plus),
            b'-' => self.token(1, TokenKind::Minus),
            b'*' => self.token(1, TokenKind::Star),
            b'/' => self.token(1, TokenKind::Slash),
            b'%' => self.token(1, TokenKind::Percent),
            b'(' => self.token(1, TokenKind::LParen),
            b')' => self.token(1, TokenKind::RParen),
            b',' => self.token(1, TokenKind::Comma),
            b';' => self.token(1, TokenKind::Semicolon),
            b'.' => self.token(1, TokenKind::Dot),
            _ => Err(self.invalid_char(start)),
        }
    }

    /// Consumes `len` bytes of punctuation or an operator.
    fn token(&mut self, len: usize, kind: TokenKind) -> Result<TokenKind> {
        self.pos += len;
        Ok(kind)
    }

    /// A keyword or identifier, or a blob when the word is `x` and a quote follows directly.
    fn word(&mut self) -> Result<TokenKind> {
        let source = self.source;
        let start = self.pos;
        self.skip_while(is_ident_continue);
        let text = &source[start..self.pos];
        if text.eq_ignore_ascii_case("x") && self.byte() == Some(b'\'') {
            return self.blob(start);
        }
        Ok(match Keyword::from_ident(text) {
            Some(keyword) => TokenKind::Keyword(keyword),
            None => TokenKind::Identifier,
        })
    }

    /// A blob literal. `start` is the `x` prefix and `self.pos` is the opening quote.
    fn blob(&mut self, start: usize) -> Result<TokenKind> {
        let source = self.source;
        let body_start = self.pos + 1;
        // Blobs do not use `''` escapes: the first quote closes the literal.
        let Some(close) = source[body_start..].find('\'') else {
            return Err(self.unterminated(self.pos, ErrorKind::UnterminatedString, "blob literal"));
        };
        let body = &source[body_start..body_start + close];
        self.pos = body_start + close + 1;
        if !body.len().is_multiple_of(2) {
            return Err(Error::at(
                ErrorKind::MalformedLiteral,
                span_of(start, self.pos),
                "blob literal needs an even number of hex digits",
            ));
        }
        if !body.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error::at(
                ErrorKind::MalformedLiteral,
                span_of(start, self.pos),
                "blob literal contains a character that is not a hex digit",
            ));
        }
        Ok(TokenKind::Blob)
    }

    /// A string literal. `''` is one quote and the literal may span lines.
    fn string(&mut self) -> Result<TokenKind> {
        let start = self.pos;
        if self.skip_quoted(b'\'') {
            Ok(TokenKind::String)
        } else {
            Err(self.unterminated(start, ErrorKind::UnterminatedString, "string literal"))
        }
    }

    /// A quoted identifier. `""` is one double quote. It must not be empty.
    fn quoted_identifier(&mut self) -> Result<TokenKind> {
        let start = self.pos;
        if !self.skip_quoted(b'"') {
            return Err(self.unterminated(
                start,
                ErrorKind::UnterminatedString,
                "quoted identifier",
            ));
        }
        if self.pos - start == 2 {
            return Err(Error::at(
                ErrorKind::MalformedLiteral,
                span_of(start, self.pos),
                "quoted identifier must not be empty",
            ));
        }
        Ok(TokenKind::QuotedIdentifier)
    }

    /// Advances past a quoted token whose opening quote is at `self.pos`. A doubled quote is an
    /// escaped quote. Returns `false`, leaving `pos` alone, if the input ends first.
    fn skip_quoted(&mut self, quote: u8) -> bool {
        let bytes = self.source.as_bytes();
        // The quote is ASCII, so every position found here is a character boundary.
        let mut i = self.pos + 1;
        while let Some(offset) = bytes[i..].iter().position(|&b| b == quote) {
            i += offset + 1;
            if bytes.get(i) == Some(&quote) {
                i += 1;
            } else {
                self.pos = i;
                return true;
            }
        }
        false
    }

    /// Integer and decimal literals. Maximal munch: `1..2` is Decimal `1.` then Decimal `.2`,
    /// which the parser rejects.
    fn number(&mut self) -> Result<TokenKind> {
        let source = self.source;
        let start = self.pos;
        let mut decimal = false;
        if self.byte() != Some(b'.') {
            self.skip_while(|b| b.is_ascii_digit());
        }
        if self.byte() == Some(b'.') {
            decimal = true;
            self.pos += 1;
            self.skip_while(|b| b.is_ascii_digit());
        }
        if matches!(self.byte(), Some(b'e' | b'E')) {
            decimal = true;
            self.pos += 1;
            if matches!(self.byte(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !self.byte().is_some_and(|b| b.is_ascii_digit()) {
                return Err(Error::at(
                    ErrorKind::MalformedLiteral,
                    span_of(start, self.pos),
                    "exponent needs at least one digit",
                ));
            }
            self.skip_while(|b| b.is_ascii_digit());
        }
        if self.peek_ident_char() {
            return Err(Error::at(
                ErrorKind::MalformedLiteral,
                span_of(start, self.pos + 1),
                "identifier character directly after a number",
            ));
        }
        let text = &source[start..self.pos];
        let span = span_of(start, self.pos);
        if decimal {
            // The syntax is already validated, so the only failure is a value that overflows
            // `f64` to infinity.
            match text.parse::<f64>() {
                Ok(value) if value.is_finite() => Ok(TokenKind::Decimal),
                _ => Err(Error::at(
                    ErrorKind::MalformedLiteral,
                    span,
                    "decimal literal is out of range",
                )),
            }
        } else {
            text.parse::<u64>().map(TokenKind::Integer).map_err(|_| {
                Error::at(
                    ErrorKind::MalformedLiteral,
                    span,
                    "integer literal does not fit in 64 bits",
                )
            })
        }
    }

    /// A `$N` parameter. `N` must be in `1..=max_parameters`.
    fn dollar_parameter(&mut self) -> Result<TokenKind> {
        let source = self.source;
        let start = self.pos;
        self.pos += 1;
        let digits_start = self.pos;
        self.skip_while(|b| b.is_ascii_digit());
        let digits = &source[digits_start..self.pos];
        if digits.is_empty() {
            return Err(Error::at(
                ErrorKind::MalformedLiteral,
                span_of(start, self.pos),
                "`$` must be followed by a parameter number",
            ));
        }
        if self.peek_ident_char() {
            return Err(Error::at(
                ErrorKind::MalformedLiteral,
                span_of(start, self.pos + 1),
                "identifier character directly after a parameter",
            ));
        }
        let max = self.limits.max_parameters;
        // `parse` fails on overflow, which is also out of range.
        let number = digits
            .parse::<u64>()
            .ok()
            .filter(|n| (1..=max as u64).contains(n))
            .and_then(|n| u32::try_from(n).ok());
        match number {
            Some(n) => Ok(TokenKind::Parameter(Some(n))),
            None => Err(Error::at(
                ErrorKind::MalformedLiteral,
                span_of(start, self.pos),
                format!("parameter ${digits} is outside 1..={max}"),
            )),
        }
    }

    /// Skips whitespace, `-- ...` line comments and `/* ... */` block comments.
    fn skip_trivia(&mut self) -> Result<()> {
        let source = self.source;
        let bytes = source.as_bytes();
        loop {
            match bytes.get(self.pos).copied() {
                Some(b' ' | b'\t' | b'\r' | b'\n' | 0x0C) => self.pos += 1,
                Some(b'-') if bytes.get(self.pos + 1) == Some(&b'-') => {
                    // Stop before the newline. The next iteration skips it as whitespace.
                    let from = self.pos;
                    self.pos = source[from..].find('\n').map_or(source.len(), |i| from + i);
                }
                Some(b'/') if bytes.get(self.pos + 1) == Some(&b'*') => {
                    let start = self.pos;
                    match source[start + 2..].find("*/") {
                        Some(i) => self.pos = start + 2 + i + 2,
                        None => {
                            return Err(self.unterminated(
                                start,
                                ErrorKind::UnterminatedComment,
                                "block comment",
                            ));
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn byte(&self) -> Option<u8> {
        self.source.as_bytes().get(self.pos).copied()
    }

    fn skip_while(&mut self, pred: impl Fn(u8) -> bool) {
        while self.byte().is_some_and(&pred) {
            self.pos += 1;
        }
    }

    fn peek_ident_char(&self) -> bool {
        self.byte().is_some_and(is_ident_continue)
    }

    /// An error for a character that cannot start a token. Reports the whole character, which
    /// may be several bytes.
    fn invalid_char(&self, start: usize) -> Error {
        let ch = self.source[start..]
            .chars()
            .next()
            .unwrap_or(char::REPLACEMENT_CHARACTER);
        Error::at(
            ErrorKind::InvalidCharacter,
            span_of(start, start + ch.len_utf8()),
            format!("unexpected character {ch:?}"),
        )
    }

    /// An error for a quoted or commented construct that runs to the end of input. The span
    /// covers from `start` to the end.
    fn unterminated(&self, start: usize, kind: ErrorKind, what: &str) -> Error {
        Error::at(
            kind,
            span_of(start, self.source.len()),
            format!("unterminated {what}"),
        )
    }
}

impl Iterator for Lexer<'_> {
    type Item = Result<Token>;

    fn next(&mut self) -> Option<Result<Token>> {
        if self.done {
            return None;
        }
        match self.scan() {
            Ok(Some(token)) => Some(Ok(token)),
            Ok(None) => {
                self.done = true;
                None
            }
            Err(error) => {
                self.done = true;
                Some(Err(error))
            }
        }
    }
}

/// Source offsets are stored as `u32` in spans. [`check_source_len`] guarantees they fit.
fn span_of(start: usize, end: usize) -> Span {
    Span::new(start as u32, end as u32)
}

/// Rejects sources over `limits.max_sql_bytes`, or over `u32::MAX` bytes, since spans store
/// `u32` offsets.
fn check_source_len(len: usize, limits: &Limits) -> Result<()> {
    let max = limits.max_sql_bytes.min(u32::MAX as usize);
    if len > max {
        return Err(Error::new(
            ErrorKind::LimitExceeded,
            format!("SQL text is {len} bytes, which exceeds the limit of {max} bytes"),
        ));
    }
    Ok(())
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
