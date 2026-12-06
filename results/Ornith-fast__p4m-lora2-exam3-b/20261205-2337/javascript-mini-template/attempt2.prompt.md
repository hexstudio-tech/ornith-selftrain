The tests failed:
```
 = { s: `<a href="x">Tom & 'Jerry'</a>` };
    > 15 |     expect(render('{{s}}', data)).toBe('&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;');
         |                                   ^
      16 |     expect(render('{{{s}}}', data)).toBe(data.s);
      17 |     expect(render('{{{ s }}}', { s: '&' })).toBe('&');
      18 |   });

      at Object.toBe (mini-template.spec.js:15:35)

  ● sections › lists

    expect(received).toBe(expected) // Object.is equality

    Expected: "[a][b]"
    Received: "[]"

      27 |   test('lists', () => {
      28 |     const data = { items: [{ name: 'a' }, { name: 'b' }] };
    > 29 |     expect(render('{{#items}}[{{name}}]{{/items}}', data)).toBe('[a][b]');
         |                                                            ^
      30 |     expect(render('{{#nums}}{{.}},{{/nums}}', { nums: [1, 2, 3] })).toBe('1,2,3,');
      31 |     expect(render('{{# items }}x{{/ items }}', { items: [] })).toBe('');
      32 |   });

      at Object.toBe (mini-template.spec.js:29:60)

  ● sections › false values render nothing

    expect(received).toBe(expected) // Object.is equality

    Expected: "<>"
    Received: "<yes>"

      34 |   test('false values render nothing', () => {
      35 |     for (const v of [undefined, null, false, 0, '', []]) {
    > 36 |       expect(render('<{{#v}}yes{{/v}}>', { v })).toBe('<>');
         |                                                  ^
      37 |       expect(render('<{{^v}}no{{/v}}>', { v })).toBe('<no>');
      38 |     }
      39 |     expect(render('<{{#missing}}yes{{/missing}}{{^missing}}no{{/missing}}>', {})).toBe('<no>');

      at Object.toBe (mini-template.spec.js:36:50)

  ● sections › other values render once with the value as context

    expect(received).toBe(expected) // Object.is equality

    Expected: "Bo is 7"
    Received: " is "

      41 |
      42 |   test('other values render once with the value as context', () => {
    > 43 |     expect(render('{{#user}}{{name}} is {{age}}{{/user}}', { user: { name: 'Bo', age: 7 } })).toBe('Bo is 7');
         |                                                                                               ^
      44 |     expect(render('{{#flag}}on{{/flag}}{{^flag}}off{{/flag}}', { flag: true })).toBe('on');
      45 |     expect(render('{{#n}}[{{.}}]{{/n}}', { n: 5 })).toBe('[5]');
      46 |     expect(render('{{#s}}<{{.}}>{{/s}}', { s: 'x&y' })).toBe('<x&amp;y>');

      at Object.toBe (mini-template.spec.js:43:95)

  ● sections › names are looked up outwards

    expect(received).toBe(expected) // Object.is equality

    Expected: "a-b-|c+|"
    Received: "|"

      49 |   test('names are looked up outwards', () => {
      50 |     const data = { sep: '-', rows: [{ cells: ['a', 'b'] }, { cells: ['c'], sep: '+' }] };
    > 51 |     expect(render('{{#rows}}{{#cells}}{{.}}{{sep}}{{/cells}}|{{/rows}}', data)).toBe('a-b-|c+|');
         |                                                                                 ^
      52 |     expect(render('{{#a}}{{#b}}{{c.d}}{{/b}}{{/a}}', { a: { c: { d: 'found' } }, b: true })).toBe('found');
      53 |     expect(render('{{#a}}{{x}}{{/a}}', { a: { x: null }, x: 'outer' })).toBe('');
      54 |   });

      at Object.toBe (mini-template.spec.js:51:81)

  ● sections › nested sections with the same name

    expect(received).toBe(expected) // Object.is equality

    Expected: "(12)()"
    Received: "()"

      60 |   test('nested sections with the same name', () => {
      61 |     const data = { t: [{ t: [{ v: 1 }, { v: 2 }] }, { t: [] }] };
    > 62 |     expect(render('{{#t}}({{#t}}{{v}}{{/t}}){{/t}}', data)).toBe('(12)()');
         |                                                             ^
      63 |   });
      64 | });
      65 |

      at Object.toBe (mini-template.spec.js:62:61)

Test Suites: 1 failed, 1 total
Tests:       7 failed, 4 passed, 11 total
Snapshots:   0 total
Time:        0.306 s, estimated 1 s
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