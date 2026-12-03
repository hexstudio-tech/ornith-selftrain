The tests failed:
```
                                     |
    |                                       this argument influences the type of `Some`
note: tuple variant defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:606:4

error[E0308]: mismatched types
   --> src/lib.rs:252:29
    |
252 |         self.current = Some(new_ptr);
    |                        ---- ^^^^^^^ expected `NonNull<Node<T>>`, found `*mut Node<T>`
    |                        |
    |                        arguments to this enum variant are incorrect
    |
    = note:   expected struct `NonNull<Node<T>>`
            found raw pointer `*mut Node<T>`
help: the type constructed contains `*mut Node<T>` due to the type of the argument passed
   --> src/lib.rs:252:24
    |
252 |         self.current = Some(new_ptr);
    |                        ^^^^^-------^
    |                             |
    |                             this argument influences the type of `Some`
note: tuple variant defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:606:4

error[E0503]: cannot use `self.head` because it was mutably borrowed
  --> src/lib.rs:61:22
   |
58 |       pub fn cursor_front(&mut self) -> Cursor<'_, T> {
   |                           - let's call the lifetime of this reference `'1`
59 | /         Cursor {
60 | |             list: self,
   | |                   ---- `*self` is borrowed here
61 | |             current: self.head,
   | |                      ^^^^^^^^^ use of borrowed `*self`
62 | |         }
   | |_________- returning this value requires that `*self` is borrowed for `'1`

error[E0503]: cannot use `self.tail` because it was mutably borrowed
  --> src/lib.rs:69:22
   |
66 |       pub fn cursor_back(&mut self) -> Cursor<'_, T> {
   |                          - let's call the lifetime of this reference `'1`
67 | /         Cursor {
68 | |             list: self,
   | |                   ---- `*self` is borrowed here
69 | |             current: self.tail,
   | |                      ^^^^^^^^^ use of borrowed `*self`
70 | |         }
   | |_________- returning this value requires that `*self` is borrowed for `'1`

error[E0596]: cannot borrow `node` as mutable, as it is not declared as mutable
   --> src/lib.rs:124:36
    |
124 |             Some(node) => unsafe { node.as_mut() }.data.as_mut(),
    |                                    ^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
124 |             Some(mut node) => unsafe { node.as_mut() }.data.as_mut(),
    |                  +++

error[E0596]: cannot borrow `node_ptr` as mutable, as it is not declared as mutable
   --> src/lib.rs:160:29
    |
160 |         let node = unsafe { node_ptr.as_mut() };
    |                             ^^^^^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
157 |         let mut node_ptr = self.current?;
    |             +++

error[E0596]: cannot borrow `prev_ptr` as mutable, as it is not declared as mutable
   --> src/lib.rs:172:26
    |
172 |                 unsafe { prev_ptr.as_mut() }.next = next;
    |                          ^^^^^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
170 |             Some(mut prev_ptr) => {
    |                  +++

error[E0596]: cannot borrow `next_ptr` as mutable, as it is not declared as mutable
   --> src/lib.rs:182:26
    |
182 |                 unsafe { next_ptr.as_mut() }.prev = prev;
    |                          ^^^^^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
180 |             Some(mut next_ptr) => {
    |                  +++

Some errors have detailed explanations: E0200, E0308, E0503, E0596.
For more information about an error, try `rustc --explain E0200`.
error: could not compile `doubly-linked-list` (lib test) due to 13 previous errors
error: could not compile `doubly-linked-list` (lib) due to 13 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.