# PinSQL parser

`pinsql::parse(sql, &limits)` accepts one statement with an optional trailing semicolon.
`pinsql::parse_script(sql, &limits)` accepts semicolon-separated statements, skips empty
statements, and restarts parameter numbering for each statement. The returned AST owns its
data. Byte spans refer to the original source text, including when it contains a whole script.

The lexer builds a vector of token kinds and byte spans. The recursive-descent statement parser
advances a cursor through that vector and decodes identifiers and literals as it builds the AST.
The Pratt parser uses binding powers for expression precedence and holds pending operators and
nested expressions on an explicit stack. The expression depth limit also caps the height of
the finished tree. A long left-associated chain can reach the cap without any parentheses.

`?` placeholders are numbered in source order. Repeated `$N` placeholders refer to the same
slot. A statement uses one style. The binder assigns a type to each slot in the represented range.

Lexical errors cover malformed literals and unterminated strings or comments. The parser returns
`Syntax` for invalid grammar and `Unsupported` for recognized constructs outside the subset.
An unexpected token gets its source span. An unexpected end of input uses an empty span at the
end of the source. A configured bound violation returns `LimitExceeded`.

The defaults include 1 MiB of source, 65,536 tokens and expression depth 128. The first two
apply to the whole script. Raising the expression depth also permits deeper recursive walks
in the binder and evaluator.

[Grammar and precedence](SQL_GRAMMAR.md) · [Architecture and limits](SQL_ARCHITECTURE.md) ·
[Binder](SQL_BINDER.md)
