use text_wrap::{justify, wrap};

#[test]
fn greedy_lines() {
    assert_eq!(wrap("the quick brown fox jumps over the lazy dog", 10), ["the quick", "brown fox", "jumps over", "the lazy", "dog"]);
    assert_eq!(wrap("a b c", 5), ["a b c"]);
    assert_eq!(wrap("a b c", 4), ["a b", "c"]);
    assert_eq!(wrap("one", 3), ["one"]);
}

#[test]
fn any_whitespace_between_words() {
    assert_eq!(wrap("  lots   of\tspace\nhere  ", 9), ["lots of", "space", "here"]);
    assert_eq!(wrap("", 5), Vec::<String>::new());
    assert_eq!(wrap(" \n \t\n", 5), Vec::<String>::new());
}

#[test]
fn paragraphs() {
    assert_eq!(wrap("one two\n\nthree", 20), ["one two", "", "three"]);
    assert_eq!(wrap("\n\n a \n \t \n\n\nb c\n\n", 20), ["a", "", "b c"]);
    assert_eq!(wrap("x\r\n\r\ny", 20), ["x", "", "y"]);
}

#[test]
fn characters_not_bytes() {
    assert_eq!(wrap("ééé èè à", 6), ["ééé èè", "à"]);
    assert_eq!(wrap("日本語 です", 6), ["日本語 です"]);
    assert_eq!(wrap("ααααα", 2), ["αα", "αα", "α"]);
}

#[test]
fn long_words_are_cut() {
    assert_eq!(wrap("abcdefghij", 4), ["abcd", "efgh", "ij"]);
    assert_eq!(wrap("ab abcdefgh c", 4), ["ab", "abcd", "efgh", "c"]);
    assert_eq!(wrap("ab abcdef c d", 4), ["ab", "abcd", "ef c", "d"]);
    assert_eq!(wrap("abcd ef", 4), ["abcd", "ef"]);
    assert_eq!(wrap("x y", 1), ["x", "y"]);
}

#[test]
fn justified_lines() {
    assert_eq!(
        justify("the quick brown fox jumps over the lazy dog", 11),
        ["the   quick", "brown   fox", "jumps  over", "the    lazy", "dog"]
    );
    assert_eq!(justify("a b c d e f", 9), ["a b c d e", "f"]);
    assert_eq!(justify("a bb c dd", 8), ["a  bb  c", "dd"]);
    assert_eq!(justify("aa b c d e", 8), ["aa b c d", "e"]);
    assert_eq!(justify("aa b c d e", 7), ["aa  b c", "d e"]);
}

#[test]
fn justify_keeps_last_lines_and_single_words() {
    assert_eq!(justify("one two three\n\nfour five", 9), ["one   two", "three", "", "four five"]);
    assert_eq!(justify("abcdefgh ij", 4), ["abcd", "efgh", "ij"]);
    assert_eq!(justify("wide wörds here", 11), ["wide  wörds", "here"]);
}

#[test]
#[should_panic]
fn zero_width_panics() {
    wrap("text", 0);
}

#[test]
#[should_panic]
fn zero_width_panics_for_justify_too() {
    justify("", 0);
}
