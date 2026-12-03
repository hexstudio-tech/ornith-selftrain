The tests failed:
```
Compiling tests.out
./test_binary_search_tree.c:188:test_data_data_is_retained:[42mPASS[00m
./test_binary_search_tree.c:189:test_data_smaller_number_at_left_node:[42mPASS[00m
./test_binary_search_tree.c:190:test_data_same_number_at_left_node:[42mPASS[00m
./test_binary_search_tree.c:191:test_data_greater_number_at_right_node:[42mPASS[00m
./test_binary_search_tree.c:192:test_data_can_create_complex_tree:[42mPASS[00m
./test_binary_search_tree.c:193:test_sorted_data_can_sort_single_number:[42mPASS[00m
./test_binary_search_tree.c:138:test_sorted_data_can_sort_if_second_number_is_smaller_than_first:[41mFAIL[00m: Element 0 Expected 1 Was 2
./test_binary_search_tree.c:151:test_sorted_data_can_sort_if_second_number_is_same_as_first:[41mFAIL[00m: Element 1 Expected 2 Was 0
./test_binary_search_tree.c:196:test_sorted_data_can_sort_if_second_number_is_greater_than_first:[42mPASS[00m
./test_binary_search_tree.c:178:test_sorted_data_can_sort_complex_tree:[41mFAIL[00m: Element 0 Expected 1 Was 2

-----------------------
10 Tests 3 Failures 0 Ignored 
[41mFAIL[00m
make: *** [makefile:22: test] Error 3

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.