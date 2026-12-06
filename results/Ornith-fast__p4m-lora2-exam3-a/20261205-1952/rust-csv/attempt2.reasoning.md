The borrow checker is complaining because I'm using a closure `push_field` that borrows `field`, `field_empty`, and `have_field`, and then trying to use those variables after the closure is called. This is a classic Rust borrow checker issue with closures capturing mutable references.

The cleanest fix is to not use a closure. Instead, I'll inline the field-pushing logic or refactor to avoid the closure capturing these mutable variables.

Let me rewrite the parser without the closure. I'll create a helper function that takes the necessary parameters, or I'll just inline the logic.

Actually, the simplest approach is to make `push_field` a regular function that takes references, but that gets complicated with the mutable state. Let me just inline the logic.

Let me rewrite the whole thing more cleanly. I'll process character by character but avoid the closure.

Let me think about the structure. I'll use a state machine approach.

Actually, let me just remove the closure and inline the field pushing. The field pushing logic is:
```rust
let s = String::from_utf8(field.clone()).expect("invalid utf-8 in csv field");
field.clear();
field_empty = true;
record.push(s);
have_field = true;
```

I'll create a helper function instead:

```rust
fn push_field(record: &mut Vec<String>, field: &mut Vec<u8>, field_empty: &mut bool, have_field: &mut bool) {
    let s = String::from_utf8(std::mem::take(field)).expect("invalid utf-8 in csv field");
    *field_empty = true;
    record.push(s);
    *have_field = true;
}
```

Wait, but I need to be careful. Let me use `std::mem::take` to avoid the clone.

Let me rewrite the entire parse function without closures.

Actually, let me reconsider the whole approach. The character-by-character loop with all the `continue` statements is complex. Let me write it more carefully.

Let me think about a cleaner design. I'll iterate over bytes with an index `i`. I'll maintain:
- `records`: accumulated records
- `record`: current record
- `field`: current field bytes
- `in_quotes`: whether we're in a quoted field
- `field_start_line`: line where current quoted field started
- `record_start_line`: line where current record started
- `line`: current line number
- `field_empty`: whether current field is empty (to detect leading quote)
- `have_field`: whether current record has at least one field
- `expected`: expected field count from first record

Let me write a helper function for pushing a field:

```rust
fn push_field(
    record: &mut Vec<String>,
    field: &mut Vec<u8>,
    field_empty: &mut bool,
    have_field: &mut bool,
) {
    let s = String::from_utf8(std::mem::take(field)).expect("invalid utf-8 in csv field");
    record.push(s);
    *field_empty = true;
    *have_field = true;
}
```

Then in the main loop, I call `push_field(&mut record, &mut field, &mut field_empty, &mut have_field)`.

This avoids the closure borrow issues.

Let me rewrite the whole thing:

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum CsvError {
    UnclosedQuote { line: usize },
    BadQuote { line: usize },
    FieldCount { line: usize, expected: usize, found: usize },
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::UnclosedQuote { line } => write!(f, "line {line}: unclosed quote"),
            CsvError::BadQuote { line } => write!(f, "line {line}: bad quote"),
            CsvError::FieldCount { line, expected, found } => {
                write!(f, "line {line}: expected {expected} fields, found {found}")
            }
        }
    }
}

impl Error for CsvError {}

fn push_field(
    record: &mut Vec<String>,
    field: &mut Vec<u8>,
    field_empty: &mut bool,
    have_field: &mut bool,
) {
    let s = String::from_utf8(std::mem::take(field)).expect("invalid utf-8 in csv field");
    record.push(s);
    *field_empty = true;
    *have_field = true;
}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let b = text.as_bytes();
    let n = b.len();

    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field: Vec<u8> = Vec::new();
    let mut in_quotes = false;
    let mut field_start_line = 1usize;
    let mut record_start_line = 1usize;
    let mut line = 1usize;
    let mut field_empty = true;
    let mut have_field = false;
    let mut expected: Option<usize> = None;

    let mut i = 0;
    while i < n {
        let c = b[i];
        if in_quotes {
            match c {
                b'"' => {
                    if i + 1 < n {
                        match b[i + 1] {
                            b'"' => {
                                field.push(b'"');
                                i += 2;
                                continue;
                            }
                            b',' | b'\n' | b'\r' => {
                                in_quotes = false;
                                field_empty = false;
                                i += 1;
                                continue;
                            }
                            _ => return Err(CsvError::BadQuote { line }),
                        }
                    } else {
                        in_quotes = false;
                        field_empty = false;
                        i += 1;
                        continue;
                    }
                }
                b'\n' => {
                    field.push(b'\n');
                    line += 1;
                    i += 1;
                    continue;
                }
                b'\r' => {
                    if i + 1 < n && b[i + 1] == b'\n' {
                        field.push(b'\r');
                        field.push(b'\n');
                        line += 1;
                        i += 2;
                        continue;
                    } else {
                        field.push(b'\r');
                        i += 1;
                        continue;
                    }
                }
                _ => {
                    field.push(c);
                    field_empty = false;
                    i += 1;
                    continue;
                }
            }
        }

        match c {
            b',' => {
                push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
                i += 1;
            }
            b'"' => {
                if field_empty {
                    in_quotes = true;
                    field_start_line = line;
                    field_empty = false;
                    i += 1;
                } else {
                    return Err(CsvError::BadQuote { line });
                }
            }
            b'\n' => {
                push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
                records.push(std::mem::take(&mut record));
                if let Some(exp) = expected {
                    if record.len() != exp {
                        return Err(CsvError::FieldCount {
                            line: record_start_line,
                            expected: exp,
                            found: record.len(),
                        });
                    }
                }
                field_empty = true;
                have_field = false;
                line += 1;
                record_start_line = line;
                i += 1;
            }
            b'\r' => {
                if i + 1 < n && b[i + 1] == b'\n' {
                    push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
                    records.push(std::mem::take(&mut record));
                    if let Some(exp) = expected {
                        if record.len() != exp {
                            return Err(CsvError::FieldCount {
                                line: record_start_line,
                                expected: exp,
                                found: record.len(),
                            });
                        }
                    }
                    field_empty = true;
                    have_field = false;
                    line += 1;
                    record_start_line = line;
                    i += 2;
                } else {
                    field.push(b'\r');
                    field_empty = false;
                    i += 1;
                }
            }
            _ => {
                field.push(c);
                field_empty = false;
                i += 1;
            }
        }
    }

    if in_quotes {
        return Err(CsvError::UnclosedQuote { line: field_start_line });
    }

    if !text.is_empty() && have_field {
        push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
        records.push(std::mem::take(&mut record));
        if let Some(exp) = expected {
            if record.len() != exp {
                return Err(CsvError::FieldCount {
                    line: record_start_line,
                    expected: exp,
                    found: record.len(),
                });
            }
        }
    }

    Ok(records)
}

pub fn write(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for record in records {
        for (idx, field) in record.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let need_quote = field.contains(',')
                || field.contains('"')
                || field.contains('\r')
                || field.contains('\n');
            if need_quote {
                out.push('"');
                for ch in field.chars() {
                    if ch == '"' {
                        out.push_str("\"\"");
                    } else {
                        out.push(ch);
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
```

This should fix the borrow checker issues by using a regular function instead of a closure.

Wait, there's a subtle issue. After `records.push(std::mem::take(&mut record))`, I access `record.len()`. Since `std::mem::take` moves `record` into a new value (empty Vec), the borrow ends, so `record.len()` is fine. Good.

Let me double check the logic once more. Actually, let me reconsider whether there might be an issue with the field count check placement. After `records.push(std::mem::take(&mut record))`, `record` is now empty. Then I check `record.len() != exp`. But `record` is empty now! So `record.len()` is always 0.

Wait, that's a bug. Let me look at my original code again.

In the original:
```rust
b'\n' => {
    push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
    records.push(std::mem::take(&mut record));
    if let Some(exp) = expected {
        if record.len() != exp {
            ...
```

After `std::mem::take(&mut record)`, `record` is empty. So `record.len()` is 0. That's wrong! I need to check the length BEFORE the take, or capture the length.

Let me fix this. I should capture the record length before taking.

```rust
b'\n' => {
    push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
    let len = record.len();
    records.push(std::mem::take(&mut record));
    if let Some(exp) = expected {
        if len != exp {
            return Err(CsvError::FieldCount {
                line: record_start_line,
                expected: exp,
                found: len,
            });
        }
    }
    field_empty = true;
    have_field = false;
    line += 1;
    record_start_line = line;
    i += 1;
}
```

Similarly for the `\r\n` case and the final case.

Let me rewrite with this fix.

Actually wait, let me reconsider. In my first version I had the same bug potentially. Let me re-examine.

Original code:
```rust
b'\n' => {
    push_field();
    records.push(std::mem::take(&mut record));
    if let Some(exp) = expected {
        if record.len() != exp {
```

Yes, this is buggy. After `std::mem::take`, `record` is empty. So I need to capture the length first.

Let me fix all three places.

Let me rewrite:

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum CsvError {
    UnclosedQuote { line: usize },
    BadQuote { line: usize },
    FieldCount { line: usize, expected: usize, found: usize },
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::UnclosedQuote { line } => write!(f, "line {line}: unclosed quote"),
            CsvError::BadQuote { line } => write!(f, "line {line}: bad quote"),
            CsvError::FieldCount { line, expected, found } => {
                write!(f, "line {line}: expected {expected} fields, found {found}")
            }
        }
    }
}

impl Error for CsvError {}

fn push_field(
    record: &mut Vec<String>,
    field: &mut Vec<u8>,
    field_empty: &mut bool,
    have_field: &mut bool,
) {
    let s = String::from_utf8(std::mem::take(field)).expect("invalid utf-8 in csv field");
    record.push(s);
    *field_empty = true;
    *have_field = true;
}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let b = text.as_bytes();
    let n = b.len();

    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field: Vec<u8> = Vec::new();
    let mut in_quotes = false;
    let mut field_start_line = 1usize;
    let mut record_start_line = 1usize;
    let mut line = 1usize;
    let mut field_empty = true;
    let mut have_field = false;
    let mut expected: Option<usize> = None;

    let mut i = 0;
    while i < n {
        let c = b[i];
        if in_quotes {
            match c {
                b'"' => {
                    if i + 1 < n {
                        match b[i + 1] {
                            b'"' => {
                                field.push(b'"');
                                i += 2;
                                continue;
                            }
                            b',' | b'\n' | b'\r' => {
                                in_quotes = false;
                                field_empty = false;
                                i += 1;
                                continue;
                            }
                            _ => return Err(CsvError::BadQuote { line }),
                        }
                    } else {
                        in_quotes = false;
                        field_empty = false;
                        i += 1;
                        continue;
                    }
                }
                b'\n' => {
                    field.push(b'\n');
                    line += 1;
                    i += 1;
                    continue;
                }
                b'\r' => {
                    if i + 1 < n && b[i + 1] == b'\n' {
                        field.push(b'\r');
                        field.push(b'\n');
                        line += 1;
                        i += 2;
                        continue;
                    } else {
                        field.push(b'\r');
                        i += 1;
                        continue;
                    }
                }
                _ => {
                    field.push(c);
                    field_empty = false;
                    i += 1;
                    continue;
                }
            }
        }

        match c {
            b',' => {
                push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
                i += 1;
            }
            b'"' => {
                if field_empty {
                    in_quotes = true;
                    field_start_line = line;
                    field_empty = false;
                    i += 1;
                } else {
                    return Err(CsvError::BadQuote { line });
                }
            }
            b'\n' => {
                push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
                let len = record.len();
                records.push(std::mem::take(&mut record));
                if let Some(exp) = expected {
                    if len != exp {
                        return Err(CsvError::FieldCount {
                            line: record_start_line,
                            expected: exp,
                            found: len,
                        });
                    }
                }
                field_empty = true;
                have_field = false;
                line += 1;
                record_start_line = line;
                i += 1;
            }
            b'\r' => {
                if i + 1 < n && b[i + 1] == b'\n' {
                    push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
                    let len = record.len();
                    records.push(std::mem::take(&mut record));
                    if let Some(exp) = expected {
                        if len != exp {
                            return Err(CsvError::FieldCount {
                                line: record_start_line,
                                expected: exp,
                                found: len,
                            });
                        }
                    }
                    field_empty = true;
                    have_field = false;
                    line += 1;
                    record_start_line = line;
                    i += 2;
                } else {
                    field.push(b'\r');
                    field_empty = false;
                    i += 1;
                }
            }
            _ => {
                field.push(c);
                field_empty = false;
                i += 1;
            }
        }
    }

    if in_quotes {
        return Err(CsvError::UnclosedQuote { line: field_start_line });
    }

    if !text.is_empty() && have_field {
        push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
        let len = record.len();
        records.push(std::mem::take(&mut record));
        if let Some(exp) = expected {
            if len != exp {
                return Err(CsvError::FieldCount {
                    line: record_start_line,
                    expected: exp,
                    found: len,
                });
            }
        }
    }

    Ok(records)
}

pub fn write(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for record in records {
        for (idx, field) in record.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let need_quote = field.contains(',')
                || field.contains('"')
                || field.contains('\r')
                || field.contains('\n');
            if need_quote {
                out.push('"');
                for ch in field.chars() {
                    if ch == '"' {
                        out.push_str("\"\"");
                    } else {
                        out.push(ch);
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
```

This should compile now. Let me double-check the borrow issues are resolved:
- `push_field` is now a regular function taking `&mut` references, so no closure capturing.
- The `len` variable captures the length before `std::mem::take`.

Let me trace through some test cases mentally.

Test: empty text `""`:
- `n = 0`, loop doesn't execute.
- `in_quotes` is false.
- `!text.is_empty()` is false, so no push.
- Returns `Ok([])`. ✓

Test: `"a,b,c\n"`:
- i=0: 'a' → field = "a", field_empty = false
- i=1: ',' → push_field: record = ["a"], field_empty = true, have_field = true, i=2
- i=2: 'b' → field = "b", field_empty = false, i=3
- i=3: ',' → push_field: record = ["a","b"], i=4
- i=4: 'c' → field = "c", i=5
- i=5: '\n' → push_field: record = ["a","b","c"], len=3, records=[["a","b","c"]], record emptied, field_empty=true, have_field=false, line=2, record_start_line=2, i=6
- loop ends (n=6)
- in_quotes false
- have_field false, no push
- Returns `Ok([["a","b","c"]])`. ✓

Test: `"a\n\nb\n"`:
- i=0: 'a' → field="a", i=1
- i=1: '\n' → push_field: record=["a"], records=[["a"]], line=2, record_start_line=2, i=2
- i=2: '\n' → push_field: record=[] (empty field), len=0, records=[["a"],[""]], line=3, record_start_line=3, i=3
- i=3: 'b' → field="b", i=4
- i=4: '\n' → push_field: record=["b"], records=[["a"],[""],["b"]], line=4, i=5
- loop ends
- Returns `Ok([["a"],[""],["b"]])`. ✓

Test: unclosed quote `"a\"b\n"`:
- i=0: 'a' → field="a", i=1
- i=1: '"' → field_empty false → BadQuote? Wait, field is "a" so field_empty is false. Hmm.

Wait, let me reconsider. `"a\"b\n"` — the string is `a"b\n`. 
- i=0: 'a' → field="a", field_empty=false, i=1
- i=1: '"' → field_empty is false → BadQuote { line: 1 }

Hmm, but this should be an unclosed quote according to the spec? Let me re-read.

Actually, `"a"b\n` — the field starts with 'a' which is not a quote, so the `"` inside is a bad quote. That's correct behavior. The spec says: `BadQuote`: a `"` inside a field that does not start with `"`. Since the field `a` doesn't start with `"`, the `"` is a bad quote. ✓

Let me test a proper unclosed quote: `"\"abc\n"` — string is `"abc\n`.
- i=0: '"' → field_empty true → in_quotes=true, field_start_line=1, field_empty=false, i=1
- i=1: 'a' → in_quotes, field="a", i=2
- i=2: 'b' → field="ab", i=3
- i=3: 'c' → field="abc", i=4
- i=4: '\n' → in_quotes, field="abc\n", line=2, i=5
- loop ends (n=5)
- in_quotes true → UnclosedQuote { line: 1 }. ✓

Good.

Test: bad quote after closing quote: `"a"b\n"` — string is `a"b\n`.
Already covered above, BadQuote. ✓

Test: `"a""b\n"` — string is `a""b\n`.
- i=0: 'a' → field="a", field_empty=false, i=1
- i=1: '"' → field_empty false → BadQuote { line: 1 }

Hmm, is that right? The field starts with 'a', not '"', so the `"` is a bad quote. Yes, correct.

Test: `""a""\n"` — string is `""a""\n`.
- i=0: '"' → field_empty true → in_quotes=true, field_start_line=1, field_empty=false, i=1
- i=1: '"' → i+1=2 < 6, b[2]='"' → field.push('"'), i=3
- i=3: 'a' → in_quotes, field=`"a`, field_empty=false, i=4
- i=4: '"' → i+1=5 < 6, b[5]='\n' → in_quotes=false, field_empty=false, i=5
- i=5: '\n' → not in_quotes → push_field: record=["\"a"], records=[["\"a"]], line=2, i=6
- Returns `Ok([["\"a"]])`. ✓ (The field is `"a` which is correct: `""` becomes `"`, then `a`.)

Good.

Now let me verify the write function round-trips.

write([["\"a"]]):
- field = `"a`, contains '"' → need_quote = true
- out = `"`, then ch '"' → `""`, ch 'a' → `a`, then `"` → `""a"`
- out = `""a"\n`

parse(`""a"\n`):
Already traced above → `Ok([["\"a"]])`. ✓

Let me also check the FieldCount error. Test: `"a,b\na\n"`:
- record 1: ["a","b"], expected = 2
- record 2: ["a"], len=1 != 2 → FieldCount { line: 2, expected: 2, found: 1 }

record_start_line for record 2: after record 1's `\n`, line becomes 2, record_start_line=2. ✓

Good.

Now, one thing I want to double check: the `expected` is set when? Let me look. Currently `expected` is never set in my code! Let me check... 

Oh no, I see. In my original code, I never set `expected`. Let me look again...

Looking at my code, `expected` is declared as `Option<usize> = None` but never assigned. That's a bug! The first record should set `expected`.

Wait, let me re-read the original code I wrote. Hmm, in the first version I also didn't set expected. Let me check... 

Actually wait, in the first version I wrote:
```rust
if let Some(exp) = expected {
```
But I never set `expected`. So the field count check never triggers. That's a bug I need to fix.

Let me add the logic to set `expected` from the first record. Where should I set it? After pushing the first record's fields, when I detect it's the first record.

Let me add: after `records.push(std::mem::take(&mut record))`, if `expected.is_none()`, set `expected = Some(len)`.

Let me add this in all three places (the `\n` case, the `\r\n` case, and the final case).

Actually, I should set it right after computing `len` and before/after the push. Let me set it after the push:

```rust
b'\n' => {
    push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
    let len = record.len();
    records.push(std::mem::take(&mut record));
    if expected.is_none() {
        expected = Some(len);
    } else if len != expected.unwrap() {
        return Err(CsvError::FieldCount {
            line: record_start_line,
            expected: expected.unwrap(),
            found: len,
        });
    }
    field_empty = true;
    have_field = false;
    line += 1;
    record_start_line = line;
    i += 1;
}
```

Hmm, but wait. There's a subtlety. What if the first record is empty (empty text)? Then expected is never set, which is fine because there are no records.

What about an empty line as the first record? `"a\n\nb\n"` — record 1 is ["a"], expected=1. Record 2 is [""], len=1, matches. Record 3 is ["b"], len=1, matches. Good.

But wait, what about the case where the first line is empty? Like `"\n"`:
- i=0: '\n' → push_field: record=[] (empty field), len=0, records=[[""]], expected=0, line=2, i=1
- loop ends
- Returns `Ok([[""]])`. expected=0.

Then if there were a second record with fields, it would need 0 fields. Hmm, but that's an edge case. Let me think about whether expected=0 makes sense.

Actually, the spec says: "a record does not have as many fields as the first one". If the first record has 0 fields (empty line), then subsequent records must also have 0 fields. That seems consistent with the spec.

But actually, can a record have 0 fields? An empty line produces a record with one empty field `[""]`, which has 1 field, not 0. So len would be 1 for an empty line, not 0.

Wait, let me re-check. For `"\n"`:
- i=0: '\n' → push_field: record=[], len=0

Hmm, so an empty line produces a record with 0 fields? But the spec says "An empty line in the middle (or at the start) is a record with one empty field."

So an empty line should be `[""]` (one empty field), not `[]` (zero fields).

Let me reconsider. When we hit `\n` and the field is empty (field_empty is true, have_field is false), we should still push an empty field to make it `[""]`.

Hmm, but my current code calls `push_field` unconditionally, which pushes an empty field even if field is empty. Let me check.

`push_field` does:
```rust
let s = String::from_utf8(std::mem::take(field)).expect(...);
record.push(s);
```

So even if `field` is empty, it pushes an empty string `""`. So for `"\n"`:
- i=0: '\n' → push_field: field is empty, s="", record=[""], len=1

Wait, so len=1, not 0. Let me re-trace.

`"\n"`:
- i=0: '\n' → push_field(&mut record, &mut field, ...): field is empty (Vec::new()), String::from_utf8(take) = "", record=[""], field_empty=true, have_field=true. Then len=record.len()=1. records=[[""]]. expected=1. line=2, i=1.
- loop ends.
- Returns `Ok([[""]])`. ✓

OK so I miscounted earlier. push_field always pushes at least an empty field. Good. So an empty line → `[""]` with 1 field. 

So expected for `"\n"` as first record would be 1. That's consistent.

But wait, what about the `have_field` logic? Let me reconsider. The `have_field` variable is used to determine whether to push the final field. But since push_field always pushes (even empty), do I even need have_field?

Let me think. The issue is: at EOF, if the text doesn't end with a line break, I need to push the last field. But if the text ends with a line break, the field was already pushed.

Consider `"a"` (no trailing newline):
- i=0: 'a' → field="a", field_empty=false, i=1
- loop ends
- in_quotes false
- have_field false (never set because no comma/newline triggered push)... 

Wait, have_field is only set to true inside push_field. And push_field is only called on comma, newline, or at the end. So for `"a"`, have_field is still false when we reach the end check.

- `!text.is_empty() && have_field` → have_field is false → no push.
- Returns `Ok([])`. ✗ BUG!

So I DO need have_field to detect that there's content at EOF. But have_field is set to true inside push_field, which is called at the end... circular.

Hmm, let me reconsider. The `have_field` flag should track whether the current field has any content (i.e., we've seen at least one character in the current field). Let me reconsider its purpose.

Actually, the purpose of `have_field` is: at EOF, if we've started building a field (seen at least one non-delimiter character), we need to push it. If the text ends right after a delimiter or line break, the field was already pushed and we shouldn't push again.

But my current logic sets `have_field = true` inside push_field, which is wrong. It should be set when we add content to the field, and reset when we start a new field.

Let me reconsider. Let me use `field_empty` to track this. When we add a character to the field, field_empty becomes false. When we push a field, field_empty becomes true.

So at EOF, if `!field_empty`, we need to push the last field.

Let me rewrite using field_empty instead of have_field:

At EOF:
```rust
if !text.is_empty() && !field_empty {
    push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
    ...
}
```

Wait, but push_field sets field_empty=true. So after pushing, field_empty is true. Good.

But actually, let me reconsider the whole have_field thing. Let me think about what states matter:

1. Text ends with content (no trailing newline): e.g., `"a,b,c"`. We need to push the last field.
2. Text ends with newline: e.g., `"a,b,c\n"`. The last field was already pushed on the newline.
3. Empty text: `""`. No records.
4. Text ends with newline but last field empty: e.g., `"a,b,\n"`. The empty field after the last comma was pushed on the newline.

For case 1, field_empty is false (we have content "c"), so we push.
For case 2, field_empty is true (newline pushed the empty field and reset), so we don't push.
For case 3, text is empty, skip.
For case 4, field_empty is true (newline pushed empty field), so we don't push.

So using `!field_empty` at EOF works. Let me remove have_field entirely, or keep it but fix its logic.

Actually, let me just use field_empty. Let me rewrite.

Hmm wait, but there's a subtlety with the `have_field` in push_field. Let me just remove have_field and use field_empty.

Let me rewrite the EOF handling:

```rust
if !text.is_empty() && !field_empty {
    push_field(&mut record, &mut field, &mut field_empty, &mut have_field);
    let len = record.len();
    records.push(std::mem::take(&mut record));
    if expected.is_none() {
        expected = Some(len);
    } else if len != expected.unwrap() {
        return Err(CsvError::FieldCount {
            line: record_start_line,
            expected: expected.unwrap(),
            found: len,
        });
    }
}
```

Wait, but push_field takes `&mut have_field` which I'm removing. Let me remove have_field from push_field signature too.

Let me redefine push_field:
```rust
fn push_field(
    record: &mut Vec<String>,
    field: &mut Vec<u8>,
    field_empty: &mut bool,
) {
    let s = String::from_utf8(std::mem::take(field)).expect("invalid utf-8 in csv field");
    record.push(s);
    *field_empty = true;
}
```

Now let me re-trace all cases with this.

Actually, let me reconsider whether I even need the `have_field` flag anywhere else. Let me search my code... have_field is only used in the EOF check. So I can remove it entirely.

But wait, there's still the issue of setting `expected`. Let me make sure I set it in all three record-finalization spots.

Let me also reconsider: should `expected` be set for the first record even if it's an empty line? Yes, as discussed, an empty line has 1 field.

Hmm, but actually there's a subtle issue. What if the very first "record" is determined by an empty line but then... no, let me not overthink. Let me just set expected from the first finalized record.

Let me now also reconsider: is there a case where the first record should set expected but my logic skips it? 

If text is non-empty and produces at least one record, expected gets set. If text is empty, no records, expected stays None, which is fine.

Let me also handle: what if the first record finalization happens but expected should only be set once. My `if expected.is_none()` handles that.

OK let me also reconsider the `\r` handling at EOF. If text ends with `\r` not followed by `\n`, it's treated as ordinary char. So `"a\r"`:
- i=0: 'a' → field="a", i=1
- i=1: '\r' → i+1=2 not < 2, so field.push('\r'), field="a\r", field_empty=false, i=2
- loop ends
- field_empty false → push_field: record=["a\r"], len=1, records=[["a\r"]]
- Returns `Ok([["a\r"]])`. 

And write(["a\r"]): field "a\r" contains '\r' → quoted: `"a\r"`. parse(`"a\r"`):
- i=0: '"' → field_empty true → in_quotes=true, i=1
- i=1: 'a' → field="a", i=2
- i=2: '\r' → i+1=3 not < 3, field.push('\r'), field="a\r", i=3
- loop ends
- in_quotes true → UnclosedQuote! ✗

Wait, that's a bug. `"a\r"` where the \r is at the end... Let me re-trace.

`"a\r"` is the string: `"`, `a`, `\r`. That's 3 bytes.
- i=0: '"' → field_empty true → in_quotes=true, field_start_line=1, field_empty=false, i=1
- i=1: 'a' → in_quotes, field="a", field_empty=false, i=2
- i=2: '\r' → in_quotes branch. i+1=3, not < 3. So field.push('\r'), field="a\r", i=3.
- loop ends (i=3, n=3)
- in_quotes true → UnclosedQuote {

Time is up. Stop thinking and write the final answer now.