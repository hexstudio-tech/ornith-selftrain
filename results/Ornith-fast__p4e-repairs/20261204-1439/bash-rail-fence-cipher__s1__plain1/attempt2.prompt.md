The tests failed:
```
1..12
ok 1 test_encode_encode_with_two_rails
ok 2 test_encode_encode_with_three_rails
ok 3 test_encode_encode_with_ending_in_the_middle
not ok 4 test_decode_decode_with_three_rails
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 33)
#   `assert_output "THEDEVILISINTHEDETAILS"' failed
#
# -- output differs --
# expected : THEDEVILISINTHEDETAILS
# actual   : TEI
# --
#
not ok 5 test_decode_decode_with_five_rails
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 40)
#   `assert_output "EXERCISMISAWESOME"' failed
#
# -- output differs --
# expected : EXERCISMISAWESOME
# actual   : EIXMMESE
# --
#
not ok 6 test_decode_decode_with_six_rails
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 47)
#   `assert_output "112358132134558914423337761098715972584418167651094617711286"' failed
#
# -- output differs --
# expected : 112358132134558914423337761098715972584418167651094617711286
# actual   : 137131134482148
# --
#
ok 7 test_encode_with_more_rails_than_text
not ok 8 test_decode_with_more_rails_than_text
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 63)
#   `assert_output "hello"' failed
#
# -- output differs --
# expected : hello
# actual   : hel
# --
#
not ok 9 test_decode_the_encoded_text_yields_the_original
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./rail_fence_cipher.bats, line 75)
#   `assert_output "$plaintext"' failed
#
# -- output differs --
# expected : the quick brown fox jumped over the lazy dogs
# actual   : tbekyjhrxu
# --
#
ok 10 test_no_options
ok 11 test_zero_rails
ok 12 test_negative_rails

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.