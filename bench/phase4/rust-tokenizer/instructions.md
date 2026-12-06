# Tokenizer

Implement `Lexer<'a>`, an iterator over the tokens of a small language, yielding `Result<Spanned<'a>, LexError>`.

Tokens (`Tok<'a>`):
- `Ident(&'a str)`: a letter or `_`, then letters, digits or `_` (ASCII only). The keywords `let`, `fn`, `if`, `else` and
  `return` are `Keyword(Kw::Let)` and so on instead.
- `Int(i64)`: decimal digits, optionally with single `_` between digits (`1_000`); a value that does not fit `i64` is
  `LexError::IntOverflow`. A number followed directly by a letter, or an `_` that is not between two digits, is
  `LexError::BadNumber` (`12ab`, `1__0`, `7_`).
- `Str(String)`: double-quoted, with escapes `\n`, `\t`, `\\` and `\"`; any other escape is `LexError::BadEscape`, a missing
  closing quote is `LexError::UnterminatedString` (strings may not contain a raw line break: that is unterminated too).
- `Op(&'a str)`: the longest match among `== != <= >= -> && || + - * / % = < > ! ( ) { } , ;`.
- Spaces, tabs, line breaks and comments (`//` to end of line) are skipped.

Each token comes with its position: `Spanned { tok, line, col }`, the line and column (both from 1, columns counted in
characters) of its first character. Errors carry the position where the bad token starts (for a string, its opening
quote), except `BadEscape`, which carries the position of the backslash. Any other character is
`LexError::Unexpected { ch, line, col }`.

After an error the iterator ends (it returns `None`). `tokenize(src) -> Result<Vec<Spanned>, LexError>` collects everything
or returns the first error.
