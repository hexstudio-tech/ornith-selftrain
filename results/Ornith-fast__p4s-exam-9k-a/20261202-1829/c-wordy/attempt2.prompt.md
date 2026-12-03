The tests failed:
```
Compiling tests.out
./wordy.c: In function ‘answer’:
./wordy.c:53:17: error: implicit declaration of function ‘strtok_r’; did you mean ‘strtok’? [-Wimplicit-function-declaration]
   53 |     char *tok = strtok_r(rest, " ", &saveptr);
      |                 ^~~~~~~~
      |                 strtok
./wordy.c:53:17: error: initialization of ‘char *’ from ‘int’ makes pointer from integer without a cast [-Wint-conversion]
./wordy.c:60:13: error: assignment to ‘char *’ from ‘int’ makes pointer from integer without a cast [-Wint-conversion]
   60 |         tok = strtok_r(NULL, " ", &saveptr);
      |             ^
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