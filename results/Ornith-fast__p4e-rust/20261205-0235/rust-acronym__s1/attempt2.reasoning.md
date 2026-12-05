The test "camelcase" expects "HTML" for input like "HTML renderer" or similar. Let me think.

The input is likely "HTML renderer" → expected "HTML". Wait, that's camelcase handling. The standard acronym exercise includes camelcase words where each uppercase letter starts a new "word".

Let me recall the test cases. The camelcase test:
```rust
#[test]
fn camelcase() {
    let input = "The Road _Not_ Taken";
    ...
}
```

Wait no. Let me recall. Actually the camelcase test is:
```rust
#[test]
fn camelcase() {
    let input = "GNU Image Manipulation Program";
    ...
}
```

Hmm, no. Let me think about the actual test.

The failure: left "HML", right "HTML". So input probably is "HTML renderer" → the words are "HTML" and "renderer". My code splits on whitespace/hyphens, then takes first alphabetic char of each word. For "HTML", first alphabetic char is "H". So I get H, R → "HR"? But it says HML.

Wait, left is "HML", right is "HTML". So expected is "HTML". Input must be something that yields HTML. Let me think: "HTML renderer" would give "HR". 

Actually the camelcase test input is likely "HyperText Markup Language" → HTML. Let me check: words split by whitespace: "HyperText", "Markup", "Language". First alphabetic of each: H, M, L → "HML". Expected "HTML". So the camelcase word "HyperText" should contribute H and T.

So I need to handle camelcase: within a word, each uppercase letter (after the first) starts a new word.

The standard approach: split on non-alphabetic AND detect camelcase boundaries.

Let me implement: for each word, iterate characters. Take a char as part of acronym if:
- it's the first alphabetic char, OR
- it's an uppercase letter (start of a new camelcase word)

Actually the common solution:

```rust
pub fn abbreviate(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-' || c == '_')
        .filter_map(|word| {
            let mut is_new_word = true;
            let mut acronym = String::new();
            for c in word.chars() {
                if c.is_alphabetic() {
                    if is_new_word {
                        acronym.push(c.to_ascii_uppercase());
                        is_new_word = false;
                    } else if c.is_uppercase() {
                        acronym.push(c);
                        is_new_word = true;
                    }
                }
            }
            if acronym.is_empty() {
                None
            } else {
                Some(acronym)
            }
        })
        .collect()
}
```

Wait, but for "HyperText": H (new word, push H, is_new_word=false), y (lowercase, skip), p, e, r, T (uppercase, push T, is_new_word=true), e,x (skip). So we get H, T → "HT". Good.

"Markup" → M (push, is_new_word=false), rest lowercase → "M". "Language" → "L". Total "HTML". 

But wait, need to handle the underscore too. The earlier test "The Road _Not_ Taken" passed already (9 passed). Let me keep underscore handling. Actually my original code used `filter_map` with find alphabetic which handled underscore fine. But now I need to handle camelcase.

Let me reconsider. The `_Not_` case: split on `_`? My original didn't split on underscore but found first alphabetic "N". Now with new approach, I need to split on underscore too, OR handle it.

Let me split on whitespace, hyphen, and underscore. Then process each word for camelcase.

Actually let me keep it clean:

```rust
pub fn abbreviate(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-' || c == '_')
        .filter_map(|word| {
            let mut is_new_word = true;
            let mut acronym = String::new();
            for c in word.chars() {
                if c.is_alphabetic() {
                    if is_new_word {
                        acronym.push(c.to_ascii_uppercase());
                        is_new_word = false;
                    } else if c.is_uppercase() {
                        acronym.push(c);
                        is_new_word = true;
                    }
                }
            }
            if acronym.is_empty() {
                None
            } else {
                Some(acronym)
            }
        })
        .collect()
}
```

Let me verify "Thank George It's Friday!":
- Split on whitespace/hyphen/underscore: "Thank", "George", "It's", "Friday!"
- "Thank" → T (push, new=false), rest lower → "T"
- "George" → "G"
- "It's" → I (push, new=false), t (lower, skip), ' (not alpha, skip), s (lower, skip) → "I". Good, apostrophe handled.
- "Friday!" → F, rest lower, ! skip → "F"
- Total "TGIF" ✓

"Liquid-crystal display":
- Split on hyphen: "Liquid", "crystal", "display"
- L, c→C? wait "crystal" first char c is lowercase, push C (uppercase), new=false → "C". Then rest lower. → "C"
- "display" → "D"
- "Liquid" → "L"
- Total "LCD" ✓

"The Road _Not_ Taken":
- Split on whitespace and underscore: "The", "Road", "", "Not", "", "Taken"
- Empty strings → acronym empty → None
- "The" → T, "Road" → R, "Not" → N, "Taken" → T → "TRNT"

Good.

This looks correct. Let me finalize.