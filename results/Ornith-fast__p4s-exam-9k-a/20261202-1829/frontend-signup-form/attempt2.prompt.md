The tests failed:
```


Running 6 tests using 1 worker

[1/6] tests/signup.spec.js:23:1 › labels, describedby and initial state



[2/6] tests/signup.spec.js:37:1 › empty submit marks all invalid and focuses name



[3/6] tests/signup.spec.js:44:1 › each rule individually



[4/6] tests/signup.spec.js:63:1 › focus goes to first invalid field



[5/6] tests/signup.spec.js:69:1 › errors clear after correction and success shows



  1) tests/signup.spec.js:69:1 › errors clear after correction and success shows ───────────────────

    Error: expect(locator).toBeHidden() failed

    Locator:  locator('#signup')
    Expected: hidden
    Received: visible
    Timeout:  5000ms

    Call log:
      - Expect "toBeHidden" locator('#signup') with timeout 5000ms
      - waiting for locator('#signup')
        14 × locator resolved to <form hidden="" id="signup" novalidate="">…</form>
           - unexpected value "visible"


      71 |   await fill(page, { name: '  Ada Lovelace ', email: 'ada@example.com', password: 'engine1843', confirm: 'engine1843' });
      72 |   await submit(page);
    > 73 |   await expect(page.locator('#signup')).toBeHidden();
         |                                         ^
      74 |   const ok = page.locator('#success');
      75 |   await expect(ok).toBeVisible();
      76 |   await expect(ok).toHaveAttribute('role', 'status');
        at /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/frontend-signup-form/tests/signup.spec.js:73:41

    Error Context: ../../test-results/signup-errors-clear-after-correction-and-success-shows/error-context.md


[6/6] tests/signup.spec.js:81:1 › no accessibility violations, with errors shown



  1 failed
    tests/signup.spec.js:69:1 › errors clear after correction and success shows ────────────────────
  5 passed (7.6s)
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:04] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:05] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:05] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:05] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:05] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:05] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:05] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:05] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:05] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:05] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:06] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:06] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:06] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:06] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:06] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:06] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:11] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:11] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 19:17:11] "GET /app.js HTTP/1.1" 200 -

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.