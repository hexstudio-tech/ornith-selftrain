Let me analyze this task carefully.

I need to implement CSV parsing and writing in Rust.

Let me start by understanding the requirements.

## Reading (`parse`)

`parse(text) -> Result<Vec<Vec<String>>, CsvError>`

### Records
- Records end with `\n` or `\r\n`.
- A final line break does not start a new record.
- An empty text has no records.
- An empty line in the middle (or at the start) is a record with one empty field.

### Fields
- Fields are separated by `,`.
- A field that starts with `"` is quoted: it ends at the next `"` that is not followed by another `"`; `""` inside it is one `"`; commas and line breaks inside it are part of the value.
- A `\r` that is not followed by `\n` is an ordinary character.

### Errors (first one in the text)
- `UnclosedQuote { line }`: a quoted field never ends; `line` is where it starts.
- `BadQuote { line }`: a `"` inside a field that does not start with `"`, or something other than `,` or a line break right after the closing `"`; `line` is the line of that character.
- `FieldCount { line, expected, found }`: a record does not have as many fields as the first one; `line` is where the record starts.

Lines are counted from 1, every `\n` included, also inside quoted fields.

## Writing (`write`)

`write(records) -> String`

- `write` puts every record on its own line ending with `\n`.
- A field is quoted only if it contains `,`, `"`, `\r` or `\n`, and then each `"` becomes `""`.
- Reading what `write` produced gives the same records.

## CsvError

- `CsvError` is a standard error comparable with `==`.
- It prints as `line 3: unclosed quote`, `line 2: bad quote` and `line 4: expected 3 fields, found 2`.

Let me think about the implementation.

First, `CsvError` needs:
- `#[derive(Debug, PartialEq, Eq)]` for comparison with `==`.
- `std::error::Error` implementation.
- `std::fmt::Display` implementation that prints as specified.

Let me write the Display:
- `UnclosedQuote { line }` -> `line {line}: unclosed quote`
- `BadQuote { line }` -> `line {line}: bad quote`
- `FieldCount { line, expected, found }` -> `line {line}: expected {expected} fields, found {found}`

Now for the parser.

Let me think about the approach. I'll iterate through the characters, tracking:
- Current line number (starting at 1).
- Current record (vector of fields).
- Current field (string being built).
- Whether we're in a quoted field.
- The line where the current record starts.
- The line where the current quoted field starts (for UnclosedQuote).

Let me think about the state machine.

Actually, let me think about this more carefully. Let me process character by character.

State:
- `line`: current line number (1-indexed), incremented on `\n`.
- `record`: current record being built.
- `field`: current field being built.
- `in_quotes`: whether we're inside a quoted field.
- `field_started_quote_line`: the line where the current field's quote started (for UnclosedQuote error).
- `record_start_line`: the line where the current record started.

Let me think about the parsing logic.

I'll iterate over bytes or chars. Since CSV is ASCII-ish but values can contain UTF-8, let me use chars. Actually, let me use bytes for line counting simplicity... but quotes and commas are ASCII. Let me use chars to be safe with UTF-8.

Hmm, but line counting: "Lines are counted from 1, every `\n` included, also inside quoted fields." So I count `\n` characters.

Let me think about the state machine more carefully.

Let me define the states:
- Normal mode (not in quotes): reading a field.
- Quoted mode: inside a quoted field.

In normal mode:
- If we see `,`: finish current field, start new field.
- If we see `\n` or `\r\n`: finish current field, finish current record.
- If we see `"`: this is a BadQuote error (since the field doesn't start with `"`). Wait, we need to check if the field starts with `"`. Actually, the rule is: "a `"` inside a field that does not start with `"`". So if we're in normal mode and see a `"`, and the current field is empty (hasn't started yet), is that a bad quote? 

Wait, let me re-read. "A field that starts with `"` is quoted". So if a field starts with `"`, it's quoted. If a field has a `"` somewhere in the middle (not at the start), that's a BadQuote.

So in normal mode, when we encounter a `"`:
- If the current field is empty (we haven't added anything to it yet), then this `"` starts a quoted field.
- If the current field is non-empty, then this is a BadQuote.

Hmm wait, but what about a field like `abc"def`? The `"` is in the middle, so it's a BadQuote.

What about `"abc"`? That's a quoted field.

What about `""`? That's an empty quoted field.

Let me reconsider. The field starts with `"` means the first character of the field is `"`. So:
- If field is empty and we see `"`, start quoted mode.
- If field is non-empty and we see `"`, BadQuote.

In quoted mode:
- If we see `"`:
  - If the next char is also `"`: this is an escaped quote, add `"` to field, skip next char.
  - If the next char is `,` or `\n` or `\r\n` or end of input: this ends the quoted field.
  - Otherwise (next char is something else): BadQuote.
- If we see `\n` or `\r\n`: this ends the record (the field ends, record ends). Wait, but the line break inside a quoted field is part of the value. So `\n` inside quotes is added to the field, and it also... hmm.

Wait, let me re-read. "commas and line breaks inside it are part of the value". So a `\n` inside a quoted field is part of the value, and it does NOT end the record. The record ends when we see a `"` that closes the quote, followed by a `,` or `\n` or end of input.

Let me reconsider the quoted mode:
- If we see `"`:
  - Look at next char.
  - If next char is `"`: escaped quote, add `"` to field, consume both.
  - If next char is `,`: close quote, then `,` separates fields. So consume the `"`, then the `,` will be processed in normal mode.
  - If next char is `\n` or `\r\n`: close quote, then the line break ends the record.
  - If next char is end of input: close quote, record ends.
  - Otherwise: BadQuote.
- If we see `\n` or `\r\n`: part of the value, add to field.
- If we see `,`: part of the value, add to field.
- Otherwise: add to field.

Wait, but I need to be careful. When in quoted mode and we see `"`, and the next char is `,`, we close the quote. Then we're back in normal mode, and the `,` separates fields. But actually, we've already consumed the `"`; the `,` is still there. So after closing the quote, we continue processing the `,` in normal mode.

Hmm, but there's a subtlety. After closing the quote, the next character must be `,`, `\n`, `\r\n`, or end of input. If it's something else, it's a BadQuote.

Let me reconsider. Let me handle the closing quote specially.

Actually, let me restructure. Let me think of it as: when in quoted mode and we encounter a `"`, we peek at the next character:
- If next is `"`: it's an escaped quote. Add `"` to field. Advance past both `"`.
- If next is `,` or `\n` or `\r` (for `\r\n`) or EOF: close the quote. Set `in_quotes = false`. Then continue processing (the `,` or `\n` will be handled in normal mode). But wait, for `\n`, we need to handle the record ending. Let me think... Actually, if I just set `in_quotes = false` and continue, then the next char (`,`, `\n`) will be processed in normal mode. That works!
- Otherwise: BadQuote.

Wait, but there's the `\r\n` case. If we're in quoted mode and see `"`, and next char is `\r`, and the char after is `\n`... then the `\r\n` ends the record. So next char being `\r` should be treated as a line break (record end). Let me handle that: if next char is `\r` and followed by `\n`, it's a line break. If next char is `\r` not followed by `\n`, it's an ordinary character, which would be a BadQuote.

Hmm, this is getting complex. Let me think about how to detect line breaks.

A line break is `\n` or `\r\n`. A `\r` not followed by `\n` is ordinary.

Let me define a helper to check if we're at a line break.

Actually, let me process more carefully. Let me iterate with an index over the chars (or bytes).

Let me use bytes since all the special characters (`,`, `"`, `\n`, `\r`) are ASCII. But the field values can contain UTF-8 multibyte sequences. Since I'm just copying bytes through, that's fine. Let me use bytes.

Wait, but for counting lines and detecting `\n`, bytes work fine since `\n` is a single byte (0x0A) and it can't appear as part of a UTF-8 multibyte sequence (continuation bytes are 0x80-0xBF, and lead bytes are 0xC0+). So using bytes is safe.

Let me use bytes.

```rust
pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let bytes = text.as_bytes();
    let mut i = 0;
    let n = bytes.len();
    
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record_start_line = 1usize;
    let mut line = 1usize;
    
    // Current field
    let mut field: Vec<u8> = Vec::new();
    let mut in_quotes = false;
    let mut field_start_line = 1usize; // for UnclosedQuote
    
    // We need to track whether the current field has started (to detect bad quotes)
    let mut field_has_content = false;
    
    // expected field count
    let mut expected: Option<usize> = None;
    
    while i < n {
        let c = bytes[i];
        if in_quotes {
            if c == b'"' {
                // Check next char
                if i + 1 < n {
                    let next = bytes[i + 1];
                    if next == b'"' {
                        // escaped quote
                        field.push(b'"');
                        i += 2;
                        continue;
                    } else if next == b',' {
                        // close quote, comma separates
                        in_quotes = false;
                        i += 1;
                        continue;
                    } else if next == b'\n' {
                        // close quote, newline ends record
                        in_quotes = false;
                        i += 1;
                        // fall through to handle newline? 
                        // Hmm, let me handle it.
                        // Actually let me just break out and handle.
                    } else if next == b'\r' {
                        // could be \r\n
                        if i + 2 < n && bytes[i + 2] == b'\n' {
                            in_quotes = false;
                            i += 2; // consume \r, leave \n for next iteration
                            continue;
                        } else {
                            // \r not followed by \n, ordinary char -> bad quote
                            return Err(CsvError::BadQuote { line });
                        }
                    } else {
                        // something else after closing quote -> bad quote
                        return Err(CsvError::BadQuote { line });
                    }
                } else {
                    // end of input after closing quote
                    in_quotes = false;
                    i += 1;
                    // record ends
                }
            } else if c == b'\n' {
                // line break inside quoted field -> part of value
                field.push(b'\n');
                line += 1;
                i += 1;
                continue;
            } else if c == b'\r' {
                if i + 1 < n && bytes[i + 1] == b'\n' {
                    // \r\n inside quoted field
                    field.push(b'\r');
                    field.push(b'\n');
                    line += 1;
                    i += 2;
                    continue;
                } else {
                    // \r ordinary
                    field.push(b'\r');
                    i += 1;
                    continue;
                }
            } else {
                // ordinary char inside quoted field
                field.push(c);
                i += 1;
                continue;
            }
        } else {
            // normal mode
            if c == b',' {
                // finish field
                records... no wait, finish field, start new
                field = Vec::new();
                field_has_content = false;
                i += 1;
                continue;
            } else if c == b'"' {
                if !field_has_content {
                    // start quoted field
                    in_quotes = true;
                    field_start_line = line;
                    field_has_content = true;
                    i += 1;
                    continue;
                } else {
                    // bad quote
                    return Err(CsvError::BadQuote { line });
                }
            } else if c == b'\n' {
                // end record
                let f = String::from_utf8(field).unwrap();
                field = Vec::new();
                field_has_content = false;
                records.push(vec![f]);
                // handle field count
                i += 1;
                line += 1;
                record_start_line = line;
                continue;
            } else if c == b'\r' {
                if i + 1 < n && bytes[i + 1] == b'\n' {
                    // \r\n end record
                    let f = String::from_utf8(field).unwrap();
                    field = Vec::new();
                    field_has_content = false;
                    records.push(vec![f]);
                    i += 2;
                    line += 1;
                    record_start_line = line;
                    continue;
                } else {
                    // \r ordinary
                    field.push(b'\r');
                    field_has_content = true;
                    i += 1;
                    continue;
                }
            } else {
                // ordinary char
                field.push(c);
                field_has_content = true;
                i += 1;
                continue;
            }
        }
    }
    
    // End of input handling
    ...
}
```

Hmm, this is getting complicated with the fall-through for the closing quote followed by newline. Let me restructure.

Let me reconsider the closing quote case. When in quoted mode and we see `"`, we check the next char:
- `"`: escaped quote.
- `,`: close quote. Then we're in normal mode and the `,` should separate fields. But we've consumed the `"`. So we set `in_quotes = false` and continue (don't increment i), so the `,` is processed next.
- `\n`: close quote. Then the `\n` ends the record. Set `in_quotes = false` and continue, so `\n` is processed next.
- `\r`: if followed by `\n`, close quote and `\r\n` ends record. Set `in_quotes = false` and continue (don't increment), so `\r` is processed next as a line break. If not followed by `\n`, it's a bad quote.
- EOF: close quote, record ends.
- other: bad quote.

Wait, but there's a subtlety with the escaped quote. When we see `""`, we add one `"` and skip both. Good.

But what about `"""`? That's `"` (start quote), then `""` (escaped quote = one `"`), then... wait. Let me think. `"""` — first `"` starts the quote. Then we're in quoted mode. Next char is `"`. We check next: it's `"`. So escaped quote, add one `"`. Now we've consumed two chars (the 2nd and 3rd `"`). We're still in quoted mode. But there's no closing quote... Actually `"""` would be: start quote, then `""` = escaped quote, then we're at end. Hmm, that's an unclosed quote. Wait no.

Let me re-examine. Input `"""`. 
- i=0: `"` not in quotes, field empty, so start quoted mode. in_quotes=true. i=1.
- i=1: `"` in quotes. Next char (i=2) is `"`. So escaped quote. Add `"`. i=3.
- i=3: end of input. in_quotes is still true. UnclosedQuote error.

Hmm, but is `"""` really an unclosed quote? Let me think about CSV semantics. `"""` — the first `"` opens. Then `""` is an escaped quote inside. So the content is `"`. But then there's no closing quote. So yes, it's unclosed. Actually wait, that doesn't seem right either.

Let me think about `""""` (four quotes).
- i=0: `"` opens quote. i=1.
- i=1: `"` in quotes. Next (i=2) is `"`. Escaped quote. Add `"`. i=3.
- i=3: `"` in quotes. Next (i=4) is EOF. Close quote. in_quotes=false. i=4.
- End of input. Record ends.

So `""""` is a field containing one `"`. That's correct CSV.

And `"""` is unclosed. Correct.

OK so my logic handles that. Good.

Now, the fall-through issue. Let me handle the closing quote by setting `in_quotes = false` and NOT incrementing i, then let the loop continue to process the next char in normal mode. But I need to be careful: after closing the quote, `field_has_content` should be... hmm. Actually, when we close a quote, the field has content (the quoted content). But for the purpose of "does the field start with `"`", we already handled that. Let me think about whether `field_has_content` matters after closing a quote.

Actually, `field_has_content` is only used to decide whether a `"` in normal mode is a bad quote. Once we've closed a quote and are back in normal mode, the field already has content. If we then see another `"`, that would be... hmm, like `"abc"def`. After closing the quote at `"abc"`, we're in normal mode with field content "abc". Then `def` is appended. Then if there's a `"`, it's a bad quote. That seems right.

But wait, what about `"abc",`? After closing the quote, we're in normal mode. The `,` separates fields. Good.

Let me reconsider: after closing the quote, should `field_has_content` be true? It doesn't matter much because the field already has the quoted content. But if we see a `"` right after closing without a separator, like `"abc"def`, the `"` is a bad quote. With `field_has_content = true`, we'd return bad quote. Good. But actually, even if field_has_content were false, we'd start a new quoted field, which would be wrong. So field_has_content should be true after closing a quote. Let me set it.

Hmm wait, actually let me reconsider. Let me reconsider the whole `field_has_content` tracking. 

Actually, I realize the cleaner approach: track whether we're currently building a field that started with a quote. Let me use a flag `field_is_quoted`.

Let me redefine:
- `field_is_quoted`: whether the current field started with a quote (and we're building it).

In normal mode, when we see `"`:
- If `!field_is_quoted` and field is empty: start quoted field. Set `field_is_quoted = true`, `in_quotes = true`.
- Else: bad quote.

Hmm, but actually if field is non-empty and we see `"`, it's a bad quote. If field is empty and we see `"`, start quote. So `field_is_quoted` isn't quite the right flag; I need to know if the field is empty.

Let me just track whether the field is empty (no content yet). Let me call it `field_empty`.

- Normal mode, see `"`:
  - If `field_empty`: start quoted field. `field_empty = false`, `in_quotes = true`, `field_start_line = line`.
  - Else: bad quote.
- After closing quote: `field_empty = false` (field has content).

Let me use `field_empty`.

Now, let me handle the closing quote fall-through more carefully. Let me write it so that after closing the quote, I set `in_quotes = false` and `field_empty = false`, then `continue` without incrementing i. Then the next char is processed in normal mode.

Wait, but there's an issue. If the next char after the closing quote is `\n`, then in normal mode, `\n` ends the record. Good. If it's `,`, normal mode separates fields. Good. If it's EOF, then the loop ends and we handle end-of-input. Good.

But actually, wait. Let me reconsider. When in quoted mode and we see `"` and the next char is EOF (i+1 >= n), we close the quote and the record ends. Let me handle that: set in_quotes=false, field_empty=false, i+=1, and break out of loop. Then handle end-of-input.

Let me also reconsider: when in quoted mode and we see `"` and next is `\r`:
- If next-next is `\n`: close quote, then `\r\n` ends record. Set in_quotes=false, field_empty=false, and continue without incrementing i (so `\r` is processed as line break). Actually, I could increment i by 1 (consume the `"`) and let `\r` be processed. Let me do that.
- Else: bad quote.

Hmm, let me just carefully write the closing quote logic:

```rust
if c == b'"' {
    // in quoted mode
    if i + 1 < n {
        let next = bytes[i + 1];
        if next == b'"' {
            field.push(b'"');
            i += 2;
            continue;
        } else if next == b',' {
            in_quotes = false;
            field_empty = false;
            i += 1;
            continue; // process ',' in normal mode
        } else if next == b'\n' {
            in_quotes = false;
            field_empty = false;
            i += 1;
            // process '\n' in normal mode (ends record)
            // but we need to NOT continue, let it fall through
        } else if next == b'\r' {
            if i + 2 < n && bytes[i + 2] == b'\n' {
                in_quotes = false;
                field_empty = false;
                i += 1; // consume '"', leave \r\n
                // process \r\n in normal mode
            } else {
                return Err(CsvError::BadQuote { line });
            }
        } else {
            return Err(CsvError::BadQuote { line });
        }
    } else {
        // EOF after closing quote
        in_quotes = false;
        field_empty = false;
        i += 1;
        break; // end of input
    }
}
```

Hmm, the fall-through for `\n` and `\r` is awkward. Let me restructure so that after closing the quote, I just set the flags and `continue`, then the next iteration processes the char in normal mode.

Actually, the cleanest: after detecting a closing quote (next char is `,`, `\n`, `\r`, or EOF), set `in_quotes = false`, `field_empty = false`, increment i past the `"`, and `continue`. Then the loop naturally processes the next char in normal mode.

For the EOF case, after setting flags and incrementing i (i becomes n), the loop condition `i < n` fails, so we exit and handle end-of-input. 

Let me rewrite:

```rust
if c == b'"' {
    // in quoted mode
    if i + 1 < n {
        let next = bytes[i + 1];
        if next == b'"' {
            field.push(b'"');
            i += 2;
            continue;
        } else if next == b',' || next == b'\n' || next == b'\r' {
            in_quotes = false;
            field_empty = false;
            i += 1;
            continue;
        } else {
            return Err(CsvError::BadQuote { line });
        }
    } else {
        in_quotes = false;
        field_empty = false;
        i += 1;
        continue; // loop will exit
    }
}
```

Wait, but for `next == b'\r'`, I need to check if it's followed by `\n`. If `\r` is not followed by `\n`, it's an ordinary character, which means the closing quote is followed by an ordinary char, which is a bad quote. Hmm.

Let me reconsider. The rule: "something other than `,` or a line break right after the closing `"`". So after the closing `"`, the next thing must be `,` or a line break (`\n` or `\r\n`). If it's `\r` not followed by `\n`, that's not a line break, so it's a bad quote.

So for `next == b'\r'`:
- If followed by `\n`: it's a line break, close quote. Good.
- Else: bad quote.

Let me handle:
```rust
} else if next == b'\r' {
    if i + 2 < n && bytes[i + 2] == b'\n' {
        in_quotes = false;
        field_empty = false;
        i += 1;
        continue;
    } else {
        return Err(CsvError::BadQuote { line });
    }
}
```

Hmm, but what if `\r` is at the very end (i+1 is `\r`, i+2 >= n)? Then it's `\r` not followed by `\n`, bad quote. Correct.

OK let me also reconsider the normal mode line break handling. Actually, let me unify. Let me handle `\n` and `\r\n` in normal mode.

Let me reconsider the whole structure. I think it's cleaner to handle the record-ending and field-ending logic in one place.

Let me reconsider. Let me define a helper closure or just inline.

Actually, let me reconsider using a cleaner state machine. Let me think about the states:

State NORMAL: reading a normal field.
State QUOTED: reading a quoted field.

In NORMAL:
- `,`: push field, reset field.
- `"`: if field empty, go to QUOTED (record field_start_line). Else bad quote.
- `\n`: push field, push record, reset. line++.
- `\r`: if next is `\n`, push field, push record, reset. line++. Else push `\r` to field.
- other: push to field.

In QUOTED:
- `"`: 
  - if next is `"`: push `"` to field, skip.
  - if next is `,`: close quote, go to NORMAL (field has content).
  - if next is `\n`: close quote, go to NORMAL. Then `\n` ends record.
  - if next is `\r` followed by `\n`: close quote, go to NORMAL. Then `\r\n` ends record.
  - else: bad quote.
- `\n`: push `\n` to field. line++.
- `\r`: if next is `\n`, push `\r\n` to field. line++. Else push `\r`.
- other: push to field.

Wait, in QUOTED, when we close the quote and the next char is `\n`, I go to NORMAL and then the `\n` ends the record. But that means I process the `\n` in NORMAL mode. Let me make sure that works. After closing quote, in_quotes=false, field_empty=false. Then next iteration, c=`\n`, in NORMAL mode, ends record. Good.

But there's a subtle issue: when I close the quote and move to NORMAL, I set field_empty=false. Then if the next char is `\n`, it ends the record. Good. If the next char is `,`, it separates fields. Good.

Hmm, but actually, I realize there might be an issue with how I handle the transition. Let me just be careful.

Let me also reconsider: in QUOTED mode, after closing the quote, should I process the next char immediately or continue the loop? If I `continue`, the loop processes the next char. Let me use `continue` and set the flags.

Let me now also handle the end-of-input. After the loop, if there's a pending field (field not empty) or we're in quoted mode:
- If in_quotes is true: UnclosedQuote error at field_start_line.
- Else: push the final field and record.

Wait, but what if the text is empty? Then no records. What if the text ends without a line break? Then the last record needs to be pushed.

Let me think. After the loop:
- If in_quotes: return UnclosedQuote { line: field_start_line }.
- Else: if field is non-empty OR we've started a field... hmm. Actually, we always have a current field being built. If the text doesn't end with a line break, we need to push the final record.

But wait, what about an empty text? Then the loop doesn't execute, in_quotes is false, field is empty. We should NOT push a record. So the condition is: if field is non-empty, push it as the last record.

Hmm, but what about a text like `abc` (no line break)? Then field = "abc", and we push [abc]. Good.

What about a text like `abc\n`? Then the `\n` ends the record, field is reset. After loop, field is empty, so we don't push. Good.

What about `abc\ndef`? The `\n` ends record [abc], field reset. Then `def` builds field. After loop, field = "def", push [def]. Good.

What about `\n`? The `\n` ends record [""]. field reset. After loop, field empty, don't push. Good. So `\n` gives one record with one empty field. 

What about a trailing empty line like `abc\n\n`? First `\n` ends [abc]. Second `\n` ends [""]. After loop, field empty. So records = [[abc], [""]]. Hmm, is that right? The text `abc\n\n` — first line is `abc`, second line is empty. So two records: [abc] and [""]. Yes, that's correct.

Wait, but the spec says "A final line break does not start a new record". So `abc\n` has one record. `abc\n\n` — the first `\n` ends the `abc` record. The second `\n`... is it a "final line break"? The second `\n` ends an empty record (empty line). Hmm. Let me reconsider.

"An empty line in the middle (or at the start) is a record with one empty field." So an empty line is a record with one empty field. `abc\n\n` has an empty line as the second line, so it's a record with one empty field. So records = [[abc], [""]]. 

But wait, is the second `\n` a "final line break"? The spec says "A final line break does not start a new record". I think this means: if the text ends with `\n`, that `\n` doesn't create an empty record after it. So `abc\n` → [abc], not [abc, ""]. And `abc\n\n` → [abc, ""] because the second `\n` terminates an empty line (which is a record), and then there's nothing after.

Hmm, let me reconsider. Let me think of it as: each `\n` (or `\r\n`) terminates a record. But if the very last character is a line break and there's nothing after, we don't add an extra empty record.

Actually, the cleanest way: process line breaks as terminating records. After the loop, if there's a non-empty field pending, add it as a record. This naturally handles:
- `abc\n`: `\n` terminates [abc]. Field empty after. No extra. → [[abc]].
- `abc`: no line break. Field "abc" pending. Add [abc]. → [[abc]].
- `\n`: `\n` terminates [""]. Field empty. No extra. → [[""]].
- `abc\n\n`: first `\n` terminates [abc]. Second `\n` terminates [""]. Field empty. → [[abc], [""]].
- `` (empty): no chars. Field empty. No records. → [].

This matches the spec. 

Now, one concern: what if the field is empty but we're not at the start? Like, can we have a pending empty field that should be pushed? Consider `abc,` (ends with comma, no line break). Then field after comma is empty, but we have "abc" as first field. After loop, field is empty. Should we push [abc, ""]? 

Hmm. `abc,` — this is a record with two fields: "abc" and "". The second field is empty but it exists (because of the trailing comma). So we should push [abc, ""].

But my logic says: after loop, if field is non-empty, push. Field is empty, so don't push. That's wrong!

So I need a better condition. Let me track whether we've started the current record's last field. Actually, let me track whether the current field is "open" — i.e., we've either added content or we've seen a comma (meaning a field is starting).

Hmm, let me think. The issue is distinguishing between:
- End of text right after a line break (no pending field): don't push.
- End of text with a pending field (even if empty, because of trailing comma): push.

Let me track a flag `field_open` or think about it differently.

Actually, let me reconsider. Let me track whether we have a "current field" that needs to be flushed. 

Approach: I'll flush the field+record at each line break. At the end, I flush if there's a pending field. The pending field exists if we haven't just flushed at a line break.

Let me use a flag: `pending_record`. Set it true when we start building a field (or at the very start). Set it false when we flush at a line break.

Hmm, let me think again. Let me track `have_field`:
- When we start (before loop), have_field = true (we're building the first field of the first record).
- When we flush at a line break, have_field = false.
- When we see a `,`, we flush the field (but not the record), and have_field stays true (new field started).
- At the end, if have_field, flush the field into the current record.

Wait, but the `,` case: when we see `,`, we push the current field to the record and start a new field. have_field stays true.

Let me redefine:
- `have_field`: whether there's a current field being built that hasn't been flushed to the record yet.

Initially: have_field = true (building field 0 of record 0).

On `,`: push field to record, reset field, have_field stays true.
On line break (normal mode): push field to record, push record, reset field, have_field = false.
On line break (quoted mode): handled by closing quote then normal mode line break.
At end: if have_field, push field to record, push record.

Wait, but this doesn't quite work either. Let me trace `abc,`:
- 'a','b','c' → field = "abc", have_field = true.
- ',' → push "abc" to record (record = ["abc"]), reset field, have_field = true.
- End: have_field = true, push "" to record (record = ["abc", ""]), push record. → [[abc, ""]]. 

Trace `abc\n`:
- 'a','b','c' → field = "abc".
- '\n' → push "abc" to record, push record (record flushed), reset field, have_field = false.
- End: have_field = false, don't push. → [[abc]]. 

Trace `` (empty):
- have_field = true initially. Loop doesn't run.
- End: have_field = true, push "" to record, push record. → [[""]]. 

But the spec says empty text has no records! So I need to handle the empty text specially.

Hmm. Let me reconsider. The issue is the initial have_field = true causes an empty record to be pushed for empty text.

Let me use a different approach: track whether we've seen any content or line break. Let me use `records` being empty as the indicator, but that's fragile.

Alternative: Let me only flush at the end if the text is non-empty. Actually, let me think about when to flush.

Let me reconsider. The cleanest: I flush a record only when I see a line break OR at the end if there's a pending field that's "real".

Let me track `pending` = whether there's a field waiting to be part of a record. But for empty text, there's no pending field.

Hmm, let me think about it as: a record is created when we add its first field or line-break-terminate it.

Let me use this approach:
- Keep `records` and `record` (current record).
- Keep `field` (current field).
- Flag `record_started`: whether the current record has started (i.e., we've added at least one field to it, or we're building the first field).

Actually, let me reconsider. Let me just handle empty text as a special case at the start:

```rust
if text.is_empty() {
    return Ok(Vec::new());
}
```

Then for non-empty text, I can safely flush at the end.

But wait, is that fully correct? Let me check `abc\n` with non-empty handling. text is non-empty, so we proceed. `\n` terminates [abc]. have_field = false. End: have_field false, don't push. → [[abc]]. Good.

And empty text returns []. Good.

But what about a text that's just whitespace or something? Like `\n`? Non-empty. `\n` terminates [""]. have_field = false. End: don't push. → [[""]]. Good.

Hmm wait, but there's still the issue. Let me reconsider whether `have_field` logic with the initial value works for non-empty text.

Let me reconsider. For non-empty text, at the start, have_field = true. We build field 0. If the first char

Time is up. Stop thinking and write the final answer now.