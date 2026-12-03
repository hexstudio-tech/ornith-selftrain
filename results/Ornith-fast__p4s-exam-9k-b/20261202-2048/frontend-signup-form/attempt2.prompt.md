The tests failed:
```


Running 6 tests using 1 worker

[1/6] tests/signup.spec.js:23:1 › labels, describedby and initial state



[2/6] tests/signup.spec.js:37:1 › empty submit marks all invalid and focuses name



[3/6] tests/signup.spec.js:44:1 › each rule individually



[4/6] tests/signup.spec.js:63:1 › focus goes to first invalid field



[5/6] tests/signup.spec.js:69:1 › errors clear after correction and success shows



  1) tests/signup.spec.js:69:1 › errors clear after correction and success shows ───────────────────

    Error: expect(locator).toHaveText(expected) failed

    Locator: locator('#success')
    Timeout: 5000ms
    - Expected  - 1
    + Received  + 4

    - Welcome, Ada Lovelace!
    +
    +       Account created
    +       Welcome, Ada Lovelace!
    +     

    Call log:
      - Expect "toHaveText" locator('#success') with timeout 5000ms
      - waiting for locator('#success')
        14 × locator resolved to <div id="success" role="status">…</div>
           - unexpected value "
          Account created
          Welcome, Ada Lovelace!
        "


      75 |   await expect(ok).toBeVisible();
      76 |   await expect(ok).toHaveAttribute('role', 'status');
    > 77 |   await expect(ok).toHaveText('Welcome, Ada Lovelace!');
         |                    ^
      78 |   expect(page.url()).toMatch(/\/index\.html$/);
      79 | });
      80 |
        at /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/frontend-signup-form/tests/signup.spec.js:77:20

    Error Context: ../../test-results/signup-errors-clear-after-correction-and-success-shows/error-context.md


[6/6] tests/signup.spec.js:81:1 › no accessibility violations, with errors shown



  1 failed
    tests/signup.spec.js:69:1 › errors clear after correction and success shows ────────────────────
  5 passed (7.0s)
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:41] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:41] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:41] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:41] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:41] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:41] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:41] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:42] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:42] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:42] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:42] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:42] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:42] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:42] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:42] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:42] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:47] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:47] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:54:47] "GET /app.js HTTP/1.1" 200 -

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.