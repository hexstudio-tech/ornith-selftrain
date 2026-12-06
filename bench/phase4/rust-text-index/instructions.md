# Text index

Implement `Index<'a>`, a word index over a text it borrows (it must not copy the text or the words).

- `Index::new(text: &'a str)`. Words are maximal runs of alphanumeric characters (Unicode: `char::is_alphanumeric`);
  everything else separates them. Lines are separated by `\n`, numbered from 1.
- `.count(word) -> usize`: how many times the word occurs, **ignoring case** (`"The"` and `"the"` are the same word;
  compare with `to_lowercase`).
- `.lines(word) -> Vec<usize>`: the line numbers where it occurs, ascending, each once.
- `.forms(word) -> Vec<&'a str>`: the different spellings of the word as they appear in the text (slices of the text),
  in order of first appearance.
- `.most_common(n) -> Vec<(String, usize)>`: the `n` most frequent words (lowercase) with their counts, by count
  descending, then alphabetically.
- `.context(word, k) -> Vec<&'a str>`: for every occurrence, the slice of the text from the start of the `k`-th word before
  it to the end of the `k`-th word after it (fewer at the edges of the text; words on other lines count too). The
  returned slices must point into the original text.
- `.words() -> impl Iterator<Item = &'a str> + '_` yields every word of the text in order.

The result of `forms`, `context` and `words` must stay usable after the `Index` itself is dropped, as long as the text lives.
