The tests failed:
```
 or_assign(&mut self, rhs: &BitSet) {
    |       ^  --------- help: there is an associated function with a similar name: `bitor_assign`
    |  _____|
    | |
203 | |         if rhs.words.len() > self.words.len() {
204 | |             self.words.resize(rhs.words.len(), 0);
...   |
209 | |     }
    | |_____^ not a member of trait `BitOrAssign`

error[E0407]: method `and_assign` is not a member of trait `BitAndAssign`
   --> src/lib.rs:213:5
    |
213 |       fn and_assign(&mut self, rhs: &BitSet) {
    |       ^  ---------- help: there is an associated function with a similar name: `bitand_assign`
    |  _____|
    | |
214 | |         let len = self.words.len().min(rhs.words.len());
215 | |         for i in 0..len {
216 | |             self.words[i] &= rhs.words[i];
...   |
221 | |     }
    | |_____^ not a member of trait `BitAndAssign`

error[E0407]: method `xor_assign` is not a member of trait `BitXorAssign`
   --> src/lib.rs:233:5
    |
233 |       fn xor_assign(&mut self, rhs: &BitSet) {
    |       ^  ---------- help: there is an associated function with a similar name: `bitxor_assign`
    |  _____|
    | |
234 | |         for (i, w) in rhs.words.iter().enumerate() {
235 | |             self.words[i] ^= w;
236 | |         }
237 | |     }
    | |_____^ not a member of trait `BitXorAssign`

error[E0046]: not all trait items implemented, missing: `bitor`
   --> src/lib.rs:173:1
    |
173 | impl BitOr for &BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^ missing `bitor` in implementation
    |
    = help: implement the missing item: `fn bitor(self, _: &BitSet) -> <Self as BitOr<&BitSet>>::Output { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitand`
   --> src/lib.rs:180:1
    |
180 | impl BitAnd for &BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^ missing `bitand` in implementation
    |
    = help: implement the missing item: `fn bitand(self, _: &BitSet) -> <Self as BitAnd<&BitSet>>::Output { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitxor`
   --> src/lib.rs:194:1
    |
194 | impl BitXor for &BitSet {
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
   --> src/lib.rs:212:1
    |
212 | impl BitAndAssign for BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `bitand_assign` in implementation
    |
    = help: implement the missing item: `fn bitand_assign(&mut self, _: BitSet) { todo!() }`

error[E0053]: method `sub_assign` has an incompatible type for trait
   --> src/lib.rs:225:35
    |
225 |     fn sub_assign(&mut self, rhs: &BitSet) {
    |                                   ^^^^^^^ expected `BitSet`, found `&BitSet`
    |
    = note: expected signature `fn(&mut BitSet, BitSet)`
               found signature `fn(&mut BitSet, &BitSet)`
help: change the parameter type to match the trait
    |
225 -     fn sub_assign(&mut self, rhs: &BitSet) {
225 +     fn sub_assign(&mut self, rhs: crate::BitSet) {
    |

error[E0046]: not all trait items implemented, missing: `bitxor_assign`
   --> src/lib.rs:232:1
    |
232 | impl BitXorAssign for BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `bitxor_assign` in implementation
    |
    = help: implement the missing item: `fn bitxor_assign(&mut self, _: BitSet) { todo!() }`

Some errors have detailed explanations: E0046, E0053, E0407.
For more information about an error, try `rustc --explain E0046`.
error: could not compile `bit-set` (lib test) due to 13 previous errors
error: could not compile `bit-set` (lib) due to 13 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.