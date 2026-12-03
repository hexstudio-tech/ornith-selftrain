The tests failed:
```
s:77:1 › persists to localStorage and restores on reload ─────────────────────

    Error: expect(received).toEqual(expected) // deep equality

    - Expected  - 1
    + Received  + 1

    @@ -2,9 +2,9 @@
        Object {
          "done": false,
          "text": "Keep me",
        },
        Object {
    -     "done": true,
    +     "done": false,
          "text": "Done one",
        },
      ]

      80 |   await page.getByRole('checkbox', { name: 'Done one', exact: true }).check();
      81 |   const stored = await page.evaluate(() => JSON.parse(localStorage.getItem('todos')));
    > 82 |   expect(stored).toEqual([{ text: 'Keep me', done: false }, { text: 'Done one', done: true }]);
         |                  ^
      83 |
      84 |   await page.evaluate(() => localStorage.setItem('todos', JSON.stringify([{ text: 'From storage', done: true }, { text: 'Second', done: false }])));
      85 |   await page.reload();
        at /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/frontend-todo-app/tests/todo.spec.js:82:18

    Error Context: ../../test-results/todo-persists-to-localStorage-and-restores-on-reload/error-context.md


[6/6] tests/todo.spec.js:92:1 › no accessibility violations




  4 failed
    tests/todo.spec.js:29:1 › toggle, count and delete ─────────────────────────────────────────────
    tests/todo.spec.js:44:1 › filters with aria-pressed ────────────────────────────────────────────
    tests/todo.spec.js:66:1 › clear completed ──────────────────────────────────────────────────────
    tests/todo.spec.js:77:1 › persists to localStorage and restores on reload ──────────────────────
  2 passed (18.1s)
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:10] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /style.css HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /app.js HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /style.css HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:11] "GET /app.js HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:17] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:17] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:17] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:17] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:22] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:22] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:22] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:22] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:28] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:28] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:28] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:28] "GET /index.html HTTP/1.1" 304 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:28] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:28] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:28] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [03/Dec/2026 18:08:28] "GET /index.html HTTP/1.1" 304 -

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.