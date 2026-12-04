The tests failed:
```
ed by a bound in `collect`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

error[E0277]: a value of type `doubly_linked_list::LinkedList<_>` cannot be built from an iterator over elements of type `{integer}`
   --> tests/doubly-linked-list.rs:220:38
    |
220 |     let mut list = (0..10).collect::<LinkedList<_>>();
    |                            -------   ^^^^^^^^^^^^^ value of type `doubly_linked_list::LinkedList<_>` cannot be built from `std::iter::Iterator<Item={integer}>`
    |                            |
    |                            required by a bound introduced by this call
    |
    = help: the trait `FromIterator<{integer}>` is not implemented for `doubly_linked_list::LinkedList<_>`
note: required by a bound in `collect`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

error[E0277]: a value of type `doubly_linked_list::LinkedList<_>` cannot be built from an iterator over elements of type `{integer}`
   --> tests/doubly-linked-list.rs:236:38
    |
236 |     let mut list = (0..10).collect::<LinkedList<_>>();
    |                            -------   ^^^^^^^^^^^^^ value of type `doubly_linked_list::LinkedList<_>` cannot be built from `std::iter::Iterator<Item={integer}>`
    |                            |
    |                            required by a bound introduced by this call
    |
    = help: the trait `FromIterator<{integer}>` is not implemented for `doubly_linked_list::LinkedList<_>`
note: required by a bound in `collect`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

error[E0599]: no method named `seek_forward` found for struct `doubly_linked_list::Cursor<'a, T>` in the current scope
   --> tests/doubly-linked-list.rs:238:12
    |
238 |     cursor.seek_forward(5);
    |            ^^^^^^^^^^^^ method not found in `doubly_linked_list::Cursor<'_, _>`

error[E0277]: a value of type `doubly_linked_list::LinkedList<_>` cannot be built from an iterator over elements of type `DropCounter<'_>`
   --> tests/doubly-linked-list.rs:274:20
    |
274 |         .collect::<LinkedList<_>>();
    |          -------   ^^^^^^^^^^^^^ value of type `doubly_linked_list::LinkedList<_>` cannot be built from `std::iter::Iterator<Item=DropCounter<'_>>`
    |          |
    |          required by a bound introduced by this call
    |
    = help: the trait `FromIterator<DropCounter<'_>>` is not implemented for `doubly_linked_list::LinkedList<_>`
note: the method call chain might not have had the expected associated types
   --> tests/doubly-linked-list.rs:273:10
    |
272 |     let list = std::iter::repeat_with(|| DropCounter(&counter))
    |                ------------------------------------------------ this expression has type `RepeatWith<{closure@doubly-linked-list.rs:272:39}>`
273 |         .take(N)
    |          ^^^^^^^ `Iterator::Item` is `DropCounter<'_>` here
note: required by a bound in `collect`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

error[E0277]: a value of type `doubly_linked_list::LinkedList<i32>` cannot be built from an iterator over elements of type `{integer}`
   --> tests/doubly-linked-list.rs:284:35
    |
284 |     drop((0..2_000_000).collect::<LinkedList<i32>>());
    |                         -------   ^^^^^^^^^^^^^^^ value of type `doubly_linked_list::LinkedList<i32>` cannot be built from `std::iter::Iterator<Item={integer}>`
    |                         |
    |                         required by a bound introduced by this call
    |
    = help: the trait `FromIterator<{integer}>` is not implemented for `doubly_linked_list::LinkedList<i32>`
note: required by a bound in `collect`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

error: could not compile `doubly-linked-list` (test "doubly-linked-list") due to 24 previous errors

```
A reviewer read your last answer and left these notes:
- src/lib.rs, top of the file: compare it with the file you were given. Something that was there is gone.
- src/lib.rs, lines 209-216 (insert_after) and 244-251 (insert_before): draw three nodes and check every `prev` and `next` after the insertion.
- src/lib.rs, lines 140-142 and 157-159: should moving the cursor change the list?
- src/lib.rs, lines 203-272: where should the cursor be after an insertion?

Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.