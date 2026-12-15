// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::borrow::Cow;

use super::*;
use crate::ErrorKind;

/// Reserved words from `docs/SQL_GRAMMAR.md`.
const SPEC_KEYWORDS: &str = "ADD ALL ALTER AND AS ASC BEGIN BETWEEN BIGINT BLOB BOOLEAN BY BYTEA \
    CAST COLUMN COMMIT CREATE DEFAULT DELETE DESC DISTINCT DOUBLE DROP EXISTS FALSE FLOAT FROM \
    GROUP HAVING IF IN INSERT INT INTEGER INTO IS JOIN KEY LIKE LIMIT NOT NULL OFFSET ON OR ORDER \
    PRECISION PRIMARY REAL RELEASE ROLLBACK SAVEPOINT SELECT SET SMALLINT TABLE TEXT TINYINT TO \
    TRANSACTION TRUE UBIGINT UNIQUE UPDATE VALUES VARCHAR WHERE WORK";

fn lex(source: &str) -> Vec<TokenKind> {
    tokenize(source, &Limits::DEFAULT)
        .unwrap_or_else(|e| panic!("{source:?} failed: {e}"))
        .into_iter()
        .map(|t| t.kind)
        .collect()
}

fn lex_error(source: &str) -> Error {
    match tokenize(source, &Limits::DEFAULT) {
        Ok(tokens) => panic!("{source:?} lexed to {tokens:?}, expected an error"),
        Err(error) => error,
    }
}

fn error_kind(source: &str) -> ErrorKind {
    lex_error(source).kind()
}

fn tokens(source: &str) -> Vec<Token> {
    tokenize(source, &Limits::DEFAULT).unwrap()
}

fn kw(keyword: Keyword) -> TokenKind {
    TokenKind::Keyword(keyword)
}

/// A small deterministic PRNG (xorshift64), so the property tests need no `rand` crate.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

#[test]
fn every_reserved_word_round_trips_case_insensitively() {
    for word in SPEC_KEYWORDS.split_whitespace() {
        let keyword = Keyword::from_ident(word).unwrap_or_else(|| panic!("{word} not a keyword"));
        assert_eq!(keyword.as_str(), word);
        let lower = word.to_ascii_lowercase();
        let mixed: String = word
            .chars()
            .enumerate()
            .map(|(i, c)| {
                if i % 2 == 0 {
                    c.to_ascii_lowercase()
                } else {
                    c
                }
            })
            .collect();
        assert_eq!(Keyword::from_ident(&lower), Some(keyword), "{lower}");
        assert_eq!(Keyword::from_ident(&mixed), Some(keyword), "{mixed}");
        assert_eq!(lex(&mixed), vec![kw(keyword)], "{mixed}");
    }
}

#[test]
fn keyword_boundary_is_whole_word() {
    for word in ["selected", "selects", "SELECT1", "_select", "x1", "sel"] {
        assert_eq!(lex(word), vec![TokenKind::Identifier], "{word}");
    }
    assert_eq!(Keyword::from_ident("transactions"), None);
    assert_eq!(Keyword::from_ident(""), None);
    assert_eq!(Keyword::from_ident("SÉLECT"), None);
    assert_eq!(Keyword::from_ident("ABCDEFGHIJKLMNOP"), None);
}

#[test]
fn identifiers_fold_to_lowercase_and_borrow_when_possible() {
    let source = "FooBar foobar";
    let toks = tokens(source);
    assert!(matches!(identifier_text(source, &toks[0]), Cow::Owned(ref s) if s == "foobar"));
    assert!(matches!(
        identifier_text(source, &toks[1]),
        Cow::Borrowed("foobar")
    ));
    let source = "SELECT";
    assert_eq!(identifier_text(source, &tokens(source)[0]), "select");
}

#[test]
fn operators_and_punctuation() {
    assert_eq!(
        lex("= <> != < <= > >= + - * / % || ( ) , ; ."),
        vec![
            TokenKind::Eq,
            TokenKind::NotEq,
            TokenKind::NotEq,
            TokenKind::Lt,
            TokenKind::LtEq,
            TokenKind::Gt,
            TokenKind::GtEq,
            TokenKind::Plus,
            TokenKind::Minus,
            TokenKind::Star,
            TokenKind::Slash,
            TokenKind::Percent,
            TokenKind::Concat,
            TokenKind::LParen,
            TokenKind::RParen,
            TokenKind::Comma,
            TokenKind::Semicolon,
            TokenKind::Dot,
        ]
    );
    // Operators without spaces.
    assert_eq!(
        lex("<><=>=<>!=||"),
        vec![
            TokenKind::NotEq,
            TokenKind::LtEq,
            TokenKind::GtEq,
            TokenKind::NotEq,
            TokenKind::NotEq,
            TokenKind::Concat,
        ]
    );
}

#[test]
fn lone_bang_and_pipe_are_invalid() {
    assert_eq!(error_kind("!"), ErrorKind::InvalidCharacter);
    assert_eq!(error_kind("a ! b"), ErrorKind::InvalidCharacter);
    assert_eq!(error_kind("|"), ErrorKind::InvalidCharacter);
    assert_eq!(error_kind("a | b"), ErrorKind::InvalidCharacter);
    assert_eq!(error_kind("#"), ErrorKind::InvalidCharacter);
    assert_eq!(error_kind("1\u{a0}2"), ErrorKind::InvalidCharacter);
}

#[test]
fn spans_are_exact() {
    let source = "SELECT a, 'x'";
    let spans: Vec<Span> = tokens(source).iter().map(|t| t.span).collect();
    assert_eq!(
        spans,
        vec![
            Span::new(0, 6),
            Span::new(7, 8),
            Span::new(8, 9),
            Span::new(10, 13),
        ]
    );
    assert_eq!(spans[3].slice(source), Some("'x'"));
}

#[test]
fn quoted_identifiers() {
    let source = r#""Foo""Bar""#;
    let toks = tokens(source);
    assert_eq!(toks[0].kind, TokenKind::QuotedIdentifier);
    assert_eq!(identifier_text(source, &toks[0]), "Foo\"Bar");
    // Case is preserved, and no escape means no allocation.
    let source = r#""MiXed""#;
    let toks = tokens(source);
    assert!(matches!(
        identifier_text(source, &toks[0]),
        Cow::Borrowed("MiXed")
    ));
    let source = r#""""""""#;
    assert_eq!(identifier_text(source, &tokens(source)[0]), "\"\"");
    assert_eq!(error_kind(r#""""#), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind(r#""abc"#), ErrorKind::UnterminatedString);
}

#[test]
fn string_literals() {
    let source = "'it''s'";
    let toks = tokens(source);
    assert_eq!(toks[0].kind, TokenKind::String);
    assert_eq!(toks[0].span, Span::new(0, 7));
    assert_eq!(string_value(source, &toks[0]), "it's");
    assert_eq!(string_value("''", &tokens("''")[0]), "");
    // Strings span lines and allow UTF-8. Comment markers and `--` inside are text.
    let source = "'a\nb ✓ --x /* y */'";
    assert_eq!(lex(source), vec![TokenKind::String]);
    assert_eq!(
        string_value(source, &tokens(source)[0]),
        "a\nb ✓ --x /* y */"
    );
    assert_eq!(error_kind("'abc"), ErrorKind::UnterminatedString);
    assert_eq!(error_kind("'abc''"), ErrorKind::UnterminatedString);
    let error = lex_error("'abc");
    assert_eq!(error.span(), Some(Span::new(0, 4)));
}

#[test]
fn blob_literals() {
    let source = "X'0aFF' x'00'";
    let toks = tokens(source);
    assert_eq!(toks[0].kind, TokenKind::Blob);
    assert_eq!(toks[0].span, Span::new(0, 7));
    assert_eq!(blob_value(source, &toks[0]), vec![0x0a, 0xff]);
    assert_eq!(blob_value(source, &toks[1]), vec![0x00]);
    // `x''` is an empty, valid blob.
    let source = "x''";
    let toks = tokens(source);
    assert_eq!(toks[0].kind, TokenKind::Blob);
    assert!(blob_value(source, &toks[0]).is_empty());
    // A space breaks the prefix: `X` is an identifier and `'ab'` a string.
    assert_eq!(
        lex("X 'ab'"),
        vec![TokenKind::Identifier, TokenKind::String]
    );

    assert_eq!(error_kind("X'0'"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("X'zz'"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("X'0g'"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("X'ab"), ErrorKind::UnterminatedString);
    assert_eq!(lex_error("X'ab").span(), Some(Span::new(1, 4)));
}

#[test]
fn integer_literals() {
    assert_eq!(lex("0"), vec![TokenKind::Integer(0)]);
    assert_eq!(lex("007"), vec![TokenKind::Integer(7)]);
    assert_eq!(
        lex("18446744073709551615"),
        vec![TokenKind::Integer(u64::MAX)]
    );
    assert_eq!(
        error_kind("18446744073709551616"),
        ErrorKind::MalformedLiteral
    );
}

#[test]
fn decimal_literals() {
    for source in [
        "1.", ".5", "1.5", "1e10", "1.5E-3", ".5e+2", "1.e5", "0.0", "1E+2",
    ] {
        assert_eq!(lex(source), vec![TokenKind::Decimal], "{source}");
    }
    // Maximal munch: `1.` then `.2`. The parser rejects the pair.
    assert_eq!(lex("1..2"), vec![TokenKind::Decimal, TokenKind::Decimal]);
    // A `.` not followed by a digit is a separator.
    assert_eq!(
        lex("a.b"),
        vec![TokenKind::Identifier, TokenKind::Dot, TokenKind::Identifier]
    );
    assert_eq!(lex("."), vec![TokenKind::Dot]);

    assert_eq!(error_kind("1e999"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("1.5e"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("1e+"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("1e-"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("12abc"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("1.a"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("1_000"), ErrorKind::MalformedLiteral);
}

#[test]
fn parameters() {
    assert_eq!(lex("?"), vec![TokenKind::Parameter(None)]);
    assert_eq!(lex("$1"), vec![TokenKind::Parameter(Some(1))]);
    assert_eq!(lex("$1024"), vec![TokenKind::Parameter(Some(1024))]);
    assert_eq!(error_kind("$1025"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("$0"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("$"), ErrorKind::MalformedLiteral);
    assert_eq!(error_kind("$1x"), ErrorKind::MalformedLiteral);
    assert_eq!(
        error_kind("$99999999999999999999999"),
        ErrorKind::MalformedLiteral
    );
    let small = Limits {
        max_parameters: 5,
        ..Limits::DEFAULT
    };
    assert!(tokenize("$5", &small).is_ok());
    assert_eq!(
        tokenize("$6", &small).unwrap_err().kind(),
        ErrorKind::MalformedLiteral
    );
}

#[test]
fn comments_and_trivia() {
    assert_eq!(
        lex("SELECT 1 -- hi"),
        vec![kw(Keyword::Select), TokenKind::Integer(1)]
    );
    assert_eq!(
        lex("1 -- c\n2"),
        vec![TokenKind::Integer(1), TokenKind::Integer(2)]
    );
    assert_eq!(
        lex("/* a */ 1 /* b **/ 2 /**/3"),
        vec![
            TokenKind::Integer(1),
            TokenKind::Integer(2),
            TokenKind::Integer(3)
        ]
    );
    // Not nested: the first `*/` closes the comment.
    assert_eq!(lex("/* /* */ 1"), vec![TokenKind::Integer(1)]);
    assert_eq!(lex("/*/ 1 */ 2"), vec![TokenKind::Integer(2)]);
    assert_eq!(lex("-- only"), vec![]);
    assert_eq!(lex(""), vec![]);
    assert_eq!(lex(" \t\r\n\x0c"), vec![]);
    // `-` and `/` alone are operators.
    assert_eq!(
        lex("1-2/3"),
        vec![
            TokenKind::Integer(1),
            TokenKind::Minus,
            TokenKind::Integer(2),
            TokenKind::Slash,
            TokenKind::Integer(3)
        ]
    );
    // `--` and `/*` inside a string are text.
    assert_eq!(lex("'--' '/*'"), vec![TokenKind::String, TokenKind::String]);

    assert_eq!(
        error_kind("/* unterminated"),
        ErrorKind::UnterminatedComment
    );
    assert_eq!(error_kind("/*/"), ErrorKind::UnterminatedComment);
    assert_eq!(lex_error("1 /* x").span(), Some(Span::new(2, 6)));
}

#[test]
fn non_ascii_is_allowed_only_in_literals_and_comments() {
    let source = "'é' \"ü\" -- ✓\n /* ✓ */";
    assert_eq!(
        lex(source),
        vec![TokenKind::String, TokenKind::QuotedIdentifier]
    );
    // Outside those, a non-ASCII character is an invalid character with a full-character span.
    assert_eq!(error_kind("é"), ErrorKind::InvalidCharacter);
    assert_eq!(lex_error("é").span(), Some(Span::new(0, 2)));
    assert_eq!(lex_error("a é").span(), Some(Span::new(2, 4)));
    // An identifier ends before a non-ASCII letter, which is then invalid.
    assert_eq!(lex_error("aé").span(), Some(Span::new(1, 3)));
    assert_eq!(lex_error("😀").span(), Some(Span::new(0, 4)));
}

#[test]
fn value_helpers_return_empty_for_mismatched_tokens() {
    let source = "'x' x'00' ident";
    let toks = tokens(source);
    assert_eq!(identifier_text(source, &toks[0]), "");
    assert_eq!(string_value(source, &toks[2]), "");
    assert!(blob_value(source, &toks[0]).is_empty());
    // A span that does not lie in the source gives an empty value too.
    let bogus = Token {
        kind: TokenKind::String,
        span: Span::new(1, 100),
    };
    assert_eq!(string_value(source, &bogus), "");
}

#[test]
fn iterator_stops_after_an_error() {
    let mut lexer = Lexer::new("1 ! 2", &Limits::DEFAULT).unwrap();
    assert!(lexer.next().unwrap().is_ok());
    assert_eq!(
        lexer.next().unwrap().unwrap_err().kind(),
        ErrorKind::InvalidCharacter
    );
    assert!(lexer.next().is_none());
    assert!(lexer.next().is_none());
}

#[test]
fn iterator_yields_tokens_before_a_limit_error() {
    let limits = Limits {
        max_tokens: 2,
        ..Limits::DEFAULT
    };
    let mut lexer = Lexer::new("1 2 3 4", &limits).unwrap();
    assert!(lexer.next().unwrap().is_ok());
    assert!(lexer.next().unwrap().is_ok());
    assert_eq!(
        lexer.next().unwrap().unwrap_err().kind(),
        ErrorKind::LimitExceeded
    );
    assert!(lexer.next().is_none());
}

#[test]
fn source_length_limit() {
    let limits = Limits {
        max_sql_bytes: 4,
        ..Limits::DEFAULT
    };
    assert!(tokenize("1234", &limits).is_ok());
    assert_eq!(
        tokenize("SELECT", &limits).unwrap_err().kind(),
        ErrorKind::LimitExceeded
    );
    assert_eq!(
        tokenize_bytes(b"SELECT", &limits).unwrap_err().kind(),
        ErrorKind::LimitExceeded
    );
    assert!(Lexer::new("SELECT", &limits).is_err());
}

#[test]
fn token_count_limit() {
    let limits = Limits {
        max_tokens: 2,
        ..Limits::DEFAULT
    };
    assert_eq!(tokenize("1 2", &limits).unwrap().len(), 2);
    let error = tokenize("1 2 3", &limits).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded);
    assert_eq!(error.span(), Some(Span::new(4, 5)));
}

#[test]
fn tokenize_bytes_validates_utf8() {
    let toks = tokenize_bytes(b"select 1", &Limits::DEFAULT).unwrap();
    assert_eq!(toks.len(), 2);
    let error = tokenize_bytes(b"SELECT \xff", &Limits::DEFAULT).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidUtf8);
    assert_eq!(error.span(), Some(Span::new(7, 8)));
    // A truncated multi-byte sequence is also invalid at its first byte.
    let error = tokenize_bytes(b"a\xe2\x9c", &Limits::DEFAULT).unwrap_err();
    assert_eq!(error.span(), Some(Span::new(1, 2)));
}

#[test]
fn empty_and_whitespace_only_inputs() {
    assert!(tokenize("", &Limits::DEFAULT).unwrap().is_empty());
    assert!(
        tokenize("  -- nothing\n/* here */\n", &Limits::DEFAULT)
            .unwrap()
            .is_empty()
    );
}

/// Lexing never panics, and every span is in range and on character boundaries, for random
/// inputs built from SQL fragments and multi-byte characters.
#[test]
fn random_inputs_produce_valid_spans() {
    const PIECES: &[&str] = &[
        "SELECT",
        "select",
        "x",
        "X",
        "'",
        "\"",
        "''",
        "\"\"",
        "-",
        "--",
        "/",
        "/*",
        "*/",
        "*",
        "\n",
        " ",
        "é",
        "✓",
        "\u{1F600}",
        "$",
        "$1",
        "$0",
        "?",
        "<",
        ">",
        "<>",
        "!",
        "=",
        "|",
        "||",
        "(",
        ")",
        ".",
        "1",
        "0",
        "9",
        "e",
        "E",
        "+",
        "1.5",
        "1e5",
        "_",
        "a",
        "X'",
        "0x",
        "'é'",
        "\"ü\"",
        "--✓\n",
    ];
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut lexed_ok = 0;
    for _ in 0..500 {
        let len = rng.below(30);
        let source: String = (0..len).map(|_| PIECES[rng.below(PIECES.len())]).collect();
        match tokenize(&source, &Limits::DEFAULT) {
            Ok(tokens) => {
                lexed_ok += 1;
                let mut prev_end = 0;
                for token in &tokens {
                    let span = token.span;
                    assert!(span.start <= span.end, "{source:?}: {span:?}");
                    assert!(span.start >= prev_end, "{source:?}: overlap at {span:?}");
                    assert!(!span.is_empty(), "{source:?}: empty token");
                    assert!(span.slice(&source).is_some(), "{source:?}: {span:?}");
                    prev_end = span.end;
                    // The helpers must not panic on any token.
                    let _ = identifier_text(&source, token);
                    let _ = string_value(&source, token);
                    let _ = blob_value(&source, token);
                }
            }
            Err(error) => {
                if let Some(span) = error.span() {
                    assert!(span.start <= span.end, "{source:?}: {span:?}");
                    assert!(span.slice(&source).is_some(), "{source:?}: {span:?}");
                }
            }
        }
    }
    // Make sure the generator does not only produce errors.
    assert!(lexed_ok > 0);
}

/// Arbitrary bytes through the byte entry point never panic.
#[test]
fn random_bytes_never_panic() {
    const BYTES: &[u8] = b"sSELECT 1.'\"x$?-/*\n\xe2\x9c\x93\xff\x80";
    let mut rng = Rng(0xD1B5_4A32_D192_ED03);
    for _ in 0..500 {
        let len = rng.below(40);
        let bytes: Vec<u8> = (0..len).map(|_| BYTES[rng.below(BYTES.len())]).collect();
        if let Err(error) = tokenize_bytes(&bytes, &Limits::DEFAULT)
            && let Some(span) = error.span()
        {
            assert!(span.end as usize <= bytes.len(), "{bytes:?}: {span:?}");
        }
    }
}
