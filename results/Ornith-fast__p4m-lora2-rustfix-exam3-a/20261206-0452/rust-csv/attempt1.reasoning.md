Let me analyze this task carefully.

I need to implement a CSV parser and writer in Rust.

Let me understand the requirements:

## Reading (`parse`)

- Records end with `\n` or `\r\n`. A final line break does not start a new record; an empty text has no records. An empty line in the middle (or at the start) is a record with one empty field.
- Fields are separated by `,`. A field that starts with `"` is quoted: it ends at the next `"` that is not followed by another `"`; `""` inside it is one `"`; commas and line breaks inside it are part of the value. A `\r` that is not followed by `\n` is an ordinary character.
- Errors, the first one in the text:
  - `UnclosedQuote { line }`: a quoted field never ends; `line` is where it starts;
  - `BadQuote { line }`: a `"` inside a field that does not start with `"`, or something other than `,` or a line break right after the closing `"`; `line` is the line of that character;
  - `FieldCount { line, expected, found }`: a record does not have as many fields as the first one; `line` is where the record starts.

Lines are counted from 1, every `\n` included, also inside quoted fields.

## Writing (`write`)

`write` puts every record on its own line ending with `\n`. A field is quoted only if it contains `,`, `"`, `\r` or `\n`, and then each `"` becomes `""`. Reading what `write` produced gives the same records.

`CsvError` is a standard error comparable with `==`. It prints as `line 3: unclosed quote`, `line 2: bad quote` and `line 4: expected 3 fields, found 2`.

Let me think about the implementation.

First, the `CsvError` enum needs `std::error::Error` and `Display` implementations. The Display should produce:
- `line 3: unclosed quote`
- `line 2: bad quote`
- `line 4: expected 3 fields, found 2`

Let me write the Display impl:

```rust
use std::fmt;

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::UnclosedQuote { line } => write!(f, "line {}: unclosed quote", line),
            CsvError::BadQuote { line } => write!(f, "line {}: bad quote", line),
            CsvError::FieldCount { line, expected, found } => write!(f, "line {}: expected {} fields, found {}", line, expected, found),
        }
    }
}

impl std::error::Error for CsvError {}
```

Now the parser. Let me think about the approach.

I'll iterate through the characters, tracking the current line number.

Let me think about the state machine.

State:
- We're reading records.
- Each record is a list of fields.
- We track the current line.

Let me think about the parsing more carefully.

The text is a sequence of bytes/characters. Let me work with bytes since CSV is typically ASCII, but the fields are `String`, so I need to handle UTF-8. Actually, let me work with bytes and convert to String at the end, or work with chars.

Hmm, let me think. The line counting is based on `\n`. Let me work with bytes for simplicity but be careful with UTF-8.

Actually, let me work with a byte iterator. Fields are sequences of bytes that form valid UTF-8. Let me collect bytes and then convert to String.

Wait, but the error messages and such don't depend on the content. Let me just work with bytes.

Let me define the algorithm:

```
parse(text):
    bytes = text.as_bytes()
    records = Vec::new()
    i = 0
    n = bytes.len()
    line = 1
    
    # We need to track whether we've seen any content
    # An empty text has no records.
    
    if n == 0:
        return Ok(vec![])
    
    # Process records
    loop:
        if i >= n:
            break
        # Start of a new record
        record_start_line = line
        record = Vec::new()
        parse_field_and_maybe_more...
```

Let me think about parsing a single record. A record is a sequence of fields separated by commas, ending with `\n` or `\r\n` or EOF.

Let me write a helper that parses one record starting at position `i`, and returns the record and the position after the record (after the line break).

Actually, let me think about the overall structure. Let me parse field by field.

Let me define the state machine for a field:

When we start parsing a field at position `i`:
- If `bytes[i] == '"'`: it's a quoted field.
  - Record the start line.
  - Advance past the `"`.
  - Now read until we find a `"` that is not followed by another `"`.
    - For each character:
      - If it's `\n`, increment line.
      - If it's `"`:
        - Check the next character.
        - If next is `"`, it's an escaped quote, add `"` to field, advance past both.
        - If next is `,` or `\n` or `\r\n` or EOF, the quoted field ends here. Advance past the `"`.
        - Otherwise (next is something else), it's a BadQuote error. The line is the line of that character (the character after the closing `"`).
  - After the closing `"`, we should see `,`, `\n`, `\r\n`, or EOF. If not, BadQuote.
- Else (not starting with `"`): it's an unquoted field.
  - Read until we see `,`, `\n`, `\r\n`, or EOF.
  - But wait, what about `"` inside an unquoted field? That's a BadQuote error.
  - Also `\r` not followed by `\n` is an ordinary character.

Hmm, let me reconsider. Let me think about the exact rules.

For an unquoted field:
- We read characters until a delimiter (`,`, `\n`, `\r\n`, or EOF).
- If we encounter a `"` inside, it's a BadQuote error (line is the line of that character).

Wait, but what about a `\r` inside an unquoted field that's not followed by `\n`? It's an ordinary character, so it's part of the field. And `\r\n` at the end would be the line terminator.

Let me reconsider the line terminator handling. A record ends with `\n` or `\r\n`. So when I'm reading a field and I encounter `\r`:
- If followed by `\n`, it's part of the line terminator.
- If not followed by `\n`, it's an ordinary character.

So for an unquoted field, when I hit `\r`:
- If next is `\n`, the field ends (line terminator).
- Else, `\r` is part of the field.

For a quoted field, the content can contain `\r` and `\n` as ordinary characters.

Let me now think about the overall loop.

Let me write it step by step.

```rust
pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    if n == 0 {
        return Ok(Vec::new());
    }
    
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut i = 0usize;
    let mut line: usize = 1;
    
    // We process records. Each record starts at position i.
    // We loop until we've consumed everything.
    
    loop {
        // Parse one record starting at i.
        // The record ends when we hit a line terminator or EOF.
        
        let record_start_line = line;
        let mut record: Vec<String> = Vec::new();
        
        // Parse fields
        loop {
            // Parse one field starting at i.
            // Returns the field value and updates i and line.
            // Also handles the terminator.
            
            if i >= n {
                // EOF - record ends here.
                // But we need to have parsed at least one field.
                // Actually, if i >= n at the start of a field, that means... hmm.
                break;
            }
            
            // Parse a field
            let field_start = i;
            let field_start_line = line;
            
            if bytes[i] == b'"' {
                // Quoted field
                i += 1; // skip opening quote
                let mut value = Vec::new();
                loop {
                    if i >= n {
                        return Err(CsvError::UnclosedQuote { line: field_start_line });
                    }
                    if bytes[i] == b'"' {
                        // Check next
                        if i + 1 < n && bytes[i+1] == b'"' {
                            // Escaped quote
                            value.push(b'"');
                            i += 2;
                        } else {
                            // Closing quote
                            i += 1;
                            break;
                        }
                    } else if bytes[i] == b'\n' {
                        line += 1;
                        value.push(b'\n');
                        i += 1;
                    } else {
                        value.push(bytes[i]);
                        i += 1;
                    }
                }
                // After closing quote, expect , or line break or EOF
                if i < n && bytes[i] != b',' && bytes[i] != b'\n' && bytes[i] != b'\r' {
                    return Err(CsvError::BadQuote { line });
                }
                // If bytes[i] == b'\r', we need to check if it's \r\n
                // Actually, let's handle the terminator after the field loop.
                record.push(String::from_utf8(value).unwrap());
            } else {
                // Unquoted field
                let mut value = Vec::new();
                loop {
                    if i >= n {
                        break; // EOF
                    }
                    if bytes[i] == b',' {
                        break;
                    }
                    if bytes[i] == b'\n' {
                        break;
                    }
                    if bytes[i] == b'\r' {
                        if i + 1 < n && bytes[i+1] == b'\n' {
                            break; // line terminator
                        } else {
                            // ordinary \r
                            value.push(b'\r');
                            i += 1;
                            continue;
                        }
                    }
                    if bytes[i] == b'"' {
                        return Err(CsvError::BadQuote { line });
                    }
                    value.push(bytes[i]);
                    i += 1;
                }
                record.push(String::from_utf8(value).unwrap());
            }
            
            // Now check what's after the field
            if i >= n {
                // EOF - record ends
                break;
            }
            if bytes[i] == b',' {
                // Another field follows
                i += 1;
                continue;
            }
            if bytes[i] == b'\n' {
                line += 1;
                i += 1;
                break;
            }
            if bytes[i] == b'\r' {
                if i + 1 < n && bytes[i+1] == b'\n' {
                    line += 1;
                    i += 2;
                    break;
                } else {
                    // This shouldn't happen for unquoted field since \r not followed by \n is part of field.
                    // But for quoted field, after closing quote, \r not followed by \n is BadQuote.
                    return Err(CsvError::BadQuote { line });
                }
            }
            // Shouldn't reach here
            break;
        }
        
        records.push(record);
        
        if i >= n {
            break;
        }
    }
    
    Ok(records)
}
```

Wait, there's an issue. Let me reconsider the structure. The outer loop parses records, and the inner loop parses fields within a record. Let me restructure.

Actually, let me reconsider. The issue is that after parsing a field, I check for `,` or line terminator. If it's `,`, I continue to the next field. If it's a line terminator, the record ends. So the inner loop should handle field parsing and then the terminator check.

Let me re-examine. Actually my structure above has the field parsing and terminator check in the same loop, which is fine. Let me trace through.

Hmm wait, there's a subtle issue with the outer loop. Let me reconsider.

After parsing a record (which ends at a line terminator or EOF), I push the record and check if `i >= n`. If so, break. Otherwise, loop again for the next record.

But wait, when a record ends at a line terminator, `i` points past the line terminator. So the next iteration of the outer loop starts a new record at `i`. If `i >= n`, we break. Good.

But there's the case of a final line break. "A final line break does not start a new record". So if the text ends with `\n`, after parsing the last record, `i` points past the `\n`, which is `n`, so we break. Good.

Let me reconsider the case where the text is just `\n`. Then n=1. Outer loop: i=0 < 1. Parse record. Inner loop: parse field at i=0. bytes[0] = '\n', not a quote, so unquoted field. The inner field loop: i=0, bytes[0]='\n', break. So record = [""]. Then terminator check: bytes[0]='\n', line += 1, i += 1 = 1. Break inner loop. Push record [""]. i=1 >= n=1, break outer loop. Result: [[""]]. 

Hmm, is that right? The text is just `\n`. According to the rules, "An empty line in the middle (or at the start) is a record with one empty field." So `\n` is an empty line, which is a record with one empty field. Result: [[""]]. That seems right.

Wait, but "an empty text has no records". So empty text "" gives []. And "\n" gives [[""]]. OK.

Let me reconsider the case where text is "a\n". n=2. Outer loop: i=0. Parse record. Inner loop: parse field at i=0. bytes[0]='a', unquoted. Field loop: i=0, 'a', push, i=1. i=1, bytes[1]='\n', break. record=["a"]. Terminator check: bytes[1]='\n', line=2, i=2. Break. Push ["a"]. i=2>=2, break. Result: [["a"]]. Good.

Let me reconsider "a\nb". n=3. Outer loop i=0. Parse record 1: field "a", terminator \n at i=1, i=2, line=2. Push ["a"]. i=2<3. Outer loop again. Parse record 2: field at i=2, 'b', unquoted. Field loop: i=2, 'b', push, i=3. i=3>=n=3, break. record=["b"]. Terminator check: i=3>=n, break. Push ["b"]. i=3>=3, break. Result: [["a"],["b"]]. Good.

Now let me reconsider the quoted field case. Let me trace `"a,b"\n`. n=5. bytes = [", a, ,, b, ", \n]... wait let me index. `"a,b"\n` = `"` `a` `,` `b` `"` `\n`. So bytes[0]='"', bytes[1]='a', bytes[2]=',', bytes[3]='b', bytes[4]='"', bytes[5]='\n'. n=6.

Outer loop i=0. Parse record. Inner loop: parse field at i=0. bytes[0]='"', quoted field. i=1. Value loop: i=1, 'a', push, i=2. i=2, ',', push, i=3. i=3, 'b', push, i=4. i=4, '"', check next i=5, bytes[5]='\n' != '"', so closing quote. i=5. Break value loop. Terminator check after closing quote: bytes[5]='\n'. Not ',' or line break... wait, '\n' is a line break. So it's fine. Actually let me re-check my code. After the quoted field, I check: `if i < n && bytes[i] != b',' && bytes[i] != b'\n' && bytes[i] != b'\r'`. bytes[5]='\n', so this is false, no error. Then record.push(value). Then terminator check: bytes[5]='\n', line=2, i=6. Break. Push ["a,b"]. i=6>=6, break. Result: [["a,b"]]. Good.

Now let me reconsider the BadQuote case. `a"b` — a `"` inside a field that does not start with `"`. bytes = [a, ", b]. n=3. Outer loop i=0. Parse field at i=0. bytes[0]='a', unquoted. Field loop: i=0, 'a', push, i=1. i=1, bytes[1]='"', return BadQuote { line: 1 }. Good.

Now the "something other than , or a line break right after the closing quote" case. E.g., `"a"b`. bytes = [", a, ", b]. n=4. Outer loop i=0. Parse field. bytes[0]='"', quoted. i=1. Value loop: i=1, 'a', push, i=2. i=2, '"', check next i=3, bytes[3]='b' != '"', closing quote. i=3. Terminator check after closing quote: bytes[3]='b', not ',' or line break, so BadQuote { line: 1 }. Good.

Now the FieldCount case. `a,b\nc\n`. First record has 2 fields, second has 1. bytes = [a, ,, b, \n, c, \n]. n=7. Outer loop i=0. Parse record 1: field "a", comma, field "b", terminator \n at i=3, i=4, line=2. Push ["a","b"]. i=4<7. Outer loop. Parse record 2: field at i=4, 'c', unquoted. Field loop: i=4, 'c', push, i=5. i=5, '\n', break. record=["c"]. Terminator check: '\n', line=3, i=6. Break. Push ["c"]. i=6<7. Outer loop. Parse record 3: field at i=6, '\n', unquoted. Field loop: i=6, '\n', break. record=[""]. Terminator check: '\n', line=4, i=7. Break. Push [""]. i=7>=7, break. Result: [["a","b"],["c"],[""]].

Now FieldCount check: first record has 2 fields. Record 2 has 1 field != 2, so FieldCount { line: 2 (record start line), expected: 2, found: 1 }.

Wait, in my current code, I don't do the FieldCount check. Let me add it. After parsing a record, if it's not the first record, check if the field count matches the first record's count. If not, return FieldCount error.

But wait, the `line` for FieldCount is "where the record starts". So I need to track the record start line. Let me add that.

Let me reconsider. The first record establishes the expected field count. Subsequent records must match. If a record has a different count, return FieldCount { line: record_start_line, expected: first_count, found: current_count }.

Let me restructure the code to do this.

Actually, let me reconsider the whole structure to make it cleaner.

Let me reconsider: I'll parse one record at a time. Let me write a function `parse_record` that parses one record starting at `i`, returning the record, the new `i`, and the record start line.

Hmm, but the line counting needs to be shared. Let me use a struct or just pass around.

Actually, let me just inline it with a helper closure or a struct.

Let me use a struct `Parser`:

```rust
struct Parser<'a> {
    bytes: &'a [u8],
    i: usize,
    line: usize,
}
```

Hmm, but the field count check needs the first record's count. Let me handle that in the main function.

Let me rewrite:

```rust
pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    if n == 0 {
        return Ok(Vec::new());
    }
    
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut i = 0usize;
    let mut line: usize = 1;
    
    let mut expected_count: Option<usize> = None;
    
    loop {
        if i >= n {
            break;
        }
        let record_start_line = line;
        let mut record: Vec<String> = Vec::new();
        
        // Parse fields
        loop {
            // Parse one field starting at i.
            if i >= n {
                // This shouldn't happen because we always parse at least one field
                // before checking i >= n. Actually, let me think.
                // After a comma, we go back to the loop and parse another field.
                // If after a comma we hit EOF, that's a field with empty value.
                // Hmm, but can i >= n at the start of field parsing?
                // Let me think: after parsing a field, if bytes[i]==',', we do i+=1 and continue.
                // If that comma was the last char (i was n-1, now i=n), then next field parse starts at i=n.
                // That would be a trailing comma, e.g., "a,\n"? No wait.
                // Let me think about "a,". bytes=[a, ,]. n=2.
                // Parse field "a", comma at i=1, i=2. Continue.
                // Parse field at i=2. i>=n. Hmm.
                // What should "a," parse to? It's a record with fields "a" and "" (empty).
                // Then the record needs a terminator or EOF.
                // So at i=2>=n, we should parse an empty field and then EOF ends the record.
            }
            
            // Parse a field
            let field_start_line = line;
            let value = parse_field(bytes, &mut i, &mut line)?;
            record.push(value);
            
            // Check what's after the field
            if i >= n {
                break; // EOF - record ends
            }
            if bytes[i] == b',' {
                i += 1;
                continue;
            }
            if bytes[i] == b'\n' {
                line += 1;
                i += 1;
                break;
            }
            if bytes[i] == b'\r' {
                if i + 1 < n && bytes[i+1] == b'\n' {
                    line += 1;
                    i += 2;
                    break;
                } else {
                    return Err(CsvError::BadQuote { line });
                }
            }
            break;
        }
        
        // Field count check
        match expected_count {
            None => expected_count = Some(record.len()),
            Some(expected) => {
                if record.len() != expected {
                    return Err(CsvError::FieldCount { line: record_start_line, expected, found: record.len() });
                }
            }
        }
        
        records.push(record);
        
        if i >= n {
            break;
        }
    }
    
    Ok(records)
}
```

Wait, there's an issue with the trailing comma case. Let me trace "a,". bytes=[a, ,]. n=2. Outer loop i=0. Parse record. Inner loop: parse field at i=0. parse_field returns "a", i=1. Terminator check: bytes[1]=',', i=2, continue. Inner loop: parse field at i=2. i>=n=2. Hmm, parse_field at i=2... 

Let me think about parse_field. If i>=n, what should it return? An empty field. But actually, the issue is: after a comma, if we're at EOF, we have an empty field, and then EOF ends the record.

Let me handle this in parse_field: if i>=n at the start, return empty string. But wait, we need to be careful. Let me reconsider.

Actually, let me reconsider the structure. The issue is that after a comma, we might be at EOF. In that case, there's an empty field, and the record ends (EOF). Let me handle this.

Let me restructure the inner loop:

```rust
loop {
    // Parse one field starting at i.
    let value = parse_field(bytes, &mut i, &mut line)?;
    record.push(value);
    
    // Check what's after the field
    if i >= n {
        break; // EOF - record ends
    }
    if bytes[i] == b',' {
        i += 1;
        continue;
    }
    if bytes[i] == b'\n' {
        line += 1;
        i += 1;
        break;
    }
    if bytes[i] == b'\r' {
        if i + 1 < n && bytes[i+1] == b'\n' {
            line += 1;
            i += 2;
            break;
        } else {
            return Err(CsvError::BadQuote { line });
        }
    }
    break;
}
```

And parse_field:

```rust
fn parse_field(bytes: &[u8], i: &mut usize, line: &mut usize) -> Result<String, CsvError> {
    let n = bytes.len();
    if *i >= n {
        return Ok(String::new());
    }
    let field_start_line = *line;
    if bytes[*i] == b'"' {
        // Quoted field
        *i += 1; // skip opening quote
        let mut value = Vec::new();
        loop {
            if *i >= n {
                return Err(CsvError::UnclosedQuote { line: field_start_line });
            }
            if bytes[*i] == b'"' {
                if *i + 1 < n && bytes[*i+1] == b'"' {
                    value.push(b'"');
                    *i += 2;
                } else {
                    *i += 1;
                    break;
                }
            } else if bytes[*i] == b'\n' {
                *line += 1;
                value.push(b'\n');
                *i += 1;
            } else {
                value.push(bytes[*i]);
                *i += 1;
            }
        }
        // After closing quote, expect , or line break or EOF
        if *i < n && bytes[*i] != b',' && bytes[*i] != b'\n' && bytes[*i] != b'\r' {
            return Err(CsvError::BadQuote { line: *line });
        }
        Ok(String::from_utf8(value).unwrap())
    } else {
        // Unquoted field
        let mut value = Vec::new();
        loop {
            if *i >= n {
                break; // EOF
            }
            if bytes[*i] == b',' {
                break;
            }
            if bytes[*i] == b'\n' {
                break;
            }
            if bytes[*i] == b'\r' {
                if *i + 1 < n && bytes[*i+1] == b'\n' {
                    break; // line terminator
                } else {
                    value.push(b'\r');
                    *i += 1;
                    continue;
                }
            }
            if bytes[*i] == b'"' {
                return Err(CsvError::BadQuote { line: *line });
            }
            value.push(bytes[*i]);
            *i += 1;
        }
        Ok(String::from_utf8(value).unwrap())
    }
}
```

Wait, there's a subtle issue. In the unquoted field, when I break on `\n` or `\r\n` or `,`, the terminator handling is done in the caller. But for `\r` not followed by `\n`, I push it as part of the field. Good.

But wait, there's an issue with the `\r` handling in the caller. After parsing an unquoted field, if the field ended because of `\r\n`, then bytes[*i]=='\r'. The caller checks: bytes[*i]=='\r', and if next is '\n', it's a line terminator. Good.

But what if the unquoted field ended because of a `\r` not followed by `\n`? That can't happen because in that case I push `\r` to the field and continue. So the field only breaks on `,`, `\n`, `\r\n`, or EOF.

Hmm wait, but actually there's a subtle issue. Let me reconsider. In the unquoted field loop, when I hit `\r` followed by `\n`, I break without consuming. So bytes[*i]=='\r'. Then in the caller, I check bytes[*i]=='\r' and next is '\n', so line terminator. Good.

But what about a quoted field that ends and then there's a `\r` not followed by `\n`? Let me trace. After closing quote, caller checks bytes[*i]. If it's `\r` not followed by `\n`, caller returns BadQuote. Good, because after a closing quote, only `,` or line break or EOF is allowed.

Wait, but actually, let me reconsider. In parse_field for quoted fields, after the closing quote, I check `if *i < n && bytes[*i] != b',' && bytes[*i] != b'\n' && bytes[*i] != b'\r'`. This allows `\r` after the closing quote. Then the caller handles the `\r`. If `\r` is followed by `\n`, it's a line terminator. If not, BadQuote. Good.

Hmm, but actually there's a subtlety. Let me reconsider the case where after a closing quote we have `\r\n`. The parse_field check passes (bytes[*i]=='\r'). Then caller: bytes[*i]=='\r', next is '\n', line terminator. Good.

Now, let me reconsider the unclosed quote. `"abc` — bytes = [", a, b, c]. n=4. parse_field: bytes[0]='"', quoted. i=1. Value loop: i=1 'a', i=2 'b', i=3 'c', i=4. i>=n=4, return UnclosedQuote { line: 1 }. Good.

Now let me reconsider a tricky case. What about a quoted field spanning multiple lines? `"a\nb"`. bytes = [", a, \n, b, "]. n=5. parse_field: bytes[0]='"', quoted. i=1. Value loop: i=1 'a', i=2 '\n', line=2, push '\n', i=3. i=3 'b', i=4. i=4 '"', check next i=5>=n, so closing quote. i=5. Break. After closing quote: i=5>=n, no error. Value = "a\nb". Good. So a quoted field can contain `\n` and it increments the line counter.

Now let me reconsider the line counting for the error. "Lines are counted from 1, every \n included, also inside quoted fields." So my line counting inside quoted fields (incrementing on `\n`) is correct.

Let me reconsider the BadQuote line. "line is the line of that character". For a `"` inside an unquoted field, the line is the current line. For something after a closing quote, the line is the current line. My code uses `*line` which is the current line. Good.

Wait, but there's a subtlety. When does the line increment? On `\n`. So if the bad quote character is on line 3, `*line` should be 3. Let me make sure the line is incremented correctly.

Actually, let me reconsider. The line counter increments when we consume a `\n`. So when we're at a character, `*line` is the line of that character (assuming we've consumed all preceding `\n`). Let me verify.

At the start, line=1. If the first char is on line 1, line=1. Good. After consuming a `\n`, line becomes 2, and the next char is on line 2. Good.

Now, for the UnclosedQuote, the line is "where it starts". The field starts at `field_start_line`. Good.

Let me reconsider the FieldCount line. "line is where the record starts". I use `record_start_line`. Good.

Now, let me reconsider the write function.

```rust
pub fn write(records: &[Vec<String>]) -> String {
    let mut result = String::new();
    for record in records {
        for (idx, field) in record.iter().enumerate() {
            if idx > 0 {
                result.push(',');
            }
            if needs_quoting(field) {
                result.push('"');
                for c in field.chars() {
                    if c == '"' {
                        result.push_str("\"\"");
                    } else {
                        result.push(c);
                    }
                }
                result.push('"');
            } else {
                result.push_str(field);
            }
        }
        result.push('\n');
    }
    result
}

fn needs_quoting(s: &str) -> bool {
    s.contains(',') || s.contains('"') || s.contains('\r') || s.contains('\n')
}
```

This looks right. Let me double check: "A field is quoted only if it contains `,`, `"`, `\r` or `\n`, and then each `"` becomes `""`." Yes.

"Reading what `write` produced gives the same records." Let me verify. If a field contains `,`, `"`, `\r`, or `\n`, it's quoted. Otherwise, it's written as-is. When reading, an unquoted field is read until `,`, `\n`, `\r\n`, or EOF. Since the unquoted field doesn't contain any of these, it's read correctly. A quoted field is read correctly. Good.

Wait, but there's a subtlety. What if a field contains `\r` but not `\n`? It's quoted. When reading, the quoted field is read until the closing quote. Good.

What if a field is empty? It doesn't contain any special char, so it's written as-is (empty). When reading, an empty field is read as empty. Good.

Now, let me reconsider the parse function for edge cases.

Edge case: What about a record that's just a comma, `,`? bytes = [,]. n=1. Outer loop i=0. Parse record. Inner loop: parse field at i=0. bytes[0]=',', unquoted. Field loop: i=0, bytes[0]=',', break. value="". record=[""]. Terminator check: bytes[0]=',', i=1, continue. Inner loop: parse field at i=1. i>=n=1, parse_field returns "". record=["",""]. Terminator check: i=1>=n, break. Push ["",""]. expected_count = Some(2). i=1>=1, break outer. Result: [["",""]]. 

Hmm, is that right? `,` is a record with two empty fields. Yes, I think that's correct.

Edge case: `""`. bytes = [", "]. n=2. Outer loop i=0. Parse record. Inner loop: parse field at i=0. bytes[0]='"', quoted. i=1. Value loop: i=1, bytes[1]='"', check next i=2>=n, closing quote. i=2. Break. After closing quote: i=2>=n, no error. value="". record=[""]. Terminator check: i=2>=n, break. Push [""]. expected_count=Some(1). i=2>=2, break. Result: [[""]]. 

So `""` parses to [[""]]. And write([[""]]) = "\n". Reading "\n" gives [[""]]. Consistent. Good.

Edge case: `""""`. bytes = [", ", ", "]. n=4. Outer loop i=0. parse field at i=0. bytes[0]='"', quoted. i=1. Value loop: i=1, bytes[1]='"', check next i=2, bytes[2]='"', so escaped quote. value='"', i=3. i=3, bytes[3]='"', check next i=4>=n, closing quote. i=4. Break. value=`"`. record=["\""]. Terminator: i=4>=n, break. Push ["\""]. Result: [["\""]]. 

And write([["\""]]) = `""""\n`. Reading `""""` gives [`"`]. Consistent. Good.

Now let me reconsider a potential issue with the FieldCount check and the record start line. Let me re-examine.

Actually, wait. Let me reconsider the case where a record has a quoted field spanning multiple lines, and then a FieldCount error. The record_start_line should be where the record starts, which is correct.

Let me also reconsider: the FieldCount error should be the "first" error. So if there's a BadQuote and then a FieldCount, the BadQuote should be reported. My code returns errors as soon as it encounters them, so the first error is reported. Good.

But wait, there's a subtlety. The FieldCount check happens after parsing a record. But what if the record itself has an error (like BadQuote)? Then parse_field returns the error before we get to the FieldCount check. So the first error is reported. Good.

Hmm, but actually, let me reconsider. Consider a text where the first record is fine (2 fields), and the second record has a BadQuote in the middle. The BadQuote is reported. Good. But what if the second record has a FieldCount issue AND the third record has a BadQuote? The FieldCount is reported first (it's encountered first). Good.

Now, let me reconsider the line counting more carefully. Let me re-examine the requirement: "Lines are counted from 1, every \n included, also inside quoted fields."

So every `\n` increments the line counter, whether inside or outside quoted fields. My code does this. Good.

Let me now reconsider a tricky case for the BadQuote line number. Consider:
```
a"b
c
```
bytes = [a, ", b, \n, c, \n]. n=6. Outer loop i=0. Parse record. parse field at i=0. bytes[0]='a', unquoted. Field loop: i=0 'a', i=1, bytes[1]='"', return BadQuote { line: 1 }. So the bad quote is on line 1. Good.

Now consider:
```
a
b"c
```
bytes = [a, \n

Time is up. Stop thinking and write the final answer now.