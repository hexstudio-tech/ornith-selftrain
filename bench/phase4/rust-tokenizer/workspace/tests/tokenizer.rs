use tokenizer::{tokenize, Kw, LexError, Lexer, Spanned, Tok};

fn toks(src: &str) -> Vec<Tok<'_>> {
    tokenize(src).unwrap().into_iter().map(|s| s.tok).collect()
}

#[test]
fn identifiers_keywords_numbers() {
    assert_eq!(
        toks("let x_1 = 1_000 + _y;"),
        vec![Tok::Keyword(Kw::Let), Tok::Ident("x_1"), Tok::Op("="), Tok::Int(1000), Tok::Op("+"), Tok::Ident("_y"), Tok::Op(";")]
    );
    assert_eq!(toks("fn iff else returns"), vec![Tok::Keyword(Kw::Fn), Tok::Ident("iff"), Tok::Keyword(Kw::Else), Tok::Ident("returns")]);
    assert_eq!(toks("9223372036854775807"), vec![Tok::Int(i64::MAX)]);
    assert_eq!(toks(""), vec![]);
}

#[test]
fn longest_operator_wins() {
    assert_eq!(
        toks("a<=b==c->d&&!e||f<g"),
        vec![
            Tok::Ident("a"), Tok::Op("<="), Tok::Ident("b"), Tok::Op("=="), Tok::Ident("c"), Tok::Op("->"), Tok::Ident("d"),
            Tok::Op("&&"), Tok::Op("!"), Tok::Ident("e"), Tok::Op("||"), Tok::Ident("f"), Tok::Op("<"), Tok::Ident("g"),
        ]
    );
    assert_eq!(toks("= ="), vec![Tok::Op("="), Tok::Op("=")]);
}

#[test]
fn strings_and_escapes() {
    assert_eq!(toks(r#""a\tb\n\\ \"q\"""#), vec![Tok::Str("a\tb\n\\ \"q\"".to_string())]);
    assert_eq!(toks(r#""città""#), vec![Tok::Str("città".to_string())]);
    assert_eq!(tokenize("x \"ab\\q\""), Err(LexError::BadEscape { line: 1, col: 6 }));
    assert_eq!(tokenize("\n  \"abc"), Err(LexError::UnterminatedString { line: 2, col: 3 }));
    assert_eq!(tokenize("\"ab\ncd\""), Err(LexError::UnterminatedString { line: 1, col: 1 }));
}

#[test]
fn positions_and_comments() {
    let src = "let a = 1; // note\n  if a {\n\treturn \"é\" }";
    let v = tokenize(src).unwrap();
    let pos: Vec<(usize, usize)> = v.iter().map(|s| (s.line, s.col)).collect();
    assert_eq!(pos, vec![(1, 1), (1, 5), (1, 7), (1, 9), (1, 10), (2, 3), (2, 6), (2, 8), (3, 2), (3, 9), (3, 13)]);
    assert_eq!(v[9], Spanned { tok: Tok::Str("é".into()), line: 3, col: 9 });
    assert_eq!(toks("// only a comment"), vec![]);
    assert_eq!(toks("a / b // c"), vec![Tok::Ident("a"), Tok::Op("/"), Tok::Ident("b")]);
}

#[test]
fn number_errors() {
    assert_eq!(tokenize("x = 9223372036854775808"), Err(LexError::IntOverflow { line: 1, col: 5 }));
    assert_eq!(tokenize("  12ab"), Err(LexError::BadNumber { line: 1, col: 3 }));
    assert_eq!(tokenize("1__0"), Err(LexError::BadNumber { line: 1, col: 1 }));
    assert_eq!(tokenize("7_"), Err(LexError::BadNumber { line: 1, col: 1 }));
}

#[test]
fn unexpected_characters_stop_the_lexer() {
    assert_eq!(tokenize("a + #"), Err(LexError::Unexpected { ch: '#', line: 1, col: 5 }));
    assert_eq!(tokenize("x | y"), Err(LexError::Unexpected { ch: '|', line: 1, col: 3 }));
    assert_eq!(tokenize("é"), Err(LexError::Unexpected { ch: 'é', line: 1, col: 1 }));
    let mut lx = Lexer::new("a $ b");
    assert!(matches!(lx.next(), Some(Ok(_))));
    assert!(matches!(lx.next(), Some(Err(LexError::Unexpected { ch: '$', .. }))));
    assert_eq!(lx.next(), None);
    assert_eq!(lx.next(), None);
}

#[test]
fn tokens_borrow_the_source() {
    let src = String::from("name");
    let v = tokenize(&src).unwrap();
    match v[0].tok {
        Tok::Ident(s) => assert!(std::ptr::eq(s.as_ptr(), src.as_ptr())),
        _ => panic!(),
    }
}
