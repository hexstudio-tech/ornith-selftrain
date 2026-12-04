The tests failed:
```
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: inner doc comments like this (starting with `//!` or `/*!`) can only appear before items
help: you might have meant to write a regular comment
   |
16 - //! * Following `next` from `head` and `prev` from `tail` visits every node
16 + // * Following `next` from `head` and `prev` from `tail` visits every node
   |

error[E0753]: expected outer doc comment
  --> src/lib.rs:17:1
   |
17 | //!   exactly once, so the two directions are consistent.
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: inner doc comments like this (starting with `//!` or `/*!`) can only appear before items
help: you might have meant to write a regular comment
   |
17 - //!   exactly once, so the two directions are consistent.
17 + //   exactly once, so the two directions are consistent.
   |

error[E0753]: expected outer doc comment
  --> src/lib.rs:18:1
   |
18 | //! * At most one live `&mut T` (or `&T`) to any node's data exists at a time.
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: inner doc comments like this (starting with `//!` or `/*!`) can only appear before items
help: you might have meant to write a regular comment
   |
18 - //! * At most one live `&mut T` (or `&T`) to any node's data exists at a time.
18 + // * At most one live `&mut T` (or `&T`) to any node's data exists at a time.
   |

error[E0753]: expected outer doc comment
  --> src/lib.rs:19:1
   |
19 | //!   The cursor enforces this by only ever exposing data through a
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: inner doc comments like this (starting with `//!` or `/*!`) can only appear before items
help: you might have meant to write a regular comment
   |
19 - //!   The cursor enforces this by only ever exposing data through a
19 + //   The cursor enforces this by only ever exposing data through a
   |

error[E0753]: expected outer doc comment
  --> src/lib.rs:20:1
   |
20 | //!   `&mut LinkedList`.
   | ^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: inner doc comments like this (starting with `//!` or `/*!`) can only appear before items
help: you might have meant to write a regular comment
   |
20 - //!   `&mut LinkedList`.
20 + //   `&mut LinkedList`.
   |

error[E0753]: expected outer doc comment
  --> src/lib.rs:21:1
   |
21 | //!
   | ^^^
   |
   = note: inner doc comments like this (starting with `//!` or `/*!`) can only appear before items
help: you might have meant to write a regular comment
   |
21 - //!
21 + //
   |

error[E0753]: expected outer doc comment
  --> src/lib.rs:22:1
   |
22 | //! All `unsafe` blocks rely on these invariants being maintained by the safe
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: inner doc comments like this (starting with `//!` or `/*!`) can only appear before items
help: you might have meant to write a regular comment
   |
22 - //! All `unsafe` blocks rely on these invariants being maintained by the safe
22 + // All `unsafe` blocks rely on these invariants being maintained by the safe
   |

error[E0753]: expected outer doc comment
  --> src/lib.rs:23:1
   |
23 | //! API. Any function where the caller must uphold them is `unsafe`.
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
24 |
25 | use std::marker::PhantomData;
   | ----------------------------- the inner doc comment doesn't annotate this `use` import
   |
help: to annotate the `use` import, change the doc comment from inner to outer style
   |
23 - //! API. Any function where the caller must uphold them is `unsafe`.
23 + /// API. Any function where the caller must uphold them is `unsafe`.
   |

For more information about this error, try `rustc --explain E0753`.
error: could not compile `doubly-linked-list` (lib test) due to 18 previous errors
error: could not compile `doubly-linked-list` (lib) due to 18 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.