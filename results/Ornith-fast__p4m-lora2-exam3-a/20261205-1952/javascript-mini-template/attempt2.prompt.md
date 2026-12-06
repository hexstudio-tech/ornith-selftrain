The tests failed:
```
FAIL ./mini-template.spec.js
  values
    ✓ names, dots and spaces (2 ms)
    ✓ escaping
    ✓ comments
  sections
    ✓ lists (1 ms)
    ✓ false values render nothing
    ✕ other values render once with the value as context (1 ms)
    ✓ names are looked up outwards
    ✓ a dotted name stops at its first part
    ✓ nested sections with the same name
  errors
    ✓ sections that do not match (2 ms)
    ✓ tags that do not end

  ● sections › other values render once with the value as context

    expect(received).toBe(expected) // Object.is equality

    Expected: "on"
    Received: "onoff"

      42 |   test('other values render once with the value as context', () => {
      43 |     expect(render('{{#user}}{{name}} is {{age}}{{/user}}', { user: { name: 'Bo', age: 7 } })).toBe('Bo is 7');
    > 44 |     expect(render('{{#flag}}on{{/flag}}{{^flag}}off{{/flag}}', { flag: true })).toBe('on');
         |                                                                                 ^
      45 |     expect(render('{{#n}}[{{.}}]{{/n}}', { n: 5 })).toBe('[5]');
      46 |     expect(render('{{#s}}<{{.}}>{{/s}}', { s: 'x&y' })).toBe('<x&amp;y>');
      47 |   });

      at Object.toBe (mini-template.spec.js:44:81)

Test Suites: 1 failed, 1 total
Tests:       1 failed, 10 passed, 11 total
Snapshots:   0 total
Time:        0.336 s
Ran all test suites.

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.