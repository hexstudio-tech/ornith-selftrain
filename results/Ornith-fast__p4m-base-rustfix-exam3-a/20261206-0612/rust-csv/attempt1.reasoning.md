Let me analyze this task carefully.

I need to implement a CSV parser and writer in Rust.

## Reading (`parse`)

Records end with `\n` or `\r\n`. A final line break does not start a new record; an empty text has no records. An empty line in the middle (or at the start) is a record with one empty field.

Fields are separated by `,`. A field that starts with `"` is quoted: it ends at the next `"` that is not followed by another `"`; `""` inside it is one `"`; commas and line breaks inside it are part of the value. A `\r` that is not followed by `\n` is an ordinary character.

Errors, the first one in the text:
- `UnclosedQuote { line }`: a quoted field never ends; `line` is where it starts;
- `BadQuote { line }`: a `"` inside a field that does not start with `"`, or something other than `,` or a line break right after the closing `"`; `line` is the line of that character;
- `FieldCount { line, expected, found }`: a record does not have as many fields as the first one; `line` is where the record starts.

Lines are counted from 1, every `\n` included, also inside quoted fields.

## Writing (`write`)

`write` puts every record on its own line ending with `\n`. A field is quoted only if it contains `,`, `"`, `\r` or `\n`, and then each `"` becomes `""`. Reading what `write` produced gives the same records.

`CsvError` is a standard error comparable with `==`. It prints as `line 3: unclosed quote`, `line 2: bad quote` and `line 4: expected 3 fields, found 2`.

Let me think about the implementation.

### Writing

```rust
pub fn write(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for record in records {
        let mut first = true;
        for field in record {
            if !first {
                out.push(',');
            }
            first = false;
            if field.contains(',') || field.contains('"') || field.contains('\r') || field.contains('\n') {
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
```

Wait, but the spec says "A field is quoted only if it contains `,`, `"`, `\r` or `\n`". So I need to quote if it contains any of these. Let me use a helper.

### Reading

Let me think carefully about the parsing.

I'll iterate through the text character by character, tracking the line number.

Actually, let me think about the structure. I'll process the text into records and fields.

Let me think about how to track line numbers. Lines are counted from 1, every `\n` included, also inside quoted fields.

Let me write a state machine.

Let me think about the approach. I'll scan through the text. I'll track:
- `line`: current line number (starts at 1)
- Position in the text.

Let me think about the parsing algorithm.

Actually, let me think of it as reading fields within records within lines.

Let me define a cursor over chars. I'll use an iterator over bytes or chars. Since CSV is about characters, and quotes/commas are ASCII, I could work with chars. But `\r` and `\n` are ASCII too. Let me work with chars to be safe with Unicode.

Actually, let me work with a `Chars` iterator.

Let me think about the state machine for a single line.

Hmm, but quoted fields can span multiple lines. Let me think.

Let me think of the overall structure:

```
parse(text):
    records = []
    line = 1
    chars = text.chars()
    if text is empty: return []
    
    // We need to detect if there's actual content.
```

Let me think about how to handle the "empty text has no records" and "final line break does not start a new record".

Let me think of an approach where I read records one at a time.

Actually, let me think about reading a record. A record is a sequence of fields separated by commas, terminated by a line break (`\n` or `\r\n`) or end of text.

But a field can be quoted and span multiple line breaks.

Let me think about the state machine more carefully.

I'll maintain:
- `line`: the current line number.
- A char iterator.

Let me write a function that reads one record.

Actually, let me think about the whole thing as a character-by-character scan with a state machine.

States:
- `StartOfRecord`: beginning of a record, about to read a field.
- `InField`: reading an unquoted field.
- `InQuotedField`: reading a quoted field.
- `AfterQuote`: we've just seen the closing quote of a quoted field, expecting `,` or line break or EOF.
- `AfterComma`: we've seen a comma, about to read next field.

Let me think about line tracking. Line starts at 1. Each `\n` increments line. But wait, when we have `\r\n`, we increment line once (for the `\n`). The `\r` itself doesn't increment.

Hmm, but the spec says "Lines are counted from 1, every `\n` included, also inside quoted fields." So line increments on each `\n`.

Let me think about the error line numbers:
- `UnclosedQuote { line }`: line is where the quote starts.
- `BadQuote { line }`: line is the line of that character.
- `FieldCount { line, ... }`: line is where the record starts.

So I need to track line numbers carefully.

Let me think about the algorithm.

I'll process char by char. Let me maintain `line` starting at 1.

Let me think about the flow:

```
fn parse(text) -> Result<Vec<Vec<String>>, CsvError>:
    let mut records = Vec::new();
    let mut chars = text.chars().peekable();
    
    // Handle empty text
    if !chars.peek().is_some() {
        return Ok(records);
    }
    
    let mut line = 1usize;
    
    // We read records in a loop.
    // For each record, we read fields.
    
    // Let me use a helper closure or inline.
```

Let me think about the state machine approach with a loop.

Actually, let me think of it differently. Let me read the entire thing field by field.

Let me define the record reading:

```
loop {
    // Start of a record.
    let record_start_line = line;
    let mut fields: Vec<String> = Vec::new();
    
    // Read the first field.
    // ... 
}
```

Hmm, this is getting complex. Let me think about a cleaner approach.

Let me think about the character-by-character state machine.

I'll track:
- `line`: current line (1-based).
- `state`: the current parsing state.

Let me define states as an enum:

```rust
enum State {
    RecordStart,   // about to read first field of a record
    FieldStart,    // about to read a field (after comma)
    InUnquoted,    // reading unquoted field content
    InQuoted,      // reading quoted field content
    AfterQuote,    // just saw closing quote, expect , or newline or EOF
}
```

Hmm, wait. Let me reconsider. Let me think about reading a field.

A field either starts with `"` (quoted) or not (unquoted).

Let me think about reading a single field given we're at the start of a field:

```
read_field():
    if next char is '"':
        // quoted field
        consume '"'
        start_line = line  (line where quote starts)
        content = ""
        loop:
            c = next char
            if c is None:  // EOF
                return error UnclosedQuote { line: start_line }
            if c == '\n':
                line += 1
                content.push('\n')
                continue
            if c == '\r':
                // could be \r\n or \r
                if next is '\n':
                    consume '\r'
                    content.push('\r')
                    consume '\n'
                    line += 1
                    content.push('\n')
                    continue
                else:
                    content.push('\r')
                    continue
            if c == '"':
                // could be closing quote or escaped quote
                if next is '"':
                    consume '"'
                    consume '"'
                    content.push('"')
                    continue
                else:
                    // closing quote
                    consume '"'
                    return quoted field with content
            else:
                content.push(c)
                continue
    else:
        // unquoted field
        content = ""
        loop:
            c = next char
            if c is None:  // EOF
                return unquoted field, done (record ends)
            if c == '\n':
                consume
                line += 1
                return unquoted field, record ends
            if c == '\r':
                if next is '\n':
                    consume '\r'
                    consume '\n'
                    line += 1
                    return unquoted field, record ends
                else:
                    content.push('\r')
                    continue
            if c == ',':
                consume
                return unquoted field, next field
            if c == '"':
                // bad quote: quote inside unquoted field
                return error BadQuote { line: current_line }
            else:
                content.push(c)
                continue
```

Wait, I need to be careful about the `\r` handling and line counting. Let me reconsider.

Actually, the record terminator is `\n` or `\r\n`. A `\r` not followed by `\n` is an ordinary character (part of the value).

For unquoted fields, when we hit `\n` or `\r\n`, the record ends. But a lone `\r` is part of the value.

Hmm wait, but for unquoted fields, can a `\r\n` be in the middle? No. An unquoted field ends at the first comma or line break. So `\r\n` ends the field and record. A lone `\r`... hmm, is a lone `\r` a line break? The spec says records end with `\n` or `\r\n`. So a lone `\r` is NOT a line break; it's an ordinary character.

So in an unquoted field, a lone `\r` stays in the field.

Let me reconsider the `\r\n` handling. When I see `\r`, I check if the next char is `\n`. If yes, it's a line break. If no, it's an ordinary character.

OK here's a subtlety: what about the line counting for `\r\n`? We count `\n` for line increments. So `\r\n` is one line increment. A lone `\r` is not a line increment.

Let me now think about the structure of the whole parser.

I'll process record by record. For each record:
1. Read fields until a line break or EOF.
2. The first record's field count determines the expected count.
3. Subsequent records must match; otherwise FieldCount error.

Let me think about how to know when a record ends vs EOF.

Let me structure it as:

```
fn parse(text) -> Result<Vec<Vec<String>>, CsvError>:
    let mut records = Vec::new();
    let mut chars = text.chars().peekable();
    
    if chars.peek().is_none():
        return Ok(records);  // empty text
    
    let mut line = 1usize;
    
    // Read records until EOF
    loop:
        let record_start_line = line;
        let mut fields = Vec::new();
        
        // Read first field
        let field = read_field(&mut chars, &mut line)?;
        fields.push(field);
        
        // Read more fields while we see a comma
        loop:
            // Check if next is comma
            if peek == ',':
                consume ','
                let field = read_field(&mut chars, &mut line)?;
                fields.push(field);
            else:
                break;
        
        // Now we should be at a line break or EOF
        // Check what's next
        // If line break, consume it and continue to next record (if not EOF)
        // If EOF, done
        
        // Actually, we need to handle the line break consumption.
        ...
```

Hmm, this is getting complicated because `read_field` needs to consume the line break or signal EOF.

Let me reconsider. Let me have `read_field` NOT consume the terminating line break, but instead signal whether the record ended due to line break or EOF.

Actually, let me restructure. Let me make the field reader return the field value and a status indicating how the field ended:
- `EndedByComma`
- `EndedByLineBreak` 
- `EndedByEOF`

Hmm, but for quoted fields, the field ends with a closing quote, and then we need to check what's after. So the "ending" is more nuanced.

Let me think again.

Let me separate the concerns:
1. Reading a field (which may be quoted or unquoted).
2. After reading a field, what comes next: comma (another field), line break (end of record), or EOF (end of record).

For unquoted fields, the field naturally ends at comma/line-break/EOF.

For quoted fields, the field ends at the closing quote. Then we check the next char:
- If `,`: another field.
- If `\n` or `\r\n`: end of record.
- If EOF: end of record.
- Otherwise: BadQuote error.

So let me have the field reader return `(String, FieldEnd)` where `FieldEnd` is an enum:
- `Comma` (the comma was consumed, more fields follow)
- `LineBreak` (line break consumed, record ends)
- `Eof` (EOF reached, record ends)
- `AfterQuote` (closing quote consumed, need to check what's next)

Hmm, this is getting complex. Let me simplify.

Let me have the field reader consume up to but not including the terminator, and return a status.

Actually, let me reconsider. Let me handle the line break and comma consumption outside the field reader.

Let me define:
- `read_unquoted_field(chars, line) -> (String, bool, bool)`: returns the field content, whether it ended by comma, whether it ended by line break... 

Hmm. Let me just make it return an enum.

Let me define:

```rust
enum End {
    Comma,        // ended by comma (consumed)
    LineBreak,    // ended by \n or \r\n (consumed)
    Eof,          // ended by EOF
}
```

For unquoted fields:
```
fn read_unquoted_field(chars, line) -> (String, End):
    let mut content = String::new();
    loop:
        match chars.next():
            None => return (content, End::Eof),
            Some('\n') => { *line += 1; return (content, End::LineBreak); }
            Some('\r') => {
                if chars.peek() == Some(&'\n'):
                    chars.next(); // consume \n
                    *line += 1;
                    return (content, End::LineBreak);
                else:
                    content.push('\r');
            }
            Some(',') => { return (content, End::Comma); }
            Some('"') => return Err(BadQuote { line: *line }),
            Some(c) => content.push(c),
```

Wait, but for unquoted fields, a `"` triggers BadQuote. But what about the line? The spec says "BadQuote { line }: a `"` inside a field that does not start with `"`. `line` is the line of that character." So the line is where the `"` is.

Hmm, but there's a subtlety. What if the unquoted field is empty and then a `"`? Like `, "`. The field starts with `,` so it's empty, then `"` is inside... wait no. Let me re-read.

"a `"` inside a field that does not start with `"`" — so if a field does not start with `"` but contains a `"` somewhere, that's a BadQuote.

But wait, what about an empty field followed by `"`? Like in `a"b`? The field is `a"b`, doesn't start with `"`, contains `"`, so BadQuote.

What about `"a"`? That's a quoted field.

What about just `"`? That starts with `"` and is a quoted field that's unclosed (if EOF) — UnclosedQuote.

OK so my logic: a field either starts with `"` (quoted) or not. If it starts with `"` and contains other `"`s, they're escaped. If it doesn't start with `"` and contains a `"`, that's BadQuote.

Now for quoted fields:

```
fn read_quoted_field(chars, line) -> (String, End):
    // We've consumed the opening quote.
    let mut content = String::new();
    loop:
        match chars.next():
            None => return Err(UnclosedQuote { line: quote_start_line }),
            Some('\n') => { *line += 1; content.push('\n'); }
            Some('\r') => {
                if chars.peek() == Some(&'\n'):
                    chars.next();
                    *line += 1;
                    content.push('\r');
                    content.push('\n');
                else:
                    content.push('\r');
            }
            Some('"') => {
                if chars.peek() == Some(&'"'):
                    chars.next(); // second "
                    chars.next(); // wait, need to consume both
                    content.push('"');
                else:
                    // closing quote
                    // Now check what's after
                    match chars.peek():
                        None => return (content, End::Eof),
                        Some(',') => { chars.next(); return (content, End::Comma); }
                        Some('\n') => { chars.next(); *line += 1; return (content, End::LineBreak); }
                        Some('\r') => {
                            if chars.peek() == Some(&'\n'):
                                chars.next(); // \n
                                *line += 1;
                                return (content, End::LineBreak);
                            else:
                                return Err(BadQuote { line: *line });
                        }
                        Some(_) => return Err(BadQuote { line: *line }),
            }
            Some(c) => content.push(c),
```

Wait, for the escaped quote `""`, I need to consume both quotes. Let me fix:

```
Some('"') => {
    if chars.peek() == Some(&'"'):
        chars.next(); // first " (this one)
        chars.next(); // second "
        content.push('"');
    ...
```

Hmm wait, `chars.next()` returns the current `"`. Then `chars.peek()` checks the next. If it's `"`, then `chars.next()` consumes the second `"`. So I consume two quotes total and push one `"`. Let me re-examine:

- `chars.next()` returns `"`, consuming it.
- `chars.peek()` returns `Some('"')` if the next char is `"`.
- `chars.next()` consumes that second `"`.
- Push one `"`.

Yes that's right.

Now, the main loop:

```
fn parse(text) -> Result<Vec<Vec<String>>, CsvError>:
    let mut records = Vec::new();
    let mut chars = text.chars().peekable();
    
    if chars.peek().is_none():
        return Ok(records);
    
    let mut line = 1usize;
    
    loop:
        let record_start_line = line;
        let mut fields = Vec::new();
        
        // Read first field.
        let (field, end) = read_field(&mut chars, &mut line)?;
        fields.push(field);
        
        // Read more fields.
        loop:
            match end:
                End::Comma => {
                    let (field, e) = read_field(&mut chars, &mut line)?;
                    fields.push(field);
                    end = e;
                }
                _ => break,
        
        // Check field count.
        if records.is_empty():
            records.push(fields.clone());  // wait, we need to store it as expected
        else:
            let expected = records[0].len();
            if fields.len() != expected:
                return Err(FieldCount { line: record_start_line, expected, found: fields.len() });
        
        // Store the record.
        records.push(fields);  // Hmm, but I cloned above. Let me restructure.
        
        // Check end.
        match end:
            End::Eof => return Ok(records),
            End::LineBreak => {
                // Continue to next record.
                // But we need to check if there are more chars.
                if chars.peek().is_none():
                    return Ok(records);
                // else continue loop
            }
            End::Comma => unreachable!(),  // handled above
```

Wait, I have a bug. Let me restructure the field count check and storage.

Also, I realize there's a subtlety with the first record. The first record's field count is the expected count. But we should store the first record's fields as the "expected" reference. Let me use a separate variable.

Let me rewrite:

```
fn parse(text) -> Result<Vec<Vec<String>>, CsvError>:
    let mut records = Vec::new();
    let mut chars = text.chars().peekable();
    
    if chars.peek().is_none():
        return Ok(records);
    
    let mut line = 1usize;
    let mut expected: Option<usize> = None;
    
    loop:
        let record_start_line = line;
        let mut fields = Vec::new();
        
        // Read first field.
        let (field, mut end) = read_field(&mut chars, &mut line)?;
        fields.push(field);
        
        // Read more fields.
        while end == End::Comma:
            let (f, e) = read_field(&mut chars, &mut line)?;
            fields.push(f);
            end = e;
        
        // Check field count.
        match expected:
            None => expected = Some(fields.len()),
            Some(exp) => {
                if fields.len() != exp:
                    return Err(FieldCount { line: record_start_line, expected: exp, found: fields.len() });
            }
        
        records.push(fields);
        
        // Check end.
        match end:
            End::Eof => return Ok(records),
            End::LineBreak => {
                if chars.peek().is_none():
                    return Ok(records);
                // else continue loop
            }
            End::Comma => unreachable!(),
```

Hmm wait, there's an issue. After reading the first field, if the record is just one field ending by EOF, then `end == End::Eof`, and we return. Good.

But there's a subtle issue: what if the text is just `"\n"`? Let me trace. chars = ['"', '\n', ...]. Wait no. Let me think of `"a\n"`. chars = ['"', 'a', '\n'].

- record_start_line = 1.
- read first field: starts with `"`, so quoted field.
  - consume `"`.
  - next is `a`, push.
  - next is `\n`, line becomes 2, push `\n`.
  - next is EOF → UnclosedQuote { line: 1 }.

Hmm, that's a multi-line quoted field that's unclosed. OK.

Let me think of `"a"\n`. chars = ['"', 'a', '"', '\n'].
- read first field: quoted.
  - consume `"`.
  - `a`, push.
  - `"`, check next: it's `\n`, not `"`. So closing quote.
  - check after closing quote: `\n`. Consume, line becomes 2, End::LineBreak.
- end == LineBreak, not comma, so stop.
- expected = Some(1).
- records = [["a"]].
- end == LineBreak, chars.peek() is None → return Ok.

Good, one record `[["a"]]`.

Let me think of `a,b,c\n`. 
- read first field: unquoted.
  - `a`, push.
  - `,`, End::Comma.
- end == Comma, read next field.
  - `b`, push.
  - `,`, End::Comma.
- read next.
  - `c`, push.
  - `\n`, line 2, End::LineBreak.
- end != Comma, stop.
- expected = Some(3).
- records = [["a","b","c"]].
- LineBreak, peek None → return.

Good.

Let me think of `a,b\n1,2,3\n`.
- Record 1: `a,b`. expected = 2. records = [["a","b"]]. LineBreak.
- Record 2: `1,2,3`. expected = 2, found = 3 → FieldCount { line: 2, expected: 2, found: 3 }.

Good.

Now let me think about the empty line case. "An empty line in the middle (or at the start) is a record with one empty field."

Consider `a\n\nb\n`. 
- Record 1: `a`. expected = 1. records = [["a"]]. LineBreak (line 1→2).
- Record 2: start at line 2. read first field: unquoted.
  - next is `\n` (empty field). End::LineBreak, line 2→3.
  - field is "".
  - fields = [""].
- expected = 1, found = 1. OK.
- records = [["a"], [""]].
- LineBreak, peek is `b` (not None), continue.
- Record 3: start at line 3. read first field:
  - `b`, push.
  - `\n`, line 3→4, End::LineBreak.
  - fields = ["b"].
- expected = 1, found = 1. OK.
- records = [["a"], [""], ["b"]].
- LineBreak, peek None → return.

So records = [["a"], [""], ["b"]]. 

Now consider the first line being empty: `\na\n`.
- Record 1: start at line 1. read first field:
  - next is `\n`. End::LineBreak, line 1→2. field = "".
  - fields = [""].
- expected = 1.
- records = [[""]].
- LineBreak, peek is `a`, continue.
- Record 2: `a`. records = [[""], ["a"]].
- return.

Good.

Now the tricky part: what about a final line break? `a\n`.
- Record 1: `a`. LineBreak, line 1→2. peek None → return.
- records = [["a"]].

Good, the final line break doesn't start a new record.

What about `a\n\n`? 
- Record 1: `a`. LineBreak, line 1→2. peek is `\n` (not None), continue.
- Record 2: start line 2. read first field:
  - next is `\n`. End::LineBreak, line 2→3. field = "".
  - fields = [""].
- records = [["a"], [""]].
- LineBreak, peek None → return.

So `a\n\n` gives [["a"], [""]]. The second `\n` creates an empty record. That seems right per the spec: "An empty line in the middle (or at the start) is a record with one empty field." The second `\n` is an empty line.

Wait, but is `a\n\n` — the first `\n` ends record 1, the second `\n` is an empty line (record 2 = [""]). Yes.

Now let me reconsider the "empty text has no records". If text is `""` (empty string), chars.peek() is None, return Ok([]). Good.

Now, one concern: after a LineBreak, I check `chars.peek().is_none()`. If it's None, return. Otherwise continue. But what if there are trailing `\r` chars? Like `a\r\n`. Let me trace.

`a\r\n`: chars = ['a', '\r', '\n'].
- Record 1: read first field:
  - `a`, push.
  - `\r`, check next: it's `\n`. Consume `\n`, line 1→2, End::LineBreak.
  - field = "a".
- records = [["a"]].
- LineBreak, peek None → return.

Good.

`a\r` (lone \r at end): chars = ['a', '\r'].
- Record 1: read first field:
  - `a`, push.
  - `\r`, check next: None (not `\n`). So content.push('\r').
  - next: None → End::Eof.
  - field = "a\r".
- records = [["a\r"]].
- End::Eof → return.

Good, the `\r` is part of the value.

Now let me reconsider the BadQuote cases.

"a `"` inside a field that does not start with `"`". Consider `a"b`. 
- Record 1: read first field:
  - `a`, push.
  - `"`, BadQuote { line: 1 }.

Good.

Consider `"a"b`. 
- Record 1: read first field:
  - consume `"`.
  - `a`, push.
  - `"`, check next: `b`, not `"`. Closing quote.
  - check after closing quote: `b`. Not `,`, `\n`, `\r`, EOF. → BadQuote { line: 1 }.

Good.

Consider `"a""` — hmm. Let me trace `"a""`.
chars = ['"', 'a', '"', '"'].
- consume `"`.
- `a`, push.
- `"`, check next: `"`. So escaped quote. Consume both, push `"`. content = "a\"".
- next: None → UnclosedQuote { line: 1 }.

Hmm, so `"a""` is an unclosed quote. Is that right? Let me think. `"a""` — the field starts with `"`, then `a`, then `""` which is an escaped quote, so content is `a"`, and then EOF. So it's unclosed. Yes, that's correct because there's no closing quote.

Wait, but actually `"a""` could be interpreted as a quoted field `a"` followed by... no. Let me think about the standard CSV parsing. `"a""` — start quote, `a`, then `""` is an escaped quote (becomes `"`), then we're still in the quoted field, EOF. So unclosed. Yes.

What about `"a""`? That's `"` `a` `"` `"`. Start quote, `a`, then at the first `"`, check next which is `"`, so escaped quote → content `a"`. Then EOF. Unclosed. Correct.

Now `"a"",` — hmm, that's `"`, `a`, `"`, `"`, `,`. Start quote, `a`, `""` → escaped quote, content `a"`. Then next is `,`. So closing quote followed by comma. End::Comma, content = `a"`. Good.

Now let me reconsider the line counting for errors.

For BadQuote, "line is the line of that character". So if the `"` is on line 3, line = 3.

For example:
```
"abc\ndef"gh
```
Wait, this is a quoted field `abc\ndef` then `gh`. Let me trace. chars = ['"', 'a','b','c','\n','d','e','f','"', 'g','h'].
- consume `"`.
- `a`, `b`, `c`, push.
- `\n`, line 1→2, push `\n`.
- `d`, `e`, `f`, push.
- `"`, check next: `g`, not `"`. Closing quote.
- check after: `g`. Not comma/newline/EOF → BadQuote { line: 2 }.

So the `"` (closing quote) is on line 2 (because of the `\n` inside). line = 2. Correct per "line is the line of that character".

Now for UnclosedQuote, "line is where it starts". So the line where the opening quote is.

Let me now think about the `End` enum and how to represent it. I'll use an enum.

Actually, let me reconsider whether to use `chars.peek() == Some(&'\n')`. Since I'm using `text.chars()`, `peek()` returns `Option<char>`. So `chars.peek() == Some(&'\n')` works.

Let me also double check: the spec says "A `\r` that is not followed by `\n` is an ordinary character." This applies everywhere. So in quoted fields, a lone `\r` is part of the value. In unquoted fields, a lone `\r` is part of the value. Good, my handling does that.

Now, one more subtle point about quoted fields and `\r\n`. When a quoted field spans a line break `\r\n`, we consume both and add `\r\n` to the content. And line increments once. Good.

But wait, there's a subtle issue. In the quoted field, when I encounter `\r` followed by `\n`, I add both `\r` and `\n` to content. But what about the closing quote detection? Let me re-examine. In the quoted field loop, I handle `\n` as a content char (push and continue), `\r` as content char (push and continue, or push both if followed by `\n`). And `"` triggers the closing/escape logic. So a `\r\n` inside a quoted field is fine.

Hmm wait, but there's a subtlety. What if a quoted field ends with `\r\n` and then the closing quote? Like `"ab\r"\n`? Let me trace. chars = ['"', 'a','b','\r','"','\n'].
- consume `"`.
- `a`, `b`, push.
- `\r`, check next: `"`, not `\n`. So content.push('\r').
- `"`, check next: `\n`, not `"`. Closing quote.
- check after: `\n`. Consume, line 1→2, End::LineBreak.
- field = "ab\r".

Good. The `\r` before the closing quote is part of the value.

Now let me reconsider: what if a quoted field has `\r\n` right before the closing quote, i.e., `"ab\r\n"`? chars = ['"', 'a','b','\r','\n','"'].
- consume `"`.
- `a`, `b`, push.
- `\r`, check next: `\n`. Consume `\n`, line 1→2, push `\r` and `\n`.
- `"`, check next: None. Closing quote.
- check after: None → End::Eof.
- field = "ab\r\n".

Good.

Now let me reconsider the BadQuote for `\r` after closing quote. `"a"\r` (lone \r after closing quote). chars = ['"', 'a', '"', '\r'].
- consume `"`.
- `a`, push.
- `"`, check next: `\r`, not `"`. Closing quote.
- check after: `\r`. Check if next is `\n`: None. So lone `\r` → BadQuote { line: 1 }.

Hmm, is that right? After a closing quote, we expect `,`, `\n`, `\r\n`, or EOF. A lone `\r` is none of those, so BadQuote. Yes.

But wait, what about `"a"\r\n`? chars = ['"', 'a', '"', '\r', '\n'].
- consume `"`.
- `a`, push.
- `"`, closing quote (next is `\r`, not `"`).
- check after: `\r`. Check if next is `\n`: yes. Consume `\n`, line 1→2, End::LineBreak.
- field = "a".

Good.

Now, let me reconsider the whole thing once more. I think the logic is sound. Let me also handle the `End::Comma` case in the "check end" — it shouldn't happen because we consume all commas in the while loop. So it's unreachable. But to be safe, I'll handle it.

Actually, wait. There's a subtle issue with the while loop. Let me re-examine:

```
let (field, mut end) = read_field(&mut chars, &mut line)?;
fields.push(field);

while end == End::Comma {
    let (f, e) = read_field(&mut chars, &mut line)?;
    fields.push(f);
    end = e;
}
```

After this loop, `end` is either `LineBreak` or `Eof`. Because if it were `Comma`, we'd loop again. And `read_field` returns `End::Comma` only for unquoted fields ending in a comma, or quoted fields with a closing quote followed by a comma. So after the loop, end is LineBreak or Eof. Good.

But wait, there's an issue. What if `read_field` returns `End::Comma` but then... no, the while loop handles it. OK.

Hmm, but actually there's a subtle issue. Let me reconsider. The `read_field` for a quoted field returns `End::Comma` when there's a closing quote followed by a comma. For an unquoted field, it returns `End::Comma` when it ends in a comma. Both cases mean "there's another field after this comma". So the while loop correctly reads the next field.

Now, let me reconsider the field count check. The first record sets `expected`. Subsequent records must match. If not, FieldCount error with `line` = record_start_line.

Let me reconsider: "FieldCount { line, expected, found }: a record does not have as many fields as the first one; line is where the record starts."

So `expected` = first record's field count, `found` = current record's field count. Good.

Now let me also think: should I store the first record even if a later record has a field count error? The spec says "the first one in the text" for errors, and we return early on the first error. So we don't store anything on error. Good.

Wait, but I push to `records` before checking the end. Let me re-examine my pseudocode. Actually, I check field count before pushing. Let me re-read my code:

```
match expected:
    None => expected = Some(fields.len()),
    Some(exp) => {
        if fields.len() != exp:
            return Err(FieldCount { line: record_start_line, expected: exp, found: fields.len() });
    }

records.push(fields);
```

So I check field count first, then push. On error, I return without pushing. Good.

Now, let me reconsider the line tracking once more. The `line` variable is incremented whenever we consume a `\n`. Let me make sure I increment correctly in all cases

Time is up. Stop thinking and write the final answer now.