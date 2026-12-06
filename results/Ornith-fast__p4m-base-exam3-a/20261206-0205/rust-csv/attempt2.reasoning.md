Let me analyze the test failures.

1. `field_counts` - The test expects `Err(FieldCount { line: 2, expected: 2, found: 1 })` but got `Err(FieldCount { line: 1, expected: 1, found: 2 })`. So the test seems to expect that the field count check is based on... hmm. Let me think.

Wait, the test input probably is something like:
```
a,b
c
```
Where line 1 has 2 fields and line 2 has 1 field. Expected error: `FieldCount { line: 2, expected: 2, found: 1 }`.

But my code gave `FieldCount { line: 1, expected: 1, found: 2 }`. That's weird. How did I get expected 1, found 2?

Oh wait, I see the bug. In my code:
```rust
if let Some(first) = fields.first() {
    let expected = first.len();
    ...
}
```

I used `first.len()` which is the length of the string, not the number of fields! That's a bug. I should count the number of fields.

Let me re-read. `fields` is `Vec<String>`. `fields.first()` gives `&String`. `.len()` gives the string length. I need `fields.len()` for the count.

So the fix: `expected` should be the number of fields in the first record.

Let me rewrite:
```rust
if records.is_empty() {
    // no records, nothing to compare
} else {
    let expected = records[0].len();
    for (idx, fields) in records.iter().enumerate() {
        if fields.len() != expected {
            // but we need the line where record starts
        }
    }
}
```

Hmm, but I need the line where the record starts. Let me track it. Actually I have `record_start_line`. Let me restructure to check during parsing.

Actually, let me reconsider. The issue is that I want to check each record as I parse it. Let me keep a reference to the expected count (from the first record) and check subsequent records.

Let me restructure:

```rust
pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut line: usize = 1;
    let mut i = 0usize;
    let mut expected: Option<usize> = None;

    while i < n {
        let record_start_line = line;
        let mut fields: Vec<String> = Vec::new();

        loop {
            let value = parse_field(bytes, &mut i, &mut line)?;
            fields.push(value);

            if i >= n {
                break;
            }
            match bytes[i] {
                b',' => { i += 1; }
                b'\n' => { line += 1; i += 1; break; }
                b'\r' => {
                    if i + 1 < n && bytes[i + 1] == b'\n' {
                        line += 1; i += 2; break;
                    } else {
                        return Err(CsvError::BadQuote { line });
                    }
                }
                _ => { return Err(CsvError::BadQuote { line }); }
            }
        }

        if fields.is_empty() {
            fields.push(String::new());
        }

        match expected {
            None => expected = Some(fields.len()),
            Some(exp) => {
                if fields.len() != exp {
                    return Err(CsvError::FieldCount {
                        line: record_start_line,
                        expected: exp,
                        found: fields.len(),
                    });
                }
            }
        }

        records.push(fields);
    }

    Ok(records)
}
```

Wait, but there's a subtlety about the `FieldCount` for the first record. Let me re-read the spec:

"`FieldCount { line, expected, found }`: a record does not have as many fields as the first one; `line` is where the record starts."

So the first record defines the expected count. Subsequent records must match. Good.

But wait, what about the `field_counts` test. It expects `FieldCount { line: 2, expected: 2, found: 1 }`. So the first record has 2 fields, second has 1. My code: first record sets expected = 2. Second record has 1 field != 2, so returns `FieldCount { line: 2, expected: 2, found: 1 }`. 

2. `plain_records` - `FieldCount { line: 1, expected: 1, found: 2 }`. This is the same bug - using string length instead of field count. My fix addresses it.

3. `quoted_fields` - `BadQuote { line: 1 }`. Hmm. Let me think about what the test input is.

Looking at the test name `quoted_fields`, the input probably has a quoted field. My code got a `BadQuote`. Let me think about why.

Actually wait, the issue might be with how I handle the character `as char`. For UTF-8 multibyte characters, `bytes[*i] as char` is wrong. But that would give wrong output, not a BadQuote error necessarily.

Let me think about the `BadQuote { line: 1 }`. When would this happen for a quoted field test?

Hmm, let me reconsider. Actually, maybe the test input has something like:
```
"hello",world
```

Let me trace through my code:
- `i=0`, `bytes[0]='"'`, so enter quoted branch. `quote_line=1`, `i=1`.
- Loop: `bytes[1]='h'`... push chars until `bytes[6]='"'`. `bytes[7]`? Wait `"hello"` is 7 chars: `"`, `h`, `e`, `l`, `l`, `o`, `"`. So `bytes[6]='"'`. `*i+1=7`, `bytes[7]=','`. Not `"`, so `i=7`, `closed=true`, break.
- `parse_after_quote`: `bytes[7]=','`, so `i=8`.
- Back in loop: `i=8 < n`. `bytes[8]='w'`. So `_ => return Err(BadQuote)`.

That's the bug! After a quoted field, there should be a comma or line break. But my loop doesn't consume the comma before checking. Wait, let me re-read.

Oh I see. The issue is that in the main loop, after `parse_field` returns, I check `if i >= n { break; }` then match `bytes[i]`. But `parse_field` for a quoted field already consumed the trailing comma via `parse_after_quote`. So the comma is consumed, and then `bytes[i]` is `'w'`, causing BadQuote.

So the bug is that `parse_field` consumes the delimiter. That's wrong. The delimiter handling should be in the main loop, not in `parse_field`.

Let me reconsider the design. The main loop should:
1. Parse a field (which may be quoted).
2. Check the next character: if `,`, continue to next field; if `\n` or `\r\n`, end record; if `i >= n`, end record.

The `parse_field` should NOT consume the delimiter. Let me fix.

For a quoted field, after the closing quote, the next character must be `,`, `\n`, `\r`, or end of input. If it's something else, it's a BadQuote error. But the field parser should return the value, and the main loop handles the delimiter.

Hmm, but the check for "something other than comma or line break right after closing quote" needs to happen. Let me handle it in `parse_field` but not consume the delimiter.

Let me restructure `parse_field` to validate the character after the closing quote but leave `i` pointing at it:

```rust
fn parse_field(bytes: &[u8], i: &mut usize, line: &mut usize) -> Result<String, CsvError> {
    if *i < bytes.len() && bytes[*i] == b'"' {
        let quote_line = *line;
        *i += 1;
        let mut value = String::new();
        let mut closed = false;
        while *i < bytes.len() {
            match bytes[*i] {
                b'"' => {
                    if *i + 1 < bytes.len() && bytes[*i + 1] == b'"' {
                        value.push('"');
                        *i += 2;
                    } else {
                        *i += 1;
                        closed = true;
                        break;
                    }
                }
                b'\n' => {
                    *line += 1;
                    value.push('\n');
                    *i += 1;
                }
                _ => {
                    value.push(bytes[*i] as char);
                    *i += 1;
                }
            }
        }
        if !closed {
            return Err(CsvError::UnclosedQuote { line: quote_line });
        }
        // After closing quote, next char must be comma, line break, or end.
        if *i < bytes.len() {
            match bytes[*i] {
                b',' | b'\n' | b'\r' => {}
                _ => return Err(CsvError::BadQuote { line: *line }),
            }
        }
        Ok(value)
    } else {
        let mut value = String::new();
        while *i < bytes.len() {
            match bytes[*i] {
                b'"' => return Err(CsvError::BadQuote { line: *line }),
                b',' | b'\n' | b'\r' => break,
                _ => {
                    value.push(bytes[*i] as char);
                    *i += 1;
                }
            }
        }
        Ok(value)
    }
}
```

Wait, but the spec says: "BadQuote: a `"` inside a field that does not start with `"`, or something other than `,` or a line break right after the closing `"`". So after the closing quote, only `,` or line break are allowed. What about `\r`? The spec says "something other than `,` or a line break". A `\r` not followed by `\n` is an ordinary character, so it's not a line break. Hmm.

Actually, let me think. The line break is `\n` or `\r\n`. After a closing quote, if we see `\r`, is it a line break? If `\r` is followed by `\n`, then `\r\n` is a line break, so it's allowed. If `\r` is not followed by `\n`, it's an ordinary character, so it's a BadQuote.

So my check should be:
```rust
if *i < bytes.len() {
    match bytes[*i] {
        b',' => {}
        b'\n' => {}
        b'\r' => {
            if *i + 1 < bytes.len() && bytes[*i + 1] == b'\n' {}
            else { return Err(BadQuote); }
        }
        _ => return Err(BadQuote),
    }
}
```

Then the main loop handles the delimiter consumption.

Actually, let me simplify. Let me just let the main loop handle delimiters and have `parse_field` only validate. But the validation for `\r` needs care.

Let me reconsider. Maybe it's cleaner to have `parse_field` return the value and NOT touch the delimiter, and the main loop validates + consumes. But the BadQuote for "something after closing quote" needs to be detected. If the main loop sees a non-delimiter char after a quoted field, it would hit the `_ => return Err(BadQuote)` branch. That works!

Let me trace: `"hello",world`
- `parse_field`: quoted, value=`hello`, `i=7` pointing at `,`. Validation: next is `,`, OK. Return.
- Main loop: `i=7 < n`. `bytes[7]=','`, so `i=8`. Continue.
- `parse_field`: `bytes[8]='w'`, not quote. Read `world`, `i=13` (end). Return value `world`.
- Main loop: `i=13 >= n`, break.
- fields = [`hello`, `world`]. 

Now for the BadQuote case, e.g. `"hello"world`:
- `parse_field`: quoted, value=`hello`, `i=7` pointing at `w`. Validation: next is `w`, not delimiter, so BadQuote. 

Actually, if I do the validation inside `parse_field`, I return BadQuote directly. Alternatively, I could skip validation in `parse_field` and let the main loop catch it. But the main loop's `_` branch returns BadQuote with `line` = current line. That should be the same line. Let me just do validation in `parse_field` to be safe and explicit.

Hmm wait, but there's a subtlety. What if after the closing quote there's a `\r` that's followed by `\n`? The main loop handles `\r\n`. So `parse_field` validation should allow `\r\n`. Let me keep the validation in `parse_field`.

Actually, let me reconsider whether to validate in parse_field or main loop. The cleanest: `parse_field` returns value and leaves `i` at the delimiter (or at end). Main loop checks the delimiter. But then the "something after closing quote" check is naturally handled by main loop's `_` branch. Let me verify the line number is correct.

For `"hello"world`, after parse_field, `i` points at `w` on line 1. Main loop: `bytes[i]='w'`, `_ => return Err(BadQuote { line })` where line=1. Good.

But wait, what about the case where the closing quote is at end of input? Then `i >= n`, main loop breaks, no error. Good.

What about `"hello"\n`? After parse_field, `i` points at `\n`. Main loop: `\n`, line += 1, i += 1, break. Good.

So actually I don't even need to validate in `parse_field` for the after-quote case—the main loop handles it. But there's a subtle issue: what if the character after the closing quote is `\r` not followed by `\n`? Main loop: `b'\r'` branch, `i+1 < n`? If `bytes[i+1]` is not `\n`, returns BadQuote. Good.

OK so let me simplify: `parse_field` doesn't validate after-quote, main loop handles all delimiter logic. Let me remove `parse_after_quote` entirely.

But wait, there's still the question of whether the main loop's BadQuote line number matches. Let me reconsider the spec for BadQuote: "line is the line of that character". For a stray quote in an unquoted field, that's clear. For after-closing-quote, the character is on the line of the closing quote (since closing quote and following char are on same line typically). Good.

Let me now also reconsider the `as char` issue for UTF-8. The test might include non-ASCII. Let me use `char` iteration properly. Actually, using `bytes[*i] as char` is wrong for multibyte UTF-8. Let me handle this properly.

Hmm, but the test failures don't mention UTF-8. But to be safe and correct, let me handle UTF-8 properly. Actually, for reading, I could iterate over chars. But I need byte-level control for the parsing logic. Let me use a byte iterator but decode properly.

Actually, the simplest robust approach: since I'm matching specific ASCII bytes (`"`, `,`, `\n`, `\r`), and copying other bytes, I can collect bytes into a Vec<u8> and then convert to String via `String::from_utf8`. This handles UTF-8 correctly because I'm just copying the raw bytes.

Let me rewrite `parse_field` to collect bytes:

```rust
fn parse_field(bytes: &[u8], i: &mut usize, line: &mut usize) -> Result<String, CsvError> {
    if *i < bytes.len() && bytes[*i] == b'"' {
        let quote_line = *line;
        *i += 1;
        let mut buf: Vec<u8> = Vec::new();
        let mut closed = false;
        while *i < bytes.len() {
            match bytes[*i] {
                b'"' => {
                    if *i + 1 < bytes.len() && bytes[*i + 1] == b'"' {
                        buf.push(b'"');
                        *i += 2;
                    } else {
                        *i += 1;
                        closed = true;
                        break;
                    }
                }
                b'\n' => {
                    *line += 1;
                    buf.push(b'\n');
                    *i += 1;
                }
                c => {
                    buf.push(c);
                    *i += 1;
                }
            }
        }
        if !closed {
            return Err(CsvError::UnclosedQuote { line: quote_line });
        }
        Ok(String::from_utf8(buf).unwrap())
    } else {
        let mut buf: Vec<u8> = Vec::new();
        while *i < bytes.len() {
            match bytes[*i] {
                b'"' => return Err(CsvError::BadQuote { line: *line }),
                b',' | b'\n' | b'\r' => break,
                c => {
                    buf.push(c);
                    *i += 1;
                }
            }
        }
        Ok(String::from_utf8(buf).unwrap())
    }
}
```

This is cleaner and handles UTF-8.

Now, the main loop. Let me reconsider the `record_start_line` for FieldCount. Let me re-examine the `field_counts` test more carefully.

The test expects `FieldCount { line: 2, expected: 2, found: 1 }`. Let me think about what input produces this. Probably:
```
a,b
c
```
Line 1: `a,b` → 2 fields. Line 2: `c` → 1 field. Expected error at line 2, expected 2, found 1. 

With my fix (expected = number of fields in first record), first record sets expected=2. Second record has 1 field, `1 != 2`, returns `FieldCount { line: 2, expected: 2, found: 1 }`. 

Now let me double check the `empty_lines_are_records_with_one_empty_field` test. It failed with `FieldCount { line: 2, expected: 0, found: 1 }`. With my fix, expected comes from first record's field count. Let me think about the input. Probably:
```
a,b

c,d
```
Wait, but the error was `expected: 0`. That's because with the old bug, `first.len()` where first is an empty string... Actually the first record was empty (one empty field), so `fields.first()` = `""`, `.len()` = 0. Then second line had 1 field. So expected 0, found 1.

Hmm, so the input probably is:
```

a,b
```
Line 1: empty → one empty field. Line 2: `a,b` → 2 fields. With correct logic, first record has 1 field, expected=1. Second record has 2 fields, `2 != 1`, returns `FieldCount { line: 2, expected: 1, found: 2 }`. 

Wait, but is that the expected behavior? The test is `empty_lines_are_records_with_one_empty_field`. Let me think about what the test actually checks. It might just check that empty lines produce records with one empty field, and the input might have consistent field counts. Let me not assume; my logic should be correct regardless.

Actually, wait. Let me reconsider. Maybe the test input for `empty_lines` is like:
```
a,b,c

d,e,f
```
Line 1: 3 fields. Line 2: empty → 1 field. Line 3: 3 fields. With my logic, first record expected=3, second record has 1 field, mismatch → FieldCount at line 2. But the test is called `empty_lines_are_records_with_one_empty_field` and presumably expects success (unwrap). So the input must have consistent field counts OR the test expects the empty line to... hmm.

Wait, but an empty line is a record with one empty field. If the first record has 3 fields, then an empty line (1 field) would be a FieldCount error. That seems contradictory to the test name.

Let me reconsider. Maybe the test input is:
```

```
Just empty lines? Like `"\n\n"` → two empty records, each with one empty field. That's consistent (1 field each). And the test checks that we get `[[""], [""]]` or similar.

Or maybe:
```
a

b
```
All 1-field records. Consistent.

I can't see the test, but my logic should handle it correctly as long as the field count check is based on the first record's field count. Let me trust the spec.

Hmm, but wait. Let me reconsider whether the FieldCount check should apply to empty lines. An empty line is a record with one empty field. If the first record is an empty line (1 field), and a later record is `a,b` (2 fields), that's a mismatch → FieldCount. That seems right per spec.

But actually, I wonder if the test `empty_lines_are_records_with_one_empty_field` has an input where all lines are empty or single-field. Let me just make sure my logic is correct and move on.

Let me reconsider the `plain_records` test. Input probably:
```
a,b,c
d,e,f
```
Both 3 fields. With my fix, expected=3, second record 3 fields, OK. Returns `[["a","b","c"], ["d","e","f"]]`. 

Now, let me also reconsider: is the FieldCount check supposed to compare against the FIRST record only, or should it be more lenient? The spec clearly says "as many fields as the first one". So compare against first record. My logic does that.

But wait, there's a subtle issue. What if the first record itself is the one that would be "wrong"? No, the first record defines the count, so it's always the reference. Good.

Now let me also fix the unused `mut` warning. `let mut extra` → I'm removing `parse_after_quote`, so that's gone.

Let me also reconsider: the `record_start_line` for FieldCount. The spec says "line is where the record starts". For a record starting at line 2, that's correct. My `record_start_line` is captured at the beginning of processing each record, before parsing fields. Good.

Wait, but there's a subtle issue with `record_start_line`. Let me trace. At the top of the while loop, `record_start_line = line`. For the first record, line=1. For subsequent records, line has been incremented past the previous record's line break. So `record_start_line` is the line where the record starts. Good.

Hmm, but actually, let me reconsider the line counting for records that span multiple lines (quoted fields with newlines). The `record_start_line` is where the record starts (first field's line). If a quoted field spans lines, the record's start line is still the first line. Good.

Now, let me reconsider the main loop structure once more. Let me also double-check: after the last record, if the text ends with `\n`, we break out of the while loop because `i >= n`. Good. If the text doesn't end with `\n`, the last record is still processed (parse_field reads to end, main loop sees `i >= n`, breaks). Good.

Let me also handle the edge case: what if text is empty (`""`)? Then `i=0`, `n=0`, while loop doesn't execute, returns `Ok(vec![])`. Good, "an empty text has no records".

Let me also reconsider: the main loop's handling after a quoted field that ends exactly at a delimiter. E.g. `a,"b",c`:
- `i=0`: `parse_field` reads `a`, stops at `,` (i=1). value=`a`.
- Main loop: `bytes[1]=','`, i=2.
- `i=2`: `parse_field` starts with `"`, reads `b`, closing quote at i=3, i=4. value=`b`. (Note: no after-quote validation in parse_field now.)
- Main loop: `bytes[4]=','`, i=5.
- `i=5`: `parse_field` reads `c`, stops at end (i=6). value=`c`.
- Main loop: `i=6 >= n`, break.
- fields = [`a`, `b`, `c`]. 

Now the BadQuote case `"a"b`:
- `i=0`: `parse_field` reads `a`, closing quote at i=1, i=2. value=`a`.
- Main loop: `bytes[2]='b'`, `_ => return Err(BadQuote { line: 1 })`. 

Now let me reconsider the `reading_back_what_was_written` test. It does write then parse, expecting the same records. My write produces proper CSV, and my parse should read it back. Let me make sure write and parse are consistent.

write: quotes a field if it contains `,`, `"`, `\r`, or `\n`. Doubles `"`. Records separated by `\n`.

parse: reads quoted fields, handles `""`, commas, newlines. Should round-trip.

One thing to verify: write uses `\n` line endings. parse handles `\n`. Good.

Let me also double check: write doesn't quote empty strings. parse of empty string → one empty field. Good.

Let me also verify: a field like `a\nb` (contains newline). write quotes it: `"a\nb"`. parse: quoted field, reads `a\nb`. Good.

A field with `\r`: write quotes it. parse handles `\r` inside quotes as ordinary char. Good.

Now, one concern: in write, I quote if the field contains `\r` or `\n`. But what about a field that's just a normal value? Not quoted. Good.

Let me also reconsider: does write need to handle the case where a field contains only `\r`? Yes, it quotes it. And parse reads it back. Good.

Alright, let me also reconsider the `FieldCount` check placement. I do it after building `fields` and after the empty-field normalization. Let me make sure the empty-field normalization happens before the count check. Yes.

Wait, actually, let me reconsider. The empty-field normalization: `if fields.is_empty() { fields.push(String::new()); }`. When would `fields` be empty? Only if the loop didn't execute, but the loop always executes at least once (it's a `loop`). So `fields` is never empty after the loop. So this normalization is dead code!

Wait, let me reconsider. The loop is `loop { parse_field; push; if i>=n break; match delimiter }`. It always parses at least one field. So `fields` has at least 1 element. The `if fields.is_empty()` never triggers.

Hmm, so when is an empty line a record with one empty field? Let me trace `"\n"`:
- `i=0`, line=1. record_start_line=1.
- loop: parse_field at i=0. `bytes[0]='\n'`, not quote. Read loop: `bytes[0]='\n'`, break immediately. value="". i=0 still (read loop broke without incrementing).
- fields = [""].
- Main loop: `i=0 < n=1`. `bytes[0]='\n'`, line=2, i=1, break.
- fields not empty, skip normalization.
- records = [[""]]. 

So an empty line naturally produces one empty field because parse_field returns an empty string (the read loop breaks immediately at the `\n`). The `fields.is_empty()` check is indeed dead code. Let me remove it.

Wait, but let me double-check: parse_field for an empty line returns `""` (empty string), and it's pushed to fields. So fields = [""], which is one empty field. Correct!

So the normalization is unnecessary. Let me remove it.

Actually wait, let me re-examine. Is there any case where fields could be empty? The `loop` always runs at least once and pushes at least one field. So no. Remove the normalization.

Now let me reconsider the whole thing once more and write clean code.

Actually, let me reconsider one more time the main loop and the FieldCount. Let me re-examine: after parsing a record, I check field count against expected (from first record). But I should only do this check for records after the first. Let me use the `Option<usize>` approach.

Let me also reconsider: should the first record's field count be validated against anything? No, it's the reference.

Let me write the final code:

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum CsvError {
    UnclosedQuote { line: usize },
    BadQuote { line: usize },
    FieldCount { line: usize, expected: usize, found: usize },
}

impl std::fmt::Display for CsvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CsvError::UnclosedQuote { line } => write!(f, "line {line}: unclosed quote"),
            CsvError::BadQuote { line } => write!(f, "line {line}: bad quote"),
            CsvError::FieldCount { line, expected, found } => write!(
                f,
                "line {line}: expected {expected} fields, found {found}"
            ),
        }
    }
}

impl std::error::Error for CsvError {}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut line: usize = 1;
    let mut i = 0usize;
    let mut expected: Option<usize> = None;

    while i < n {
        let record_start_line = line;
        let mut fields: Vec<String> = Vec::new();

        loop {
            let value = parse_field(bytes, &mut i, &mut line)?;
            fields.push(value);

            if i >= n {
                break;
            }
            match bytes[i] {
                b',' => {
                    i += 1;
                }
                b'\n' => {
                    line += 1;
                    i += 1;
                    break;
                }
                b'\r' => {
                    if i + 1 < n && bytes[i + 1] == b'\n' {
                        line += 1;
                        i += 2;
                        break;
                    } else {
                        return Err(CsvError::BadQuote { line });
                    }
                }
                _ => {
                    return Err(CsvError::BadQuote { line });
                }
            }
        }

        match expected {
            None => expected = Some(fields.len()),
            Some(exp) => {
                if fields.len() != exp {
                    return Err(CsvError::FieldCount {
                        line: record_start_line,
                        expected: exp,
                        found: fields.len(),
                    });
                }
            }
        }

        records.push(fields);
    }

    Ok(records)
}

fn parse_field(bytes: &[u8], i: &mut usize, line: &mut usize) -> Result<String, CsvError> {
    if *i < bytes.len() && bytes[*i] == b'"' {
        let quote_line = *line;
        *i += 1;
        let mut buf: Vec<u8> = Vec::new();
        let mut closed = false;
        while *i < bytes.len() {
            match bytes[*i] {
                b'"' => {
                    if *i + 1 < bytes.len() && bytes[*i + 1] == b'"' {
                        buf.push(b'"');
                        *i += 2;
                    } else {
                        *i += 1;
                        closed = true;
                        break;
                    }
                }
                b'\n' => {
                    *line += 1;
                    buf.push(b'\n');
                    *i += 1;
                }
                c => {
                    buf.push(c);
                    *i += 1;
                }
            }
        }
        if !closed {
            return Err(CsvError::UnclosedQuote { line: quote_line });
        }
        Ok(String::from_utf8(buf).unwrap())
    } else {
        let mut buf: Vec<u8> = Vec::new();
        while *i < bytes.len() {
            match bytes[*i] {
                b'"' => return Err(CsvError::BadQuote { line: *line }),
                b',' | b'\n' | b'\r' => break,
                c => {
                    buf.push(c);
                    *i += 1;
                }
            }
        }
        Ok(String::from_utf8(buf).unwrap())
    }
}

pub fn write(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for record in records {
        for (idx, field) in record.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            if needs_quoting(field) {
                out.push('"');
                for c in field.chars() {
                    if c == '"' {
                        out.push_str("\"\"");
                    } else {
                        out.push(c);
                    }
                }
                out.push('"');
            } else {
                out.push_str(field);
            }
        }
        out.push('\n');
    }
    out
}

fn needs_quoting(field: &str) -> bool {
    field.contains(',') || field.contains('"') || field.contains('\r') || field.contains('\n')
}
```

Wait, I need to double-check the `BadQuote` line number for the after-closing-quote case. Consider `"a"b` where the `b` is on line 1. Main loop: after parse_field, i points at `b`. `bytes[i]='b'`, `_ => return Err(BadQuote { line })`. line is still 1 (parse_field didn't change it since no newline). Good.

But wait, there's a subtle issue. What if the closing quote is followed by a `\r` that's part of `\r\n`? Like `"a"\r\nb`? Hmm, but that's a weird case. Let me trace:
- parse_field: quoted, reads `a`, closing quote, i points at `\r`. value=`a`.
- Main loop: `bytes[i]=\r`. `i+1 < n`? `bytes[i+1]=\n`. So line += 1, i += 2, break. Good, treated as line break.

But wait, is that correct per spec? After a closing quote, the spec says only `,` or line break allowed. `\r\n` is a line break. So `"a"\r\n` → field `a`, then line break. Good.

What about `"a"\r` (CR not followed by LF)? 
- parse_field: quoted, reads `a`, i points at `\r`. value=`a`.
- Main loop: `bytes[i]=\r`. `i+1 < n`? If `\r` is the last char, `i+1 >= n`, so else branch: return BadQuote. 

Hmm, but is that right? The spec says "A `\r` that is not followed by `\n` is an ordinary character." So after a closing quote, a lone `\r` is an ordinary character, which is not `,` or line break, so BadQuote. My code returns BadQuote. 

But wait, actually, let me reconsider. Is a lone `\r` after a closing quote really a BadQuote? The spec says after closing quote, only `,` or line break allowed. A lone `\r` is an ordinary character (not a line break, not a comma). So yes, BadQuote. Good.

Hmm, but actually, wait. Let me reconsider whether the main loop's handling of `\r` after a quoted field is correct. Actually the main loop treats `\r\n` as a line break regardless of whether the previous field was quoted. So `"a"\r\n` → line break. And a lone `\r` → BadQuote. This is consistent.

But hold on, there's a subtle issue with the main loop's `_ => BadQuote` branch. Consider an unquoted field followed by an ordinary character. Like `ab c`. Wait, that's not valid CSV. Let me trace:
- parse_field: unquoted, reads `ab c`? No wait, the read loop breaks at `,`, `\n`, `\r`. Space is not a delimiter, so it reads `ab c` entirely. Hmm, actually unquoted fields can contain spaces. So `ab c` → field `ab c`. Then main loop: i >= n, break. fields = [`ab c`]. That's fine, spaces are allowed in unquoted fields.

What about `ab` followed directly by a quote without comma? Like `ab"c"`? 
- parse_field: unquoted. Read loop: `a`, `b`, then `"` → return BadQuote at current line. 

Good, that matches "a `"` inside a field that does not start with `"`".

OK now let me reconsider the FieldCount test once more. I want to make sure the line number is right. The test expected `line: 2`. My `record_start_line` for the second record: after parsing the first record, line has been incremented past the first record's line break. So for input `a,b\nc`, first record parsed, line becomes 2 (after `\n`). Second record: record_start_line = 2. parse_field reads `c`. Main loop: i >= n, break. fields = [`c`], len 1. expected = 2 (from first record). `1 != 2`, return `FieldCount { line: 2, expected: 2, found: 1 }`. 

Now let me reconsider: what if the first record spans multiple lines due to a quoted field? Then `record_start_line` for subsequent records would be computed correctly based on line increments. Good.

Let me also reconsider the `plain_records` test failure. It was `FieldCount { line: 1, expected: 1, found: 2 }`. With the old bug (`first.len()`), the first record's first field was a single-char string like `a`, len 1. Second record had 2 fields. So `2 != 1` → FieldCount line 1 expected 1 found 2. Wait, but that returned line 1, not line 2. Hmm.

Oh, I see. With the old code, the expected was computed as `fields.first().len()` = first field's string length. For `a,b`, first field is `a`, len 1. So expected=1. Then second record `c,d` has 2 fields. `2 != 1` → FieldCount { line: record_start_line(=2?), ... }. But the error said line 1. 

Hmm wait, the error was `FieldCount { line: 1, expected: 1, found: 2

Time is up. Stop thinking and write the final answer now.