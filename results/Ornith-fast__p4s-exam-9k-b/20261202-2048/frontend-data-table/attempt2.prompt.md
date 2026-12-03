The tests failed:
```
('#people tbody tr') with timeout 5000ms
      - waiting for locator('#people tbody tr')
        14 × locator resolved to 0 elements
           - unexpected value "0"


       5 | const people = (page) => page.evaluate(() => window.PEOPLE.map((p) => ({ ...p })));
       6 | async function expectRows(page, list) {
    >  7 |   await expect(rows(page)).toHaveCount(list.length);
         |                            ^
       8 |   const got = await rows(page).evaluateAll((trs) => trs.map((tr) => [...tr.querySelectorAll('td')].map((td) => td.textContent.trim())));
       9 |   expect(got).toEqual(list.map((p) => [p.name, String(p.age), p.city]));
      10 | }
        at expectRows (/home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/frontend-data-table/tests/table.spec.js:7:28)
        at /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/frontend-data-table/tests/table.spec.js:72:9

    Error Context: ../../test-results/table-filter-by-name-or-city-keeps-sort-resets-page/error-context.md


[6/7] tests/table.spec.js:84:1 › no results




[7/7] tests/table.spec.js:93:1 › no accessibility violations



  5 failed
    tests/table.spec.js:15:1 › structure and first page ────────────────────────────────────────────
    tests/table.spec.js:29:1 › pagination ──────────────────────────────────────────────────────────
    tests/table.spec.js:41:1 › sort by age numeric asc/desc with aria-sort ─────────────────────────
    tests/table.spec.js:55:1 › sort by city is stable, then switch to name ─────────────────────────
    tests/table.spec.js:66:1 › filter by name or city, keeps sort, resets page ─────────────────────
  2 passed (28.2s)
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:30:58] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:30:58] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:30:58] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:30:58] "GET /data.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:30:58] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:03] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:03] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:03] "GET /data.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:03] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:09] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:09] "GET /data.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:09] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:09] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:14] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:14] "GET /data.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:14] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:14] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:20] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:20] "GET /data.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:20] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:20] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:25] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:25] "GET /style.css HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:25] "GET /data.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:25] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:25] "GET /index.html HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:25] "GET /app.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:25] "GET /data.js HTTP/1.1" 200 -
[WebServer] 127.0.0.1 - - [02/Dec/2026 21:31:25] "GET /style.css HTTP/1.1" 200 -

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.