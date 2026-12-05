The tests failed:
```
error[E0308]: mismatched types
  --> src/lib.rs:10:23
   |
10 |             .filter(|(&c1, &c2)| c1 != c2)
   |                      -^^^------
   |                      ||
   |                      |expected `char`, found `&_`
   |                      expected due to this
   |
   = note:   expected type `char`
           found reference `&_`
help: consider removing `&` from the pattern
   |
10 -             .filter(|(&c1, &c2)| c1 != c2)
10 +             .filter(|(c1, &c2)| c1 != c2)
   |

error[E0308]: mismatched types
  --> src/lib.rs:10:28
   |
10 |             .filter(|(&c1, &c2)| c1 != c2)
   |                      ------^^^-
   |                      |     |
   |                      |     expected `char`, found `&_`
   |                      expected due to this
   |
   = note:   expected type `char`
           found reference `&_`
help: consider removing `&` from the pattern
   |
10 -             .filter(|(&c1, &c2)| c1 != c2)
10 +             .filter(|(&c1, c2)| c1 != c2)
   |

For more information about this error, try `rustc --explain E0308`.
error: could not compile `hamming` (lib) due to 2 previous errors
error: could not compile `hamming` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.