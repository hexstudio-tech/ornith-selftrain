The tests failed:
```
n,
    |                       ------- ^^ ------------- &Version
    |                       |
    |                       &Version
    |
note: an implementation of `PartialOrd` might be missing for `Version`
   --> src/lib.rs:1:1
    |
  1 | pub struct Version {
    | ^^^^^^^^^^^^^^^^^^ must implement `PartialOrd`
help: consider annotating `Version` with `#[derive(PartialEq, PartialOrd)]`
    |
  1 + #[derive(PartialEq, PartialOrd)]
  2 | pub struct Version {
    |

error[E0369]: binary operation `>=` cannot be applied to type `&Version`
   --> src/lib.rs:260:25
    |
260 |                 version >= &self.version && version < &upper
    |                 ------- ^^ ------------- &Version
    |                 |
    |                 &Version
    |
note: an implementation of `PartialOrd` might be missing for `Version`
   --> src/lib.rs:1:1
    |
  1 | pub struct Version {
    | ^^^^^^^^^^^^^^^^^^ must implement `PartialOrd`
help: consider annotating `Version` with `#[derive(PartialEq, PartialOrd)]`
    |
  1 + #[derive(PartialEq, PartialOrd)]
  2 | pub struct Version {
    |

error[E0369]: binary operation `<` cannot be applied to type `&Version`
   --> src/lib.rs:260:53
    |
260 |                 version >= &self.version && version < &upper
    |                                             ------- ^ ------ &Version
    |                                             |
    |                                             &Version
    |
note: an implementation of `PartialOrd` might be missing for `Version`
   --> src/lib.rs:1:1
    |
  1 | pub struct Version {
    | ^^^^^^^^^^^^^^^^^^ must implement `PartialOrd`
help: consider annotating `Version` with `#[derive(PartialEq, PartialOrd)]`
    |
  1 + #[derive(PartialEq, PartialOrd)]
  2 | pub struct Version {
    |

error[E0369]: binary operation `>=` cannot be applied to type `&Version`
   --> src/lib.rs:264:25
    |
264 |                 version >= &self.version && version < &upper
    |                 ------- ^^ ------------- &Version
    |                 |
    |                 &Version
    |
note: an implementation of `PartialOrd` might be missing for `Version`
   --> src/lib.rs:1:1
    |
  1 | pub struct Version {
    | ^^^^^^^^^^^^^^^^^^ must implement `PartialOrd`
help: consider annotating `Version` with `#[derive(PartialEq, PartialOrd)]`
    |
  1 + #[derive(PartialEq, PartialOrd)]
  2 | pub struct Version {
    |

error[E0369]: binary operation `<` cannot be applied to type `&Version`
   --> src/lib.rs:264:53
    |
264 |                 version >= &self.version && version < &upper
    |                                             ------- ^ ------ &Version
    |                                             |
    |                                             &Version
    |
note: an implementation of `PartialOrd` might be missing for `Version`
   --> src/lib.rs:1:1
    |
  1 | pub struct Version {
    | ^^^^^^^^^^^^^^^^^^ must implement `PartialOrd`
help: consider annotating `Version` with `#[derive(PartialEq, PartialOrd)]`
    |
  1 + #[derive(PartialEq, PartialOrd)]
  2 | pub struct Version {
    |

error[E0277]: can't compare `Version` with `Version`
   --> src/lib.rs:289:28
    |
289 |             .max_by(|a, b| a.cmp(b))
    |                            ^ no implementation for `Version < Version` and `Version > Version`
    |
    = help: the trait `PartialOrd` is not implemented for `Version`
    = note: required for `&Version` to implement `PartialOrd`
note: required by a bound in `std::cmp::Ord::cmp`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/cmp.rs:1063:4
help: consider annotating `Version` with `#[derive(PartialOrd)]`
    |
  1 + #[derive(PartialOrd)]
  2 | pub struct Version {
    |

Some errors have detailed explanations: E0277, E0369.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `semver` (lib) due to 12 previous errors
error: could not compile `semver` (lib test) due to 12 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.