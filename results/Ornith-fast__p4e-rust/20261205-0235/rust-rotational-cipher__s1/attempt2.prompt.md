The tests failed:
```
error[E0604]: only `u8` can be cast as `char`, not `u32`
 --> src/lib.rs:7:17
  |
7 |                 (b'a' as u32 + shifted) as char
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ invalid cast
  |
help: consider using `char::from_u32` instead
  |
7 -                 (b'a' as u32 + shifted) as char
7 +                 char::from_u32((b'a' as u32 + shifted))
  |

error[E0604]: only `u8` can be cast as `char`, not `u32`
  --> src/lib.rs:10:17
   |
10 |                 (b'A' as u32 + shifted) as char
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ invalid cast
   |
help: consider using `char::from_u32` instead
   |
10 -                 (b'A' as u32 + shifted) as char
10 +                 char::from_u32((b'A' as u32 + shifted))
   |

For more information about this error, try `rustc --explain E0604`.
error: could not compile `rotational_cipher` (lib) due to 2 previous errors
error: could not compile `rotational_cipher` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.