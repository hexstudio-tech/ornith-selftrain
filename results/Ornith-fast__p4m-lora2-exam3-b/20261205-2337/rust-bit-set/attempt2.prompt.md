The tests failed:
```
 BitOrAssign, Sub, SubAssign, Xor, XorAssign,
3 +     BitAnd, BitAndAssign, BitOr, BitOrAssign, Sub, SubAssign, Xor, ShrAssign,
  |

error[E0407]: method `bit_or` is not a member of trait `BitOr`
   --> src/lib.rs:171:5
    |
171 |       fn bit_or(self, rhs: &BitSet) -> BitSet {
    |       ^  ------ help: there is an associated function with a similar name: `bitor`
    |  _____|
    | |
172 | |         let len = self.words.len().max(rhs.words.len());
173 | |         let mut words = Vec::with_capacity(len);
174 | |         for i in 0..len {
...   |
179 | |         BitSet::from_words(words)
180 | |     }
    | |_____^ not a member of trait `BitOr`

error[E0407]: method `bit_and` is not a member of trait `BitAnd`
   --> src/lib.rs:185:5
    |
185 |       fn bit_and(self, rhs: &BitSet) -> BitSet {
    |       ^  ------- help: there is an associated function with a similar name: `bitand`
    |  _____|
    | |
186 | |         let len = self.words.len().min(rhs.words.len());
187 | |         let mut words = Vec::with_capacity(len);
188 | |         for i in 0..len {
...   |
191 | |         BitSet::from_words(words)
192 | |     }
    | |_____^ not a member of trait `BitAnd`

error[E0407]: method `or_assign` is not a member of trait `BitOrAssign`
   --> src/lib.rs:223:5
    |
223 |       fn or_assign(&mut self, rhs: &BitSet) {
    |       ^  --------- help: there is an associated function with a similar name: `bitor_assign`
    |  _____|
    | |
224 | |         *self = self | rhs;
225 | |     }
    | |_____^ not a member of trait `BitOrAssign`

error[E0407]: method `and_assign` is not a member of trait `BitAndAssign`
   --> src/lib.rs:229:5
    |
229 |       fn and_assign(&mut self, rhs: &BitSet) {
    |       ^  ---------- help: there is an associated function with a similar name: `bitand_assign`
    |  _____|
    | |
230 | |         *self = self & rhs;
231 | |     }
    | |_____^ not a member of trait `BitAndAssign`

error[E0046]: not all trait items implemented, missing: `bitor`
   --> src/lib.rs:169:1
    |
169 | impl BitOr for &BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^ missing `bitor` in implementation
    |
    = help: implement the missing item: `fn bitor(self, _: &BitSet) -> <Self as BitOr<&BitSet>>::Output { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitand`
   --> src/lib.rs:183:1
    |
183 | impl BitAnd for &BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^ missing `bitand` in implementation
    |
    = help: implement the missing item: `fn bitand(self, _: &BitSet) -> <Self as BitAnd<&BitSet>>::Output { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitor_assign`
   --> src/lib.rs:222:1
    |
222 | impl BitOrAssign for BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `bitor_assign` in implementation
    |
    = help: implement the missing item: `fn bitor_assign(&mut self, _: BitSet) { todo!() }`

error[E0046]: not all trait items implemented, missing: `bitand_assign`
   --> src/lib.rs:228:1
    |
228 | impl BitAndAssign for BitSet {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `bitand_assign` in implementation
    |
    = help: implement the missing item: `fn bitand_assign(&mut self, _: BitSet) { todo!() }`

error[E0053]: method `sub_assign` has an incompatible type for trait
   --> src/lib.rs:235:35
    |
235 |     fn sub_assign(&mut self, rhs: &BitSet) {
    |                                   ^^^^^^^ expected `BitSet`, found `&BitSet`
    |
    = note: expected signature `fn(&mut BitSet, BitSet)`
               found signature `fn(&mut BitSet, &BitSet)`
help: change the parameter type to match the trait
    |
235 -     fn sub_assign(&mut self, rhs: &BitSet) {
235 +     fn sub_assign(&mut self, rhs: crate::BitSet) {
    |

Some errors have detailed explanations: E0046, E0053, E0407, E0432.
For more information about an error, try `rustc --explain E0046`.
error: could not compile `bit-set` (lib test) due to 10 previous errors
error: could not compile `bit-set` (lib) due to 10 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.