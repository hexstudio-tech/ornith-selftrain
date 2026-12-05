The tests failed:
```
error[E0599]: no method named `chunks` found for reference `&str` in the current scope
 --> src/lib.rs:4:22
  |
4 |     for codon in rna.chunks(3) {
  |                      ^^^^^^ method not found in `&str`

For more information about this error, try `rustc --explain E0599`.
error: could not compile `protein_translation` (lib) due to 1 previous error
error: could not compile `protein_translation` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.