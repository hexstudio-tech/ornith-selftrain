The tests failed:
```
ater pair wins (1 ms)
    ✓ dangerous keys are ignored
  stringify
    ✓ plain values
    ✕ nested values (1 ms)
    ✓ nothing for null, undefined and empty containers
    ✕ round trip (1 ms)

  ● parse › nested objects and arrays

    expect(received).toEqual(expected) // deep equality

    - Expected  - 4
    + Received  + 1

      Object {
    -   "l": Array [
    -     "1",
    -     "2",
    -   ],
    +   "l": Object {},
      }

      22 |     expect(parse('a[b]=1&a[c]=2')).toEqual({ a: { b: '1', c: '2' } });
      23 |     expect(parse('a[b][c]=x')).toEqual({ a: { b: { c: 'x' } } });
    > 24 |     expect(parse('l[]=1&l[]=2')).toEqual({ l: ['1', '2'] });
         |                                  ^
      25 |     expect(parse('l[][x]=1&l[][x]=2')).toEqual({ l: [{ x: '1' }, { x: '2' }] });
      26 |     expect(parse('m[k][]=a&m[k][]=b')).toEqual({ m: { k: ['a', 'b'] } });
      27 |     expect(parse('l[][]=1')).toEqual({ l: [['1']] });

      at Object.toEqual (query-string.spec.js:24:34)

  ● parse › keys that are not bracket keys stay plain

    expect(received).toEqual(expected) // deep equality

    - Expected  - 1
    + Received  + 1

      Object {
    -   "[d]": "3",
    +   "": Array [],
        "a[b": "1",
        "c]": "2",
        "e[f]g": "4",
      }

      30 |
      31 |   test('keys that are not bracket keys stay plain', () => {
    > 32 |     expect(parse('a[b=1&c]=2&[d]=3&e[f]g=4')).toEqual({ 'a[b': '1', 'c]': '2', '[d]': '3', 'e[f]g': '4' });
         |                                               ^
      33 |     expect(parse('a[[b]]=1')).toEqual({ 'a[[b]]': '1' });
      34 |   });
      35 |

      at Object.toEqual (query-string.spec.js:32:47)

  ● parse › the later pair wins

    expect(received).toEqual(expected) // deep equality

    - Expected  - 3
    + Received  + 3

      Object {
    -   "a": Array [
    -     "1",
    -   ],
    +   "a": Object {
    +     "x": "2",
    +   },
      }

      39 |     expect(parse('a[b]=2&a=1')).toEqual({ a: '1' });
      40 |     expect(parse('a[]=1&a[x]=2')).toEqual({ a: { x: '2' } });
    > 41 |     expect(parse('a[x]=2&a[]=1')).toEqual({ a: ['1'] });
         |                                   ^
      42 |   });
      43 |
      44 |   test('dangerous keys are ignored', () => {

      at Object.toEqual (query-string.spec.js:41:35)

  ● stringify › nested values

    expect(received).toBe(expected) // Object.is equality

    Expected: "a[b]=1&a[c][d]=2"
    Received: "%5Ba%5D[b]=1&%5Ba%5D[%5Bc%5D][d]=2"

      58 |
      59 |   test('nested values', () => {
    > 60 |     expect(stringify({ a: { b: '1', c: { d: '2' } } })).toBe('a[b]=1&a[c][d]=2');
         |                                                         ^
      61 |     expect(stringify({ l: ['1', '2'], o: [{ x: 'y' }] })).toBe('l[]=1&l[]=2&o[][x]=y');
      62 |     expect(stringify({ 'k k': { 'a b': 'c d' } })).toBe('k+k[a+b]=c+d');
      63 |   });

      at Object.toBe (query-string.spec.js:60:57)

  ● stringify › round trip

    expect(received).toEqual(expected) // deep equality

    - Expected  - 12
    + Received  +  2

      Object {
    -   "deep": Object {
    -     "k": Object {
    -       "v": Array [
    -         "%",
    -       ],
    -     },
    -   },
    +   "": Array [],
    +   "[deep][[k]][[v]][]": "%",
        "empty": "",
    -   "list": Array [
    -     "1",
    -     "",
    -     "x y",
    -   ],
        "q": "a b&c=d+e",
        "we[ird": "ok",
      }

      69 |   test('round trip', () => {
      70 |     const x = { q: 'a b&c=d+e', list: ['1', '', 'x y'], deep: { k: { v: ['%'] } }, 'we[ird': 'ok', empty: '' };
    > 71 |     expect(parse(stringify(x))).toEqual(x);
         |                                 ^
      72 |   });
      73 | });
      74 |

      at Object.toEqual (query-string.spec.js:71:33)

Test Suites: 1 failed, 1 total
Tests:       5 failed, 5 passed, 10 total
Snapshots:   0 total
Time:        0.273 s, estimated 1 s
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