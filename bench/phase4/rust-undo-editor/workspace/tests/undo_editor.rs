use undo_editor::Editor;

fn typed(e: &mut Editor, s: &str) {
    for c in s.chars() {
        e.insert(&c.to_string());
    }
}

#[test]
fn editing_with_a_cursor() {
    let mut e = Editor::new();
    e.insert("hello");
    e.move_to(0);
    e.insert(">> ");
    assert_eq!((e.text(), e.cursor()), (">> hello", 3));
    e.move_to(100);
    assert_eq!(e.cursor(), 8);
    e.backspace(2);
    assert_eq!(e.text(), ">> hel");
    e.move_to(1);
    e.delete(10);
    assert_eq!((e.text(), e.cursor()), (">", 1));
    let f = Editor::from("città");
    assert_eq!(f.cursor(), 5);
}

#[test]
fn unicode_positions_are_characters() {
    let mut e = Editor::from("añb");
    e.move_to(2);
    e.backspace(1);
    assert_eq!((e.text(), e.cursor()), ("ab", 1));
    e.insert("日本");
    assert_eq!((e.text(), e.cursor()), ("a日本b", 3));
    e.delete(1);
    assert_eq!(e.text(), "a日本");
}

#[test]
fn undo_restores_text_and_cursor() {
    let mut e = Editor::from("abc");
    e.move_to(1);
    e.insert("XY");
    e.move_to(0);
    e.delete(2);
    assert_eq!(e.text(), "Ybc");
    assert!(e.undo());
    assert_eq!((e.text(), e.cursor()), ("aXYbc", 0));
    assert!(e.undo());
    assert_eq!((e.text(), e.cursor()), ("abc", 1));
    assert!(!e.undo());
    assert!(e.redo());
    assert_eq!((e.text(), e.cursor()), ("aXYbc", 3));
    assert!(e.redo());
    assert_eq!((e.text(), e.cursor()), ("Ybc", 0));
    assert!(!e.redo());
}

#[test]
fn new_edit_clears_redo_and_noops_are_not_recorded() {
    let mut e = Editor::new();
    e.insert("ab");
    e.backspace(1);
    e.undo();
    e.insert("!");
    assert!(!e.redo());
    assert_eq!(e.text(), "ab!");
    e.move_to(0);
    e.backspace(3);
    e.insert("");
    e.delete(0);
    assert!(e.undo());
    assert_eq!(e.text(), "ab");
}

#[test]
fn typing_is_merged_into_words() {
    let mut e = Editor::new();
    typed(&mut e, "hey you");
    assert_eq!(e.text(), "hey you");
    assert!(e.undo());
    assert_eq!((e.text(), e.cursor()), ("hey ", 4));
    assert!(e.undo());
    assert_eq!(e.text(), "hey");
    assert!(e.undo());
    assert_eq!(e.text(), "");
    assert!(!e.undo());
    assert!(e.redo());
    assert_eq!(e.text(), "hey");
}

#[test]
fn moving_or_other_edits_break_the_merge() {
    let mut e = Editor::new();
    typed(&mut e, "ab");
    e.move_to(2);
    typed(&mut e, "cd");
    e.insert("ef");
    typed(&mut e, "g");
    e.undo();
    assert_eq!(e.text(), "abcdef");
    e.undo();
    assert_eq!(e.text(), "abcd");
    e.undo();
    assert_eq!(e.text(), "ab");
    let mut f = Editor::new();
    typed(&mut f, "xy");
    f.undo();
    f.redo();
    typed(&mut f, "z");
    f.undo();
    assert_eq!(f.text(), "xy");
}

#[test]
fn replace_all() {
    let mut e = Editor::from("old text");
    e.select_all_replace("new");
    assert_eq!((e.text(), e.cursor()), ("new", 3));
    e.undo();
    assert_eq!((e.text(), e.cursor()), ("old text", 8));
}
