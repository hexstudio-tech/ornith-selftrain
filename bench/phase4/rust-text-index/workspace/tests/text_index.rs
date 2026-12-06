use text_index::Index;

const TEXT: &str = "The cat sat.\nthe CAT ran, the dog\nsat-down; Città città!";

#[test]
fn counts_ignore_case() {
    let ix = Index::new(TEXT);
    assert_eq!(ix.count("the"), 3);
    assert_eq!(ix.count("Cat"), 2);
    assert_eq!(ix.count("CITTÀ"), 2);
    assert_eq!(ix.count("sat"), 2);
    assert_eq!(ix.count("bird"), 0);
}

#[test]
fn lines() {
    let ix = Index::new(TEXT);
    assert_eq!(ix.lines("the"), vec![1, 2]);
    assert_eq!(ix.lines("sat"), vec![1, 3]);
    assert_eq!(ix.lines("down"), vec![3]);
    assert_eq!(ix.lines("nope"), Vec::<usize>::new());
}

#[test]
fn forms_point_into_the_text() {
    let ix = Index::new(TEXT);
    assert_eq!(ix.forms("the"), vec!["The", "the"]);
    assert_eq!(ix.forms("cat"), vec!["cat", "CAT"]);
    let f = ix.forms("città");
    assert_eq!(f, vec!["Città", "città"]);
    let start = TEXT.as_ptr() as usize;
    assert!(f.iter().all(|w| (w.as_ptr() as usize) >= start && (w.as_ptr() as usize) < start + TEXT.len()));
}

#[test]
fn most_common() {
    let ix = Index::new(TEXT);
    assert_eq!(
        ix.most_common(4),
        vec![("the".to_string(), 3), ("cat".to_string(), 2), ("città".to_string(), 2), ("sat".to_string(), 2)]
    );
    assert_eq!(ix.most_common(0), vec![]);
    assert_eq!(Index::new("").most_common(3), vec![]);
}

#[test]
fn context_slices() {
    let ix = Index::new(TEXT);
    assert_eq!(ix.context("ran", 1), vec!["CAT ran, the"]);
    assert_eq!(ix.context("The", 1), vec!["The cat", "sat.\nthe CAT", "ran, the dog"]);
    assert_eq!(ix.context("città", 5), vec!["ran, the dog\nsat-down; Città città", "the dog\nsat-down; Città città"]);
    assert_eq!(ix.context("dog", 0), vec!["dog"]);
}

#[test]
fn words_and_lifetimes() {
    let text = String::from("a1 b2,,c3\n\nd4");
    let (words, ctx) = {
        let ix = Index::new(&text);
        let w: Vec<&str> = ix.words().collect();
        (w, ix.context("c3", 1))
    };
    assert_eq!(words, vec!["a1", "b2", "c3", "d4"]);
    assert_eq!(ctx, vec!["b2,,c3\n\nd4"]);
    assert_eq!(Index::new(" ,; ").words().count(), 0);
}
