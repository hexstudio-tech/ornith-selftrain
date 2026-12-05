Let me implement run-length encoding and decoding in Rust.

The task is to implement `encode` and `decode` functions.

For `encode`:
- Take a string and produce run-length encoding.
- For example, "WWWWWWWWWWWWBWWWWWWWWWWWWBBBWWWWWWWWWWWWWWWWWWWWWWWWB" -> "12WB12W3B24WB"
- If a run has length 1, we don't include the count (just the character).

For `decode`:
- Take the encoded string and reconstruct the original.
- "2AB3CD4E" -> "AABCCCDEEEE"

Let me write the code.

For `encode`:
```rust
pub fn encode(source: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let current = chars[i];
        let mut count = 1;
        while i + count < chars.len() && chars[i + count] == current {
            count += 1;
        }
        if count > 1 {
            result.push_str(&count.to_string());
        }
        result.push(current);
        i += count;
    }
    result
}
```

For `decode`:
```rust
pub fn decode(source: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let mut count_str = String::new();
        while i < chars.len() && chars[i].is_ascii_digit() {
            count_str.push(chars[i]);
            i += 1;
        }
        if i < chars.len() {
            let count: usize = if count_str.is_empty() {
                1
            } else {
                count_str.parse().unwrap()
            };
            let ch = chars[i];
            for _ in 0..count {
                result.push(ch);
            }
            i += 1;
        }
    }
    result
}
```

Let me verify with the examples.

Encode "AABCCCDEEEE":
- i=0, current='A', count: chars[1]='A' matches, count=2; chars[2]='B' doesn't match. count=2. count>1 so push "2", push 'A'. i=2.
- i=2, current='B', count=1; chars[3]='C' doesn't match. count=1. push 'B'. i=3.
- i=3, current='C', count: chars[4]='C', chars[5]='C', count=3; chars[6]='D' doesn't match. count=3. push "3", push 'C'. i=6.
- i=6, current='D', count=1. push 'D'. i=7.
- i=7, current='E', count: chars[8]='E', chars[9]='E', chars[10]='E', count=4; end. count=4. push "4", push 'E'. i=11.
- Result: "2AB3CD4E". Correct!

Decode "2AB3CD4E":
- i=0, count_str: chars[0]='2' is digit, count_str="2", i=1. chars[1]='A' not digit. count=2, ch='A', push 'A','A'. i=2.
- i=2, count_str empty, chars[2]='B' not digit. count=1, ch='B', push 'B'. i=3.
- i=3, count_str: chars[3]='3', count_str="3", i=4. chars[4]='C' not digit. count=3, ch='C', push 'C' x3. i=5.
- i=5, count_str empty, chars[5]='D'. count=1, push 'D'. i=6.
- i=6, count_str: chars[6]='4', i=7. chars[7]='E'. count=4, push 'E' x4. i=8.
- Result: "AABCCCDEEEE". Correct!

Let me also handle edge cases like empty string.

Encode "": chars is empty, loop doesn't run, returns "". Correct.

Decode "": returns "". Correct.

Let me also think about the whitespace handling. The problem says strings can contain whitespace. My implementation handles that fine since I'm using chars.

Let me also consider the case where the source might have unicode characters. The problem says only letters A-Z and whitespace, so ASCII is fine. But using chars() is more general.

Let me finalize the code. I'll keep it clean.

Actually, let me double-check the parse for count. Since the problem guarantees numbers always represent counts, parse should always succeed. But to be safe, I could use unwrap_or. Let me keep unwrap but it's fine.

Let me write the final version.