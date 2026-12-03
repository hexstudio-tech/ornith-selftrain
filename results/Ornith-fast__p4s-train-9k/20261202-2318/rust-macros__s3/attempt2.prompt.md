The tests failed:
```
error[E0433]: cannot find type `HashMap` in this scope
  --> tests/macros.rs:76:59
   |
76 |         let _empty: ::std::collections::HashMap<(), ()> = hashmap!();
   |                                                           ^^^^^^^^^^ use of undeclared type `HashMap`
   |
   = note: this error originates in the macro `hashmap` (in Nightly builds, run with -Z macro-backtrace for more info)
help: consider importing one of these structs
   |
71 +     use crate::HashMap;
   |
71 +     use std::collections::HashMap;
   |

error[E0433]: cannot find type `HashMap` in this scope
  --> tests/macros.rs:77:30
   |
77 |         let _without_comma = hashmap!(23=> 623, 34 => 21);
   |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of undeclared type `HashMap`
   |
   = note: this error originates in the macro `hashmap` (in Nightly builds, run with -Z macro-backtrace for more info)
help: consider importing one of these structs
   |
71 +     use crate::HashMap;
   |
71 +     use std::collections::HashMap;
   |

error[E0433]: cannot find type `HashMap` in this scope
  --> tests/macros.rs:78:30
   |
78 |         let _with_trailing = hashmap!(23 => 623, 34 => 21,);
   |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of undeclared type `HashMap`
   |
   = note: this error originates in the macro `hashmap` (in Nightly builds, run with -Z macro-backtrace for more info)
help: consider importing one of these structs
   |
71 +     use crate::HashMap;
   |
71 +     use std::collections::HashMap;
   |

error[E0433]: cannot find type `HashMap` in this scope
  --> tests/macros.rs:84:59
   |
84 |         let _empty: ::std::collections::HashMap<(), ()> = macros::hashmap!();
   |                                                           ^^^^^^^^^^^^^^^^^^ use of undeclared type `HashMap`
   |
   = note: this error originates in the macro `macros::hashmap` (in Nightly builds, run with -Z macro-backtrace for more info)
help: consider importing one of these structs
   |
71 +     use crate::HashMap;
   |
71 +     use std::collections::HashMap;
   |

error[E0433]: cannot find type `HashMap` in this scope
  --> tests/macros.rs:85:30
   |
85 |         let _without_comma = macros::hashmap!(23=> 623, 34 => 21);
   |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of undeclared type `HashMap`
   |
   = note: this error originates in the macro `macros::hashmap` (in Nightly builds, run with -Z macro-backtrace for more info)
help: consider importing one of these structs
   |
71 +     use crate::HashMap;
   |
71 +     use std::collections::HashMap;
   |

error[E0433]: cannot find type `HashMap` in this scope
  --> tests/macros.rs:86:30
   |
86 |         let _with_trailing = macros::hashmap!(23 => 623, 34 => 21,);
   |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of undeclared type `HashMap`
   |
   = note: this error originates in the macro `macros::hashmap` (in Nightly builds, run with -Z macro-backtrace for more info)
help: consider importing one of these structs
   |
71 +     use crate::HashMap;
   |
71 +     use std::collections::HashMap;
   |

For more information about this error, try `rustc --explain E0433`.
error: could not compile `macros` (test "macros") due to 6 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.