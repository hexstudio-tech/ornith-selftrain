The task is to calculate the Hamming distance between two DNA strands. Let me implement the `hamming_distance` function in `src/lib.rs`.

The function signature is:
```rust
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize>
```

It should return the Hamming distance or `None` if the lengths are mismatched.

Let me think about the implementation. Since these are strings, I need to compare them character by character. The Hamming distance is the number of positions at which the corresponding characters are different.

I need to be careful about the length comparison. Since these are UTF-8 strings, I should compare the byte lengths or character lengths. Let me use `chars()` to iterate.

Actually, let me think about what makes sense here. DNA strands use C, A, G, T. But the function takes `&str`. Let me compare the character counts.

Let me use `chars()`:

```rust
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize> {
    let c1 = s1.chars().count();
    let c2 = s2.chars().count();
    if c1 != c2 {
        return None;
    }
    Some(
        s1.chars()
            .zip(s2.chars())
            .filter(|&(a, b)| a != b)
            .count(),
    )
}
```

This is a clean implementation. Let me verify with the example:
- GAGCCTACTAACGGGAT
- CATCGTAATGACGGCCT

These have 17 characters each. Let me count the differences:
Position 1: G vs C - different
Position 2: A vs A - same
Position 3: G vs T - different
Position 4: C vs C - same
Position 5: C vs G - different
Position 6: T vs T - same
Position 7: A vs A - same
Position 8: C vs T - different
Position 9: T vs A - different
Position 10: A vs A - same
Position 11: A vs T - different
Position 12: C vs G - different
Position 13: G vs A - different
Position 14: G vs C - different
Position 15: G vs G - same
Position 16: A vs C - different
Position 17: T vs T - same

Let me count: positions 1, 3, 5, 8, 9, 11, 12, 13, 14, 16 = 10 differences? That doesn't match 7.

Wait, let me re-read. The example shows:
```
GAGCCTACTAACGGGAT
CATCGTAATGACGGCCT
^ ^ ^  ^ ^    ^^
```

Let me count the carets. The carets are:
```
GAGCCTACTAACGGGAT
CATCGTAATGACGGCCT
^ ^ ^  ^ ^    ^^
```

Hmm, let me align them carefully.

Line 1: G A G C C T A C T A A C G G G A T
Line 2: C A T C G T A A T G A C G G C C T

Let me count characters:
GAGCCTACTAACGGGAT = G,A,G,C,C,T,A,C,T,A,A,C,G,G,G,A,T = 17 chars
CATCGTAATGACGGCCT = C,A,T,C,G,T,A,A,T,G,A,C,G,G,C,C,T = 17 chars

Now compare:
1. G vs C - diff
2. A vs A - same
3. G vs T - diff
4. C vs C - same
5. C vs G - diff
6. T vs T - same
7. A vs A - same
8. C vs A - diff
9. T vs T - same
10. A vs G - diff
11. A vs A - same
12. C vs C - same
13. G vs G - same
14. G vs G - same
15. G vs C - diff
16. A vs C - diff
17. T vs T - same

Differences at: 1, 3, 5, 8, 10, 15, 16 = 7 differences. 

So the Hamming distance is 7. My earlier count was wrong. Let me recount the original.

Line 1: GAGCCTACTAACGGGAT
Line 2: CATCGTAATGACGGCCT

Let me line up again carefully:
```
G A G C C T A C T A A C G G G A T
C A T C G T A A T G A C G G C C T
```
1. G-C diff
2. A-A same
3. G-T diff
4. C-C same
5. C-G diff
6. T-T same
7. A-A same
8. C-A diff
9. T-T same
10. A-G diff
11. A-A same
12. C-C same
13. G-G same
14. G-G same
15. G-C diff
16. A-C diff
17. T-T same

Differences: 1, 3, 5, 8, 10, 15, 16 = 7. 

My implementation is correct.

Now let me write the final code. The implementation looks good. Let me finalize.

I'll just modify `src/lib.rs`. `Cargo.toml` doesn't need changes.

Let me write the complete file content.