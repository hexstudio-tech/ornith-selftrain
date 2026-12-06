The tests failed:
```
ssign`
    |  _____|
    | |
203 | |         let len = self.words.len().max(rhs.words.len());
204 | |         self.words.resize(len, 0);
205 | |         for i in 0..len {
...   |
208 | |     }
    | |_____^ not a member of trait `BitOrAssign`

error[E0407]: method `and_assign` is not a member of trait `BitAndAssign`
   --> src/lib.rs:212:5
    |
212 |       fn and_assign(&mut self, rhs: BitSet) {
    |       ^  ---------- help: there is an associated function with a similar name: `bitand_assign`
    |  _____|
    | |
213 | |         let len = self.words.len().min(rhs.words.len());
214 | |         for i in 0..len {
215 | |             self.words[i] &= rhs.words[i];
...   |
220 | |         self.words.truncate(len);
221 | |     }
    | |_____^ not a member of trait `BitAndAssign`

error[E0407]: method `xor_assign` is not a member of trait `BitXorAssign`
   --> src/lib.rs:234:5
    |
234 |       fn xor_assign(&mut self, rhs: BitSet) {
    |       ^  ---------- help: there is an associated function with a similar name: `bitxor_assign`
    |  _____|
    | |
235 | |         let len = self.words.len().max(rhs.words.len());
236 | |         self.words.resize(len, 0);
237 | |         for i in 0..len {
...   |
240 | |     }
    | |_____^ not a member of trait `BitXorAssign`

error[E0046]: not all trait items implemented, missing: `bitor`
   --> src/lib.rs:140:1
    |
140 | impl BitOr for &BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^ missing `bitor` in implementation
    |
    = help: implement the missing item: `fn bitor(self, _: &BitSet) -> <Self as BitOr<&BitSet>>::Output { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitand`
   --> src/lib.rs:156:1
    |
156 | impl BitAnd for &BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^ missing `bitand` in implementation
    |
    = help: implement the missing item: `fn bitand(self, _: &BitSet) -> <Self as BitAnd<&BitSet>>::Output { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitxor`
   --> src/lib.rs:185:1
    |
185 | impl BitXor for &BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^ missing `bitxor` in implementation
    |
    = help: implement the missing item: `fn bitxor(self, _: &BitSet) -> <Self as BitXor<&BitSet>>::Output { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitor_assign`
   --> src/lib.rs:201:1
    |
201 | impl BitOrAssign for BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `bitor_assign` in implementation
    |
    = help: implement the missing item: `fn bitor_assign(&mut self, _: BitSet) { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitand_assign`
   --> src/lib.rs:211:1
    |
211 | impl BitAndAssign for BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `bitand_assign` in implementation
    |
    = help: implement the missing item: `fn bitand_assign(&mut self, _: BitSet) { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitxor_assign`
   --> src/lib.rs:233:1
    |
233 | impl BitXorAssign for BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `bitxor_assign` in implementation
    |
    = help: implement the missing item: `fn bitxor_assign(&mut self, _: BitSet) { todo!() }`

error[E0308]: mismatched types
   --> src/lib.rs:104:17
    |
104 |         for (i, &value) in self.iter().enumerate() {
    |                 ^^^^^^     ----------------------- this is an iterator with items of type `(usize, usize)`
    |                 |
    |                 expected `usize`, found `&_`
    |
    = note:   expected type `usize`
            found reference `&_`
help: consider removing `&` from the pattern
    |
104 -         for (i, &value) in self.iter().enumerate() {
104 +         for (i, value) in self.iter().enumerate() {
    |

Some errors have detailed explanations: E0046, E0308, E0407.
For more information about an error, try `rustc --explain E0046`.
error: could not compile `bit-set` (lib) due to 13 previous errors
error: could not compile `bit-set` (lib test) due to 13 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.