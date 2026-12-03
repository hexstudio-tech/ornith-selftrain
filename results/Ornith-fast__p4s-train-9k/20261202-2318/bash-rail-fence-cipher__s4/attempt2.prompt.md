The tests failed:
```
1..12
not ok 1 test_encode_encode_with_two_rails
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 12)
#   `assert_output "XXXXXXXXXOOOOOOOOO"' failed
#
# -- output differs --
# expected : XXXXXXXXXOOOOOOOOO
# actual   :
# --
#
not ok 2 test_encode_encode_with_three_rails
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 19)
#   `assert_output "WECRLTEERDSOEEFEAOCAIVDEN"' failed
#
# -- output differs --
# expected : WECRLTEERDSOEEFEAOCAIVDEN
# actual   :
# --
#
not ok 3 test_encode_encode_with_ending_in_the_middle
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 26)
#   `assert_output "ESXIEECSR"' failed
#
# -- output differs --
# expected : ESXIEECSR
# actual   :
# --
#
not ok 4 test_decode_decode_with_three_rails
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 33)
#   `assert_output "THEDEVILISINTHEDETAILS"' failed
#
# -- output differs --
# expected : THEDEVILISINTHEDETAILS
# actual   :
# --
#
not ok 5 test_decode_decode_with_five_rails
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 40)
#   `assert_output "EXERCISMISAWESOME"' failed
#
# -- output differs --
# expected : EXERCISMISAWESOME
# actual   :
# --
#
not ok 6 test_decode_decode_with_six_rails
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 47)
#   `assert_output "112358132134558914423337761098715972584418167651094617711286"' failed
#
# -- output differs --
# expected : 112358132134558914423337761098715972584418167651094617711286
# actual   :
# --
#
not ok 7 test_encode_with_more_rails_than_text
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 56)
#   `assert_output "hello"' failed
#
# -- output differs --
# expected : hello
# actual   :
# --
#
not ok 8 test_decode_with_more_rails_than_text
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 63)
#   `assert_output "hello"' failed
#
# -- output differs --
# expected : hello
# actual   :
# --
#
not ok 9 test_decode_the_encoded_text_yields_the_original
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 75)
#   `assert_output "$plaintext"' failed
#
# -- output differs --
# expected : the quick brown fox jumped over the lazy dogs
# actual   :
# --
#
not ok 10 test_no_options
# (from function `assert_failure' in file ./bats-extra.bash, line 193,
#  in test file ./rail_fence_cipher.bats, line 83)
#   `assert_failure' failed
#
# -- command succeeded, but it was expected to fail --
# output :
# --
#
not ok 11 test_zero_rails
# (from function `assert_failure' in file ./bats-extra.bash, line 193,
#  in test file ./rail_fence_cipher.bats, line 90)
#   `assert_failure' failed
#
# -- command succeeded, but it was expected to fail --
# output :
# --
#
not ok 12 test_negative_rails
# (from function `assert_failure' in file ./bats-extra.bash, line 193,
#  in test file ./rail_fence_cipher.bats, line 97)
#   `assert_failure' failed
#
# -- command succeeded, but it was expected to fail --
# output :
# --
#

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.