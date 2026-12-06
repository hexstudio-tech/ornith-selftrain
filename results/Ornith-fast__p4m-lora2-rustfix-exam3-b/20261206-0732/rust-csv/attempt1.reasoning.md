Let me analyze this task carefully.

I need to implement a CSV parser and writer in Rust. Let me understand the requirements.

## Reading (`parse`)

`parse(text) -> Result<Vec<Vec<String>>, CsvError>`

### Records
- Records end with `\n` or `\r\n`.
- A final line break does not start a new record.
- An empty text has no records.
- An empty line in the middle (or at the start) is a record with one empty field.

### Fields
- Fields are separated by `,`.
- A field that starts with `"` is quoted:
  - it ends at the next `"` that is not followed by another `"`;
  - `""` inside it is one `"`;
  - commas and line breaks inside it are part of the value.
- A `\r` that is not followed by `\n` is an ordinary character.

### Errors (the first one in the text)
- `UnclosedQuote { line }`: a quoted field never ends; `line` is where it starts.
- `BadQuote { line }`: a `"` inside a field that does not start with `"`, or something other than `,` or a line break right after the closing `"`; `line` is the line of that character.
- `FieldCount { line, expected, found }`: a record does not have as many fields as the first one; `line` is where the record starts.

Lines are counted from 1, every `\n` included, also inside quoted fields.

## Writing (`write`)

`write(records) -> String`

- `write` puts every record on its own line ending with `\n`.
- A field is quoted only if it contains `,`, `"`, `\r` or `\n`, and then each `"` becomes `""`.
- Reading what `write` produced gives the same records.

## `CsvError`

- standard error comparable with `==`.
- prints as `line 3: unclosed quote`, `line 2: bad quote` and `line 4: expected 3 fields, found 2`.

So I need to implement `Display` for `CsvError`.

Let me think about the `std::error::Error` trait too. The task says "standard error comparable with `==`". So it needs `PartialEq`. It says "standard error" which implies it should implement `std::error::Error`. Let me add that.

Let me now think about the parsing algorithm.

I'll parse character by character, tracking the current line number.

Let me think about the structure. I'll iterate through the text, building up records and fields.

Let me define a state machine:
- We're reading a record.
- Within a record, we're reading a field.
- A field can be:
  - unquoted: reads until `,` or line break
  - quoted: starts with `"`, reads until closing `"`

Let me think about line counting. Lines are counted from 1, every `\n` included, also inside quoted fields. So when I encounter a `\n`, I increment the line counter.

Let me think about the `\r\n` handling. Records end with `\n` or `\r\n`. A `\r` that is not followed by `\n` is an ordinary character.

So when a field ends (either unquoted field ending at `\n`, or quoted field ending at closing `"`), if the next character is `\r` followed by `\n`, we consume both as the record terminator. If it's just `\n`, we consume that.

Wait, let me reconsider. Let me think about how unquoted fields end.

An unquoted field ends at `,` or a line break. When we hit a line break, we need to determine if it's `\r\n` or just `\n` or `\r` alone.

Hmm, let me think about the record terminator logic.

Actually, let me think about this more carefully with a state machine.

Let me use an index-based approach over the bytes (or chars). Since CSV is typically ASCII, but fields can contain Unicode. Let me use chars to be safe. Actually, let me use bytes for line counting simplicity... no, let me use chars since the output is `Vec<Vec<String>>`.

Wait, but `\r` and `\n` are single chars. Let me use `chars()`.

Let me think about the algorithm:

```
fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let n = chars.len();
    let mut line = 1usize;
    let mut records: Vec<Vec<String>> = Vec::new();
    
    // We need to handle the case where the text is empty or ends without a newline.
    
    while i < n {
        // Start of a new record
        let record_start_line = line;
        let mut record: Vec<String> = Vec::new();
        
        // Read the first field
        // ... 
    }
}
```

Hmm, this is getting complex. Let me think about a cleaner approach.

Let me think about reading a single field given the current position.

Actually, let me think about the structure differently. Let me read field by field.

Let me write a helper that reads one field starting at position `i`, returning the field value, the new position, and possibly an error.

But I need to track line numbers. Let me have a function that reads a field and updates the line counter.

Actually, let me think about the overall flow:

1. If text is empty, return `Ok(vec![])`.
2. Otherwise, read records until we run out of text.

For each record:
- Read fields separated by commas.
- The record ends at a line break (or end of text).

Let me think about reading a field:

```
fn read_field(chars, &mut i, &mut line) -> Result<String, CsvError> {
    if chars[i] == '"' {
        // quoted field
        let start_line = line;
        i += 1; // skip opening quote
        let mut value = String::new();
        loop {
            if i >= n {
                return Err(UnclosedQuote { line: start_line });
            }
            if chars[i] == '"' {
                if i + 1 < n && chars[i+1] == '"' {
                    value.push('"');
                    i += 2;
                } else {
                    i += 1; // skip closing quote
                    break;
                }
            } else if chars[i] == '\n' {
                line += 1;
                value.push('\n');
                i += 1;
            } else if chars[i] == '\r' {
                // Could be \r\n or lone \r
                if i + 1 < n && chars[i+1] == '\n' {
                    line += 1;
                    value.push('\r');
                    value.push('\n');
                    i += 2;
                } else {
                    value.push('\r');
                    i += 1;
                }
            } else {
                value.push(chars[i]);
                i += 1;
            }
        }
        // After closing quote, next char must be , or line break or end
        if i < n && chars[i] != ',' && chars[i] != '\n' && !(chars[i] == '\r' && i+1 < n && chars[i+1] == '\n') {
            return Err(BadQuote { line });
        }
        Ok(value)
    } else {
        // unquoted field
        let mut value = String::new();
        loop {
            if i >= n {
                break;
            }
            if chars[i] == ',' {
                break;
            }
            if chars[i] == '\n' {
                break;
            }
            if chars[i] == '"' {
                return Err(BadQuote { line });
            }
            if chars[i] == '\r' {
                // lone \r is ordinary character
                value.push('\r');
                i += 1;
            } else {
                value.push(chars[i]);
                i += 1;
            }
        }
        Ok(value)
    }
}
```

Wait, but there's a subtlety with line counting in unquoted fields. When we break out of the unquoted field loop at `\n`, we haven't incremented the line yet. The line increment happens when we process the record terminator.

Hmm, let me reconsider. Let me think about where line increments happen.

Actually, let me reconsider the whole approach. Let me think about the record terminator handling.

When we finish reading a field (either unquoted ending at `,`/`\n`/EOF, or quoted ending at `"`):
- If the field was unquoted and ended at `\n`: this `\n` is the record terminator. We need to consume it (and optional preceding `\r`).
- If the field was unquoted and ended at `,`: there's another field coming.
- If the field was unquoted and ended at EOF: record ends.
- If the field was quoted and ended at `"`: the next char must be `,` or line break or EOF.

Let me restructure. Let me read a full record.

Actually, let me think about it as: read fields, and after each field, look at the next character to decide what to do.

Let me reconsider. I think the cleanest is:

```
while i < n {
    let record_start_line = line;
    let mut record = Vec::new();
    
    loop {
        // read one field
        let field = read_field(...)?;
        record.push(field);
        
        // now check what's next
        if i >= n {
            // EOF, record ends
            break;
        }
        if chars[i] == ',' {
            i += 1;
            // continue to next field
            continue;
        }
        if chars[i] == '\n' {
            // record terminator
            line += 1;
            i += 1;
            break;
        }
        if chars[i] == '\r' {
            if i + 1 < n && chars[i+1] == '\n' {
                line += 1;
                i += 2;
            } else {
                // lone \r... hmm
            }
            break;
        }
        // This shouldn't happen for unquoted fields (they'd break at , or \n),
        // but for quoted fields it would be a BadQuote error.
    }
    records.push(record);
}
```

Wait, there's an issue. For unquoted fields, `read_field` breaks at `,`, `\n`, or EOF. So after reading an unquoted field, the next char is `,`, `\n`, or EOF. Good.

For quoted fields, `read_field` ends at `"` and then checks that the next char is `,`, `\n`, or EOF (or `\r\n`). If not, it's a BadQuote error. So after reading a quoted field, the next char is `,`, `\n`, EOF, or `\r`.

Hmm wait, but for the quoted case, I need to handle the `\r\n` check in `read_field`. Let me reconsider.

Actually, let me reconsider the BadQuote check for quoted fields. After the closing `"`, the next char must be `,` or a line break or EOF. A line break is `\n` or `\r\n`. So:
- `chars[i] == ','`: OK
- `chars[i] == '\n'`: OK
- `chars[i] == '\r' && chars[i+1] == '\n'`: OK
- else: BadQuote

Let me put that check in `read_field` for the quoted case.

Now, the lone `\r` case. If after a quoted field's closing `"` we have a lone `\r` (not followed by `\n`), that's a BadQuote error. But wait, the spec says "A `\r` that is not followed by `\n` is an ordinary character." Hmm, but for quoted fields, after the closing quote, a `\r` would be... let me re-read.

"`BadQuote { line }`: a `"` inside a field that does not start with `"`, or something other than `,` or a line break right after the closing `"`".

So after the closing `"`, anything that's not `,` or a line break is a BadQuote. A lone `\r` is "an ordinary character", so it's not a line break, hence it would be a BadQuote. OK.

But wait, in the record terminator handling for unquoted fields, what about a lone `\r`? Let me think. An unquoted field reads until `,`, `\n`, or EOF. A lone `\r` is an ordinary character, so it would be included in the unquoted field value, not terminate the field. So an unquoted field can contain a lone `\r`.

Hmm, but then how does a record end with a lone `\r`? It doesn't—records end with `\n` or `\r\n`. A lone `\r` is just part of the field.

OK so let me reconsider. In the record terminator handling, after reading a field:
- If next is `,`: next field.
- If next is `\n`: record terminator, consume `\n`, increment line.
- If next is `\r\n`: record terminator, consume both, increment line.
- If next is EOF: record ends.
- Otherwise: shouldn't happen (for unquoted fields). For quoted fields, this is caught in read_field as BadQuote.

Wait, but actually, can an unquoted field be followed by a lone `\r`? No, because the unquoted field would have consumed the `\r` as part of its value (since lone `\r` is ordinary). So after an unquoted field, the next char is `,`, `\n`, or EOF.

Hmm, but what about a field that is just `\r`? Like a record that's just `\r\n`? Let me think. If the text is `\r\n`, then... wait, that's a record terminator with no content before it. Let me think.

Actually, let me reconsider. Let me think about the record reading loop again.

Let me reconsider: the outer loop reads records. Each record starts at position `i`. We read fields until we hit a record terminator or EOF.

But there's a subtle issue: what if a record is empty (empty line)? An empty line is a record with one empty field. So if we're at a `\n` at the start of a record, we read one empty field and then the `\n` terminates the record.

Let me trace: text = `\n`. chars = `['\n']`. i=0, line=1.
- Outer loop: i=0 < 1.
- record_start_line = 1.
- Inner loop:
  - read_field at i=0. chars[0] = '\n', not '"', so unquoted field. Loop: chars[0] == '\n', break. value = "". record = [""].
  - Check next: i=0 < n. chars[0] == '\n'. Record terminator. line += 1 → line=2. i += 1 → i=1. break.
- records.push([""]).
- Outer loop: i=1, not < 1. Exit.
- Return Ok([[""]]).

Good, that's one record with one empty field.

Now text = "" (empty). chars = []. i=0, n=0. Outer loop: i=0 not < 0. Exit. Return Ok([]). Good.

Now text = "a,b\n". chars = ['a',',','b','\n']. i=0, line=1.
- Outer loop: i=0 < 4.
- record_start_line = 1.
- Inner loop:
  - read_field at i=0: unquoted. reads 'a', then ',' breaks. value="a". record=["a"].
  - Check next: chars[1]==','. i += 1 → i=2. continue.
  - read_field at i=2: unquoted. reads 'b', then '\n' breaks. value="b". record=["a","b"].
  - Check next: chars[3]=='\n'. Record terminator. line=2, i=4. break.
- records.push(["a","b"]).
- Outer loop: i=4 not < 4. Exit.
- Return Ok([["a","b"]]).

Good.

Now let me think about the FieldCount error. The first record determines the expected field count. Subsequent records must match.

```
let mut expected: Option<usize> = None;
...
// after reading a record:
match expected {
    None => expected = Some(record.len()),
    Some(exp) => {
        if record.len() != exp {
            return Err(FieldCount { line: record_start_line, expected: exp, found: record.len() });
        }
    }
}
```

Wait, but the error should be the first one in the text. Since we process records in order, the first FieldCount error encountered is the first one. Good.

But wait, I need to be careful about the order of error checking. Let me re-read: "Errors, the first one in the text". So we report the first error encountered when scanning left to right. Since we scan records in order and fields left to right, the first error we hit is the first one. Good.

Now, let me reconsider the line counting for errors.

For `UnclosedQuote { line }`: `line` is where it starts. The quote starts at some position; the line is the line number at that position. So I need to track the line number when I encounter the opening `"`.

For `BadQuote { line }`: `line` is the line of that character. So the line number at the position of the `"` (for the "inside a field" case) or the position of the bad character after the closing quote.

For `FieldCount { line }`: `line` is where the record starts.

Let me make sure I track line numbers correctly.

Let me reconsider the line counting. Lines are counted from 1, every `\n` included, also inside quoted fields. So the line counter increments whenever we consume a `\n`.

Let me reconsider my `read_field` for quoted fields. I increment line when I consume a `\n` inside the quoted field. Good. And for the record terminator `\n`, I increment line in the outer loop. Good.

Now, for the `UnclosedQuote` error: when I encounter a `"` that starts a quoted field, I record the current line. If I reach EOF without finding the closing quote, I return `UnclosedQuote { line: start_line }`.

Wait, but I need to detect the opening quote. In my `read_field`, I check `if chars[i] == '"'`. At that point, `line` is the line of the opening quote. Good.

Hmm, but there's a subtlety. What if the opening quote is on a different line than where EOF is? The `line` should be where the quote starts, which is what I record. Good.

Let me now reconsider the BadQuote case for `"` inside an unquoted field. In `read_field`, for unquoted fields, if I encounter a `"`, I return `BadQuote { line }` where `line` is the current line. Good.

Let me reconsider the BadQuote case for something other than `,` or line break after the closing `"`. In `read_field`, for quoted fields, after the closing `"`, I check the next char. If it's not `,`, `\n`, or `\r\n`, I return `BadQuote { line }`. The `line` here is the current line (after consuming the closing quote, which might have incremented the line if... no, the closing quote doesn't increment the line). Actually, the line at the position of the bad character. Let me think.

Hmm, after the closing `"`, the next char is the bad character. The line number at that position. Since consuming the closing `"` doesn't change the line, and I haven't consumed the bad char yet, `line` is the line of the bad char (assuming the bad char is on the same line as the closing quote, which it is unless... well, the bad char is right after the closing quote, so same line). Actually wait, could the closing quote be at the end of a line and the bad char on the next line? No, because if the bad char were a `\n`, that would be a valid line break. So the bad char is on the same line as the closing quote. Good.

Wait, but actually, let me reconsider. What if after the closing quote there's a `\r` that's part of `\r\n`? That's a valid line break. What if it's a lone `\r`? Then it's a bad character (not `,` or line break), so BadQuote. And the line is the current line. Good.

Let me now also handle: what if the closing quote is immediately followed by EOF? That's fine, no error. The record just ends.

Let me reconsider the case where a quoted field is the last field and is followed by EOF. E.g., text = `"a"`. chars = ['"','a','"']. i=0, line=1.
- Outer loop: i=0 < 3.
- Inner loop:
  - read_field at i=0: chars[0]=='"'. Quoted. start_line=1. i += 1 → i=1. Loop: chars[1]='a', push. i=2. chars[2]=='"'. i+1=3 not < 3, so no more. i += 1 → i=3. break. Check next: i=3 not < 3. OK. value="a". record=["a"].
  - Check next: i=3 not < 3. EOF. break.
- records.push(["a"]).
- Return Ok([["a"]]).

Good.

Now let me think about a tricky case: `""`. chars = ['"','"']. i=0, line=1.
- Outer loop: i=0 < 2.
- Inner loop:
  - read_field at i=0: chars[0]=='"'. Quoted. start_line=1. i += 1 → i=1. Loop: chars[1]=='"'. i+1=2 not < 2. So i += 1 → i=2. break. Check next: i=2 not < 2. OK. value="". record=[""].
  - Check next: i=2 not < 2. EOF. break.
- records.push([""]).
- Return Ok([[""]]).

So `""` is a record with one empty field (a quoted empty field). Good.

Now `""""` (four quotes). chars = ['"','"','"','"']. 
- read_field at i=0: quoted. i=1. Loop: chars[1]=='"'. i+1=2 < 4 and chars[2]=='"'. So push '"', i += 2 → i=3. Loop: chars[3]=='"'. i+1=4 not < 4. i += 1 → i=4. break. value=`"`. Check next: i=4 not < 4. OK. record=["\""].
- Return Ok([["\""]]).

So `""""` is a record with one field containing a single `"`. Good.

Now let me think about the write function.

```
fn write(records: &[Vec<String>]) -> String {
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
                        out.push('"');
                        out.push('"');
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

fn needs_quoting(s: &str) -> bool {
    s.contains(',') || s.contains('"') || s.contains('\r') || s.contains('\n')
}
```

Wait, but there's a subtlety. The spec says "A field is quoted only if it contains `,`, `"`, `\r` or `\n`". So those are the only triggers. Good.

But wait, what about a field that contains `\r` but not `\n`? We quote it. And when reading, a quoted field with `\r` (lone) is fine. Good.

Let me double check the round-trip property. "Reading what `write` produced gives the same records."

Let me verify: write produces fields quoted only when needed, with `""` for embedded quotes, and records separated by `\n`. Reading should reproduce the same records. This should work with my parser.

Let me now reconsider some edge cases in the parser.

Edge case: A field that starts with `"` but the quote is not at the start of the field. E.g., `a"b`. The field starts with `a`, so it's unquoted. Then we encounter `"` inside, which is a BadQuote. Let me trace.

text = `a"b`. chars = ['a','"','b']. i=0, line=1.
- Outer loop: i=0 < 3.
- Inner loop:
  - read_field at i=0: chars[0]='a', not '"'. Unquoted. Loop: chars[0]='a', push. i=1. chars[1]=='"'. Return BadQuote { line: 1 }.

Good.

Edge case: `"a"b`. chars = ['"','a','"','b']. i=0, line=1.
- read_field at i=0: quoted. i=1. Loop: chars[1]='a', push. i=2. chars[2]=='"'. i+1=3 < 4, chars[3]='b' != '"'. So i += 1 → i=3. break. value="a". Check next: chars[3]='b'. Not ',' or line break. Return BadQuote { line: 1 }.

Good.

Edge case: `"a""b`. chars = ['"','a','"','"','b']. 
- read_field at i=0: quoted. i=1. Loop: chars[1]='a', push. i=2. chars[2]=='"'. i+1=3 < 5, chars[3]=='"'. So push '"', i += 2 → i=4. Loop: chars[4]='b', push. i=5. i >= n (5). Return UnclosedQuote { line: 1 }.

Hmm, is that right? `"a""b` — let me parse. Opening quote. Then 'a'. Then `""` is an escaped quote → `"`. Then 'b'. Then EOF. So the quote is never closed. UnclosedQuote. Yes, correct.

Edge case: `"a"","`. chars = ['"','a','"','"',' ',',','"']. Let me parse. Opening quote. 'a'. `""` → `"`. Then `"` closes. Then `,`. Then opening quote. ... EOF. Hmm wait let me recount.

Actually let me not overcomplicate. Let me just make sure the algorithm is correct.

Let me reconsider the line counting more carefully. The spec says "Lines are counted from 1, every `\n` included, also inside quoted fields."

So the line counter starts at 1 and increments on every `\n` consumed. Let me make sure I increment in all the right places:
1. Inside a quoted field, when consuming a `\n`.
2. As a record terminator, when consuming a `\n` (or the `\n` part of `\r\n`).

Let me double-check: in the outer loop, when I hit `\n` as a record terminator, I increment line. When I hit `\r\n`, I increment line once (for the `\n`). Good.

But wait, there's a subtle issue. What about a `\r` inside a quoted field that's followed by `\n`? I consume both and increment line once. Good. And a lone `\r` inside a quoted field? I push it and don't increment line. Good.

Now, let me reconsider: in the outer loop, after reading an unquoted field that ended at `\n`, I check `chars[i] == '\n'` and increment. But what if the unquoted field ended at EOF? Then `i >= n` and I break without incrementing. Good.

Let me reconsider the `\r\n` handling in the outer loop. After reading a field, if `chars[i] == '\r'` and `chars[i+1] == '\n'`, I consume both and increment line. But when would `chars[i] == '\r'` here? For a quoted field, after the closing quote, `\r\n` is a valid terminator. For an unquoted field, the `\r` would have been consumed as part of the field value (since lone `\r` is ordinary), so the unquoted field wouldn't end at `\r`. Wait, unless... hmm.

Actually wait. Let me reconsider. An unquoted field ends at `,`, `\n`, or EOF. It does NOT end at `\r` (since `\r` is ordinary). So after an unquoted field, the next char is `,`, `\n`, or EOF. So in the outer loop, for unquoted fields, `chars[i]` is never `\r` (unless it's `\r\n`? No, because the unquoted field would have consumed the `\r`).

Hmm wait, that's not right either. Let me reconsider. If the text is `a\r\n`, the unquoted field reads 'a', then hits `\r`. Since `\r` is ordinary (not `,`, `\n`, or EOF), it's pushed to the value. Then `\n` is hit, which breaks the field. So value = "a\r". Then in the outer loop, chars[i] = '\n', record terminator. So the `\r` is part of the field value, and the `\n` terminates the record.

Wait, that doesn't seem right. Let me reconsider. `a\r\n` — is this a record `["a\r"]`? Or `["a"]`?

Hmm. The `\r\n` is a record terminator. But the unquoted field `a\r` — wait, the `\r` is before the `\n`. Let me re-trace.

text = `a\r\n`. chars = ['a', '\r', '\n']. i=0, line=1.
- read_field at i=0: unquoted. Loop: chars[0]='a', push. i=1. chars[1]='\r'. Is it ','? No. '\n'? No. '"'? No. So it's '\r', push '\r'. i=2. chars[2]='\n'. Break. value = "a\r". record=["a\r"].
- Check next: chars[2]='\n'. Record terminator. line=2, i=3. break.
- records.push(["a\r"]).

So `a\r\n` gives `["a\r"]`. Is that correct?

Hmm, the spec says "A `\r` that is not followed by `\n` is an ordinary character." So `\r` followed by `\n` is NOT an ordinary character—it's part of the line break. But in my parsing, the unquoted field consumed the `\r` as ordinary because it only checks for `,`, `\n`, `"`, and treats everything else as ordinary.

Wait, this is a problem. Let me reconsider.

The issue: for an unquoted field, when I encounter a `\r`, I should check if it's followed by `\n`. If so, is the `\r` part of the field or part of the line break?

Hmm. Let me re-read the spec.

"Records end with `\n` or `\r\n`."
"A `\r` that is not followed by `\n` is an ordinary character."

So a `\r` followed by `\n` is part of the record terminator (`\r\n`). A `\r` not followed by `\n` is ordinary.

So for `a\r\n`, the `\r\n` is the record terminator, and the field is `a`. So the record should be `["a"]`.

But my parser gives `["a\r"]`. That's wrong.

Hmm, wait. Let me reconsider. Actually, is `a\r\n` a record with field `a`? Let me think about what "records end with `\n` or `\r\n`" means. The record `a` ends with `\r\n`. So the field value is `a`, and the terminator is `\r\n`.

So I need to handle the `\r\n` case in unquoted fields too. When an unquoted field encounters a `\r`, I should check if it's followed by `\n`. If so, the `\r\n` is the record terminator, and the field ends (without including the `\r`).

Wait, but then what about a lone `\r` in an unquoted field? Like `a\rb\n`. The `\r` is not followed by `\n` (it's followed by 'b'), so it's ordinary. The field is `a\rb`. Then `\n` terminates. So `["a\rb"]`.

And `a\r\n` — the `\r` is followed by `\n`, so it's part of the terminator. The field is `a`. So `["a"]`.

Hmm, so I need to modify the unquoted field reading to handle `\r\n` as a terminator.

Let me reconsider. In the unquoted field loop:
- If chars[i] == ',': break (field separator).
- If chars[i] == '\n': break (record terminator, just `\n`).
- If chars[i] == '\r' and chars[i+1] == '\n': break (record terminator, `\r\n`).
- If chars[i] == '"': BadQuote.
- Else: push chars[i].

Wait, but if I break at `\r\n`, then the `\r` is not consumed by the field. Then in the outer loop, I need to handle the `\r\n` terminator.

Let me reconsider. Actually, let me reconsider whether the unquoted field should break at `\r\n` or consume the `\r`.

Option A: The unquoted field breaks at `\r` if followed by `\n` (treating `\r\n` as terminator). Then the outer loop consumes `\r\n`.

Option B: The unquoted field consumes the `\r` as ordinary, then breaks at `\n`. But then the field includes the `\r`, which is wrong per my analysis.

Wait, let me reconsider. Is `a\r\n` really `["a"]`?

Let me think about the write function. If I write `["a"]`, I get `a\n`. If I write `["a\r"]`, I get `a\r\n` (since `\r` triggers quoting... wait, no).

Hmm, `["a\r"]` — the field `a\r` contains `\r`, so it needs quoting. So write would produce `"a\r"\n`. Reading that: quoted field, value `a\r`. So `["a\r"]`. Round-trips.

But what about `["a"]`? write produces `a\n`. Reading: unquoted field `a`, then `\n` terminator. So `["a"]`.

Now, the question is: does `a\r\n` parse to `["a"]` or `["a\r"]`?

The spec says records end with `\n` or `\r\n`. So `a\r\n` is a record `a` ending with `\r\n`. So it should be `["a"]`.

But wait, is that consistent? Let me reconsider. If `a\r\n` is `["a"]`, then the `\r\n` is consumed as the terminator. Good.

But then, how do we ever get a field with a lone `\r`? We'd need `a\r` at the end of the text (no `\n` after), or `a\rb\n` (where `\r` is followed by `b`).

Hmm, wait. Let me reconsider. Actually, I realize the subtlety. Let me re-read very carefully.

"Fields are separated by `,`. A field that starts with `"` is quoted: it ends at the next `"` that is not followed by another `"`; `""` inside it is one `"`; commas and line breaks inside it are part of the value. A `\r` that is not followed by `\n` is an ordinary character."

So for quoted fields, "commas and line breaks inside it are part of the value". A line break inside a quoted field is `\n` or `\r\n`. So inside a quoted field, `\r\n` is part of the value (as `\r\n`), and `\n` is part of the value.

For unquoted fields, the field ends at `,` or a line break. A line break is `\n` or `\r\n`. So an unquoted field ends at `\n` or `\r\n`.

And "A `\r` that is not followed by `\n` is an ordinary character." This applies to unquoted fields (and generally). So in an unquoted field, a lone `\r` is part of the value.

So for `a\r\n`: the unquoted field is `a`, and `\r\n` is the line break terminator. So `["a"]`.

For `a\r`: the unquoted field is `a\r` (lone `\r` is ordinary), and there's no line break, so it's the end of text. So `["a\r"]`.

OK so I need to fix the unquoted field reading to break at `\r\n` (treating it as a line break).

Let me reconsider. Actually, let me reconsider whether the `\r` should be consumed or not.

If the unquoted field breaks at `\r` (when followed by `\n`), then the `\r` is not in the field value. Then the outer loop needs to consume the `\r\n` as the terminator.

Alternatively, the unquoted field could break at `\n` and the outer loop handles both `\n` and `\r\n`.

Hmm, let me think about which is cleaner. Let me have the unquoted field break at `\n` only (not at `\r`), but... no wait, that would include the `\r` in the field.

Let me reconsider. Let me have the unquoted field break at:
- `,` → separator
- `\n` → terminator (consume `\n` in outer loop)
- `\r` followed by `\n` → terminator (consume `\r\n` in outer loop)
- EOF → end
- `"` → BadQuote
- else → push

Wait, but if I break at `\r` (followed by `\n`), then the field value doesn't include the `\r`. Good. And the outer loop consumes the `\r\n`.

But hold on, there's still the question of the lone `\r`. If the unquoted field encounters a lone `\r` (not followed by `\n`), it pushes it as ordinary. Good.

Let me re-trace `a\r\n` with this logic:
- read_field at i=0: unquoted. chars[0]='a', push. i=1. chars[1]='\r', chars[2]='\n'. So break (terminator). value="a". record=["a"].
- Check next: chars[1]='\r', chars[2]='\n'. Record terminator. line=2, i=3. break.
- records.push(["a"]).



Now let me reconsider the quoted field handling of `\r\n`. Inside a quoted field, `\r\n` is part of the value. So I should push both `\r` and `\n` and increment line once. Let me make sure my quoted field handling does that.

In my quoted field loop:
- If chars[i] == '"': check for `""` or closing.
- If chars[i] == '\n': push '\n', increment line, i += 1.
- If chars[i] == '\r': if chars[i+1] == '\n', push both, increment line, i += 2.

Time is up. Stop thinking and write the final answer now.