The tests failed:
```
ed) failed

    Locator: locator('#todo-list > li:visible .text')
    Timeout: 5000ms
    - Expected  - 0
    + Received  + 1

      Array [
        "A",
    +   "B",
        "C",
      ]

    Call log:
      - Expect "toHaveText" locator('#todo-list > li:visible .text') with timeout 5000ms
      - waiting for locator('#todo-list > li:visible .text')
        14 × locator resolved to 3 elements


      54 |   await expect(btn('active')).toHaveAttribute('aria-pressed', 'true');
      55 |   await expect(btn('all')).toHaveAttribute('aria-pressed', 'false');
    > 56 |   await expect(page.locator('#todo-list > li:visible .text')).toHaveText(['A', 'C']);
         |                                                               ^
      57 |
      58 |   await btn('completed').click();
      59 |   await expect(page.locator('#todo-list > li:visible .text')).toHaveText(['B']);
        at /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/frontend-todo-app/tests/todo.spec.js:56:63

    Error Context: ../../test-results/todo-filters-with-aria-pressed/error-context.md


[4/6] tests/todo.spec.js:66:1 › clear completed




[5/6] tests/todo.spec.js:77:1 › persists to localStorage and restores on reload





[6/6] tests/todo.spec.js:92:1 › no accessibility violations




  1 failed
    tests/todo.spec.js:44:1 › filters with aria-pressed ────────────────────────────────────────────
  5 passed (7.0s)
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /style.css HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /app.js HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /style.css HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /app.js HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /style.css HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:47] "GET /app.js HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 22:02:53] "GET /index.html HTTP/1.1" 304 -

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.