The tests failed:
```
If the position is invalid return None.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- can_attack_on_fourth_diagonal stdout ----

thread 'can_attack_on_fourth_diagonal' (3465233) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (1, 7). If the position is invalid return None.

---- can_attack_on_same_column stdout ----

thread 'can_attack_on_same_column' (3465234) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (4, 5). If the position is invalid return None.

---- can_attack_on_same_row stdout ----

thread 'can_attack_on_same_row' (3465235) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (2, 4). If the position is invalid return None.

---- can_attack_on_second_diagonal stdout ----

thread 'can_attack_on_second_diagonal' (3465236) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (2, 2). If the position is invalid return None.

---- can_attack_on_third_diagonal stdout ----

thread 'can_attack_on_third_diagonal' (3465237) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (2, 2). If the position is invalid return None.

---- cannot_attack stdout ----

thread 'cannot_attack' (3465238) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (2, 4). If the position is invalid return None.

---- cannot_attack_if_falling_diagonals_are_only_the_same_when_reflected_across_the_longest_falling_diagonal stdout ----

thread 'cannot_attack_if_falling_diagonals_are_only_the_same_when_reflected_across_the_longest_falling_diagonal' (3465239) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (4, 1). If the position is invalid return None.

---- queen_must_have_column_on_board stdout ----

thread 'queen_must_have_column_on_board' (3465240) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (4, 8). If the position is invalid return None.

---- queen_must_have_positive_column stdout ----

thread 'queen_must_have_positive_column' (3465241) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (2, -2). If the position is invalid return None.

---- queen_must_have_positive_row stdout ----

thread 'queen_must_have_positive_row' (3465242) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (-2, 2). If the position is invalid return None.

---- queen_must_have_row_on_board stdout ----

thread 'queen_must_have_row_on_board' (3465243) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (8, 4). If the position is invalid return None.

---- queen_with_a_valid_position stdout ----

thread 'queen_with_a_valid_position' (3465244) panicked at src/lib.rs:9:9:
not yet implemented: Construct a ChessPosition struct, given the following rank, file: (2, 2). If the position is invalid return None.


failures:
    can_attack_on_first_diagonal
    can_attack_on_fourth_diagonal
    can_attack_on_same_column
    can_attack_on_same_row
    can_attack_on_second_diagonal
    can_attack_on_third_diagonal
    cannot_attack
    cannot_attack_if_falling_diagonals_are_only_the_same_when_reflected_across_the_longest_falling_diagonal
    queen_must_have_column_on_board
    queen_must_have_positive_column
    queen_must_have_positive_row
    queen_must_have_row_on_board
    queen_with_a_valid_position

test result: FAILED. 0 passed; 13 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test queen_attack`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.