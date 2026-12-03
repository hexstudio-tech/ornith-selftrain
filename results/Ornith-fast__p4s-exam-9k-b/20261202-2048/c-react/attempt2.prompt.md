The tests failed:
```
 to `create_compute1_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:254:(.text+0xa28): undefined reference to `add_callback'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:256:(.text+0xa51): undefined reference to `add_callback'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:258:(.text+0xa6b): undefined reference to `remove_callback'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:261:(.text+0xa86): undefined reference to `set_cell_value'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:267:(.text+0xaf8): undefined reference to `destroy_reactor'
/usr/bin/ld.bfd: /tmp/ccdnk2vK.o: in function `test_callbacks_only_called_once_even_if_multiple_dependencies_change':
/home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:273:(.text+0xb08): undefined reference to `create_reactor'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:274:(.text+0xb1d): undefined reference to `create_input_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:275:(.text+0xb39): undefined reference to `create_compute1_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:276:(.text+0xb55): undefined reference to `create_compute1_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:277:(.text+0xb71): undefined reference to `create_compute1_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:278:(.text+0xb8e): undefined reference to `create_compute2_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:281:(.text+0xbb8): undefined reference to `add_callback'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:283:(.text+0xbc9): undefined reference to `set_cell_value'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:288:(.text+0xc19): undefined reference to `destroy_reactor'
/usr/bin/ld.bfd: /tmp/ccdnk2vK.o: in function `test_callbacks_not_called_if_dependencies_change_but_output_value_doesnt_change':
/home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:295:(.text+0xc29): undefined reference to `create_reactor'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:296:(.text+0xc3e): undefined reference to `create_input_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:297:(.text+0xc5a): undefined reference to `create_compute1_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:298:(.text+0xc76): undefined reference to `create_compute1_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:300:(.text+0xc93): undefined reference to `create_compute2_cell'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:303:(.text+0xcbd): undefined reference to `add_callback'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:306:(.text+0xcd7): undefined reference to `set_cell_value'
/usr/bin/ld.bfd: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/c-react/./test_react.c:311:(.text+0xd0f): undefined reference to `destroy_reactor'
collect2: error: ld returned 1 exit status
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