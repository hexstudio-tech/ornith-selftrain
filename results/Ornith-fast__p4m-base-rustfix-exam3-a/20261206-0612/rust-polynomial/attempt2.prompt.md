The tests failed:
```
0507]: cannot move out of `*self` which is behind a shared reference
   --> src/lib.rs:127:9
    |
127 |         (*self) + (*rhs)
    |         ^^^^^^^---------
    |         |
    |         `*self` moved due to usage in operator
    |         move occurs because `*self` has type `Poly`, which does not implement the `Copy` trait
    |
note: calling this operator moves the left-hand side
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:91:11
help: consider cloning the value if the performance cost is acceptable
    |
127 -         (*self) + (*rhs)
127 +         self.clone() + (*rhs)
    |

error[E0507]: cannot move out of `*rhs` which is behind a shared reference
   --> src/lib.rs:127:19
    |
127 |         (*self) + (*rhs)
    |                   ^^^^^^ move occurs because `*rhs` has type `Poly`, which does not implement the `Copy` trait
    |
help: consider cloning the value if the performance cost is acceptable
    |
127 -         (*self) + (*rhs)
127 +         (*self) + rhs.clone()
    |

error[E0507]: cannot move out of `*self` which is behind a shared reference
   --> src/lib.rs:134:9
    |
134 |         (*self) - (*rhs)
    |         ^^^^^^^---------
    |         |
    |         `*self` moved due to usage in operator
    |         move occurs because `*self` has type `Poly`, which does not implement the `Copy` trait
    |
note: calling this operator moves the left-hand side
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:203:11
help: consider cloning the value if the performance cost is acceptable
    |
134 -         (*self) - (*rhs)
134 +         self.clone() - (*rhs)
    |

error[E0507]: cannot move out of `*rhs` which is behind a shared reference
   --> src/lib.rs:134:19
    |
134 |         (*self) - (*rhs)
    |                   ^^^^^^ move occurs because `*rhs` has type `Poly`, which does not implement the `Copy` trait
    |
help: consider cloning the value if the performance cost is acceptable
    |
134 -         (*self) - (*rhs)
134 +         (*self) - rhs.clone()
    |

error[E0507]: cannot move out of `*self` which is behind a shared reference
   --> src/lib.rs:141:9
    |
141 |         (*self) * (*rhs)
    |         ^^^^^^^---------
    |         |
    |         `*self` moved due to usage in operator
    |         move occurs because `*self` has type `Poly`, which does not implement the `Copy` trait
    |
note: calling this operator moves the left-hand side
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:337:11
help: consider cloning the value if the performance cost is acceptable
    |
141 -         (*self) * (*rhs)
141 +         self.clone() * (*rhs)
    |

error[E0507]: cannot move out of `*rhs` which is behind a shared reference
   --> src/lib.rs:141:19
    |
141 |         (*self) * (*rhs)
    |                   ^^^^^^ move occurs because `*rhs` has type `Poly`, which does not implement the `Copy` trait
    |
help: consider cloning the value if the performance cost is acceptable
    |
141 -         (*self) * (*rhs)
141 +         (*self) * rhs.clone()
    |

error[E0507]: cannot move out of `*self` which is behind a shared reference
   --> src/lib.rs:148:11
    |
148 |         (-*self)
    |         --^^^^^-
    |         | |
    |         | move occurs because `*self` has type `Poly`, which does not implement the `Copy` trait
    |         `*self` moved due to usage in operator
    |
note: calling this operator moves the value
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:706:11
help: consider cloning the value if the performance cost is acceptable
    |
148 -         (-*self)
148 +         (-self.clone())
    |

For more information about this error, try `rustc --explain E0507`.
error: could not compile `polynomial` (lib) due to 8 previous errors; 1 warning emitted
error: could not compile `polynomial` (lib test) due to 8 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.