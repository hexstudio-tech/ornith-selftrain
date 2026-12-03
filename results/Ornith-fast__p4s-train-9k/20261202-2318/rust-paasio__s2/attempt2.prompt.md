The tests failed:
```
3:9:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- read_byte_literal::read_buffered_chunks stdout ----

thread 'read_byte_literal::read_buffered_chunks' (137941) panicked at src/lib.rs:13:9:
not yet implemented

---- read_byte_literal::read_chunks stdout ----

thread 'read_byte_literal::read_chunks' (137942) panicked at src/lib.rs:13:9:
not yet implemented

---- read_byte_literal::read_passthrough stdout ----

thread 'read_byte_literal::read_passthrough' (137943) panicked at src/lib.rs:13:9:
not yet implemented

---- read_file::read_chunks stdout ----

thread 'read_file::read_chunks' (137945) panicked at src/lib.rs:13:9:
not yet implemented

---- read_file::read_buffered_chunks stdout ----

thread 'read_file::read_buffered_chunks' (137944) panicked at src/lib.rs:13:9:
not yet implemented

---- read_file::read_passthrough stdout ----

thread 'read_file::read_passthrough' (137946) panicked at src/lib.rs:13:9:
not yet implemented

---- read_propagates_errors stdout ----

thread 'read_propagates_errors' (137947) panicked at src/lib.rs:13:9:
not yet implemented

---- read_stats_by_ref_returns_wrapped_reader stdout ----

thread 'read_stats_by_ref_returns_wrapped_reader' (137948) panicked at src/lib.rs:13:9:
not yet implemented

---- read_string::read_buffered_chunks stdout ----

thread 'read_string::read_buffered_chunks' (137949) panicked at src/lib.rs:13:9:
not yet implemented

---- read_string::read_chunks stdout ----

thread 'read_string::read_chunks' (137950) panicked at src/lib.rs:13:9:
not yet implemented

---- read_string::read_passthrough stdout ----

thread 'read_string::read_passthrough' (137951) panicked at src/lib.rs:13:9:
not yet implemented

---- write_byte_literal::sink_buffered_windowed stdout ----

thread 'write_byte_literal::sink_buffered_windowed' (137952) panicked at src/lib.rs:42:9:
not yet implemented

---- write_byte_literal::sink_oneshot stdout ----

thread 'write_byte_literal::sink_oneshot' (137953) panicked at src/lib.rs:42:9:
not yet implemented

---- write_byte_literal::sink_windowed stdout ----

thread 'write_byte_literal::sink_windowed' (137954) panicked at src/lib.rs:42:9:
not yet implemented

---- write_byte_literal::write_passthrough stdout ----

thread 'write_byte_literal::write_passthrough' (137955) panicked at src/lib.rs:42:9:
not yet implemented

---- write_propagates_errors stdout ----

thread 'write_propagates_errors' (137956) panicked at src/lib.rs:42:9:
not yet implemented

---- write_string::sink_buffered_windowed stdout ----

thread 'write_string::sink_buffered_windowed' (137957) panicked at src/lib.rs:42:9:
not yet implemented

---- write_string::sink_oneshot stdout ----

thread 'write_string::sink_oneshot' (137958) panicked at src/lib.rs:42:9:
not yet implemented

---- write_string::sink_windowed stdout ----

thread 'write_string::sink_windowed' (137959) panicked at src/lib.rs:42:9:
not yet implemented

---- write_string::write_passthrough stdout ----

thread 'write_string::write_passthrough' (137960) panicked at src/lib.rs:42:9:
not yet implemented


failures:
    create_stats
    read_byte_literal::read_buffered_chunks
    read_byte_literal::read_chunks
    read_byte_literal::read_passthrough
    read_file::read_buffered_chunks
    read_file::read_chunks
    read_file::read_passthrough
    read_propagates_errors
    read_stats_by_ref_returns_wrapped_reader
    read_string::read_buffered_chunks
    read_string::read_chunks
    read_string::read_passthrough
    write_byte_literal::sink_buffered_windowed
    write_byte_literal::sink_oneshot
    write_byte_literal::sink_windowed
    write_byte_literal::write_passthrough
    write_propagates_errors
    write_string::sink_buffered_windowed
    write_string::sink_oneshot
    write_string::sink_windowed
    write_string::write_passthrough

test result: FAILED. 0 passed; 21 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test paasio`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.