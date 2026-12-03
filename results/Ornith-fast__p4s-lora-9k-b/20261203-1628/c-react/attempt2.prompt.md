The tests failed:
```
Compiling tests.out
./react.c: In function ‘set_cell_value’:
./react.c:153:16: error: invalid operands to binary - (have ‘struct cell *’ and ‘struct cell **’)
  153 |     in_queue[c - r->cells] = 1;
      |                ^ ~~~~~~~~
      |                   |
      |                   struct cell **
./react.c:157:22: error: invalid operands to binary - (have ‘struct cell *’ and ‘struct cell **’)
  157 |         in_queue[cur - r->cells] = 0;
      |                      ^ ~~~~~~~~
      |                         |
      |                         struct cell **
./react.c:173:35: error: invalid operands to binary - (have ‘struct cell *’ and ‘struct cell **’)
  173 |                 if (!in_queue[dep - r->cells]) {
      |                                   ^ ~~~~~~~~
      |                                      |
      |                                      struct cell **
./react.c:174:34: error: invalid operands to binary - (have ‘struct cell *’ and ‘struct cell **’)
  174 |                     in_queue[dep - r->cells] = 1;
      |                                  ^ ~~~~~~~~
      |                                     |
      |                                     struct cell **
make: *** [makefile:37: tests.out] Error 1

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.