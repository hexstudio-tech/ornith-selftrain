use text_cursor::Buffer;

#[test]
fn text_and_lines() {
    assert_eq!(Buffer::new("").line_count(), 1);
    assert_eq!(Buffer::new("a\nb\n").line_count(), 3);
    assert_eq!(Buffer::new("a\nb\n").text(), "a\nb\n");
}

#[test]
fn start_and_end() {
    let mut b = Buffer::new("ab\ncde");
    assert_eq!(b.cursor_start().position(), (0, 0));
    assert_eq!(b.cursor_end().position(), (1, 3));
    assert_eq!(Buffer::new("x\n").cursor_end().position(), (1, 0));
}

#[test]
fn left_and_right_cross_lines_and_stop() {
    let mut b = Buffer::new("a\nb");
    let mut c = b.cursor_start();
    assert!(!c.left());
    let mut seen = vec![c.position()];
    while c.right() {
        seen.push(c.position());
    }
    assert_eq!(seen, vec![(0, 0), (0, 1), (1, 0), (1, 1)]);
    assert!(c.left() && c.left());
    assert_eq!(c.position(), (0, 1));
}

#[test]
fn up_and_down_clamp_the_column_and_forget_it() {
    let mut b = Buffer::new("long line\nab\nanother");
    let mut c = b.cursor_end();
    assert!(c.up());
    assert_eq!(c.position(), (1, 2));
    assert!(c.up());
    assert_eq!(c.position(), (0, 2));
    assert!(!c.up());
    assert_eq!(c.position(), (0, 2));
    assert!(c.down() && c.down());
    assert_eq!(c.position(), (2, 2));
    assert!(!c.down());
}

#[test]
fn insert_moves_after_the_text() {
    let mut b = Buffer::new("ad");
    {
        let mut c = b.cursor_start();
        c.right();
        c.insert("b\nc");
        assert_eq!(c.position(), (1, 1));
        c.insert("!");
    }
    assert_eq!(b.text(), "ab\nc!d");
    assert_eq!(b.line_count(), 2);
}

#[test]
fn backspace_and_delete() {
    let mut b = Buffer::new("a\nb");
    {
        let mut c = b.cursor_start();
        assert_eq!(c.backspace(), None);
        c.right();
        assert_eq!(c.delete(), Some('\n'));
        assert_eq!(c.backspace(), Some('a'));
        assert_eq!(c.position(), (0, 0));
        assert_eq!(c.delete(), Some('b'));
        assert_eq!(c.delete(), None);
    }
    assert_eq!(b.text(), "");
}

#[test]
fn characters_are_not_bytes() {
    let mut b = Buffer::new("però 🦀");
    let mut c = b.cursor_end();
    assert_eq!(c.position(), (0, 6));
    assert_eq!(c.backspace(), Some('🦀'));
    assert_eq!(c.backspace(), Some(' '));
    assert_eq!(c.backspace(), Some('ò'));
    c.insert("ò!");
    assert_eq!(c.position(), (0, 5));
    assert_eq!(b.text(), "però!");
}

#[test]
fn undo_takes_back_one_edit_at_a_time() {
    let mut b = Buffer::new("abc");
    {
        let mut c = b.cursor_end();
        c.insert("de");
        c.backspace();
        c.left();
        c.delete();
    }
    assert_eq!(b.text(), "abc");
    assert!(b.undo());
    assert_eq!(b.text(), "abcd");
    assert!(b.undo());
    assert_eq!(b.text(), "abcde");
    b.cursor_start().insert("X");
    assert!(b.undo() && b.undo());
    assert_eq!(b.text(), "abc");
    assert!(!b.undo());
}

#[test]
fn edits_that_change_nothing_are_not_undone() {
    let mut b = Buffer::new("a");
    b.cursor_end().insert("b");
    b.cursor_end().insert("");
    b.cursor_end().delete();
    b.cursor_start().backspace();
    assert!(b.undo());
    assert_eq!(b.text(), "a");
    assert!(!b.undo());
}
