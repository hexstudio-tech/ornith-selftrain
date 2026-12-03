The tests failed:
```
error[E0425]: cannot find type `PhantomData` in this scope
  --> src/lib.rs:41:13
   |
41 |     marker: PhantomData<T>,
   |             ^^^^^^^^^^^ not found in this scope
   |
help: consider importing this struct
   |
 4 + use std::marker::PhantomData;
   |

error[E0425]: cannot find type `PhantomData` in this scope
  --> src/lib.rs:56:14
   |
56 |     _marker: PhantomData<&'a T>,
   |              ^^^^^^^^^^^ not found in this scope
   |
help: consider importing this struct
   |
 4 + use std::marker::PhantomData;
   |

error[E0425]: cannot find value `PhantomData` in this scope
  --> src/lib.rs:65:21
   |
65 |             marker: PhantomData,
   |                     ^^^^^^^^^^^ not found in this scope
   |
help: consider importing this unit struct
   |
 4 + use std::marker::PhantomData;
   |

error[E0425]: cannot find value `PhantomData` in this scope
   --> src/lib.rs:105:22
    |
105 |             _marker: PhantomData,
    |                      ^^^^^^^^^^^ not found in this scope
    |
help: consider importing this unit struct
    |
  4 + use std::marker::PhantomData;
    |

error[E0309]: the parameter type `T` may not live long enough
   --> src/lib.rs:305:5
    |
304 | impl<'a, T> Iterator for Iter<'a, T> {
    |      -- the parameter type `T` must be valid for the lifetime `'a` as defined here...
305 |     type Item = &'a T;
    |     ^^^^^^^^^ ...so that the reference type `&'a T` does not outlive the data it points at
    |
help: consider adding an explicit lifetime bound
    |
304 | impl<'a, T: 'a> Iterator for Iter<'a, T> {
    |           ++++

error[E0503]: cannot use `self.head` because it was mutably borrowed
  --> src/lib.rs:89:19
   |
86 |       pub fn cursor_front(&mut self) -> Cursor<'_, T> {
   |                           - let's call the lifetime of this reference `'1`
87 | /         Cursor {
88 | |             list: self,
   | |                   ---- `*self` is borrowed here
89 | |             curr: self.head,
   | |                   ^^^^^^^^^ use of borrowed `*self`
90 | |         }
   | |_________- returning this value requires that `*self` is borrowed for `'1`

error[E0503]: cannot use `self.tail` because it was mutably borrowed
  --> src/lib.rs:97:19
   |
94 |       pub fn cursor_back(&mut self) -> Cursor<'_, T> {
   |                          - let's call the lifetime of this reference `'1`
95 | /         Cursor {
96 | |             list: self,
   | |                   ---- `*self` is borrowed here
97 | |             curr: self.tail,
   | |                   ^^^^^^^^^ use of borrowed `*self`
98 | |         }
   | |_________- returning this value requires that `*self` is borrowed for `'1`

Some errors have detailed explanations: E0309, E0425, E0503.
For more information about an error, try `rustc --explain E0309`.
error: could not compile `doubly-linked-list` (lib) due to 7 previous errors
error: could not compile `doubly-linked-list` (lib test) due to 7 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.