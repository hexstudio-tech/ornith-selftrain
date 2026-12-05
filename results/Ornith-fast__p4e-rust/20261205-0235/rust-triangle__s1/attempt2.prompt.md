The tests failed:
```
on stdout ----

thread 'invalid::second_triangle_inequality_violation' (3482274) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [1, 3, 1]. Return None if the sides are invalid.

---- invalid::third_triangle_inequality_violation stdout ----

thread 'invalid::third_triangle_inequality_violation' (3482275) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [3, 1, 1]. Return None if the sides are invalid.

---- isosceles::equilateral_triangles_are_also_isosceles stdout ----

thread 'isosceles::equilateral_triangles_are_also_isosceles' (3482276) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [4, 4, 4]. Return None if the sides are invalid.

---- isosceles::first_and_last_sides_are_equal stdout ----

thread 'isosceles::first_and_last_sides_are_equal' (3482277) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [4, 3, 4]. Return None if the sides are invalid.

---- isosceles::first_two_sides_are_equal stdout ----

thread 'isosceles::first_two_sides_are_equal' (3482278) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [4, 4, 3]. Return None if the sides are invalid.

---- isosceles::last_two_sides_are_equal stdout ----

thread 'isosceles::last_two_sides_are_equal' (3482279) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [3, 4, 4]. Return None if the sides are invalid.

---- isosceles::no_sides_are_equal stdout ----

thread 'isosceles::no_sides_are_equal' (3482280) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [2, 3, 4]. Return None if the sides are invalid.

---- scalene::all_sides_are_equal stdout ----

thread 'scalene::all_sides_are_equal' (3482281) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [4, 4, 4]. Return None if the sides are invalid.

---- scalene::first_and_second_sides_are_equal stdout ----

thread 'scalene::first_and_second_sides_are_equal' (3482282) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [4, 4, 3]. Return None if the sides are invalid.

---- scalene::first_and_third_sides_are_equal stdout ----

thread 'scalene::first_and_third_sides_are_equal' (3482283) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [3, 4, 3]. Return None if the sides are invalid.

---- scalene::no_sides_are_equal stdout ----

thread 'scalene::no_sides_are_equal' (3482284) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [5, 4, 6]. Return None if the sides are invalid.

---- scalene::second_and_third_sides_are_equal stdout ----

thread 'scalene::second_and_third_sides_are_equal' (3482285) panicked at src/lib.rs:5:9:
not yet implemented: Construct new Triangle from following sides: [4, 3, 3]. Return None if the sides are invalid.


failures:
    equilateral::all_sides_are_equal
    equilateral::any_side_is_unequal
    equilateral::no_sides_are_equal
    invalid::all_zero_sides_is_not_a_triangle
    invalid::first_triangle_inequality_violation
    invalid::may_not_violate_triangle_inequality
    invalid::second_triangle_inequality_violation
    invalid::third_triangle_inequality_violation
    isosceles::equilateral_triangles_are_also_isosceles
    isosceles::first_and_last_sides_are_equal
    isosceles::first_two_sides_are_equal
    isosceles::last_two_sides_are_equal
    isosceles::no_sides_are_equal
    scalene::all_sides_are_equal
    scalene::first_and_second_sides_are_equal
    scalene::first_and_third_sides_are_equal
    scalene::no_sides_are_equal
    scalene::second_and_third_sides_are_equal

test result: FAILED. 0 passed; 18 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test triangle`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.