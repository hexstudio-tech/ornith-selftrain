The tests failed:
```
FAIL ./query-string.spec.js
  parse
    ✓ plain pairs (2 ms)
    ✓ decoding
    ✕ nested objects and arrays (2 ms)
    ✕ keys that are not bracket keys stay plain
    ✓ the later pair wins
    ✓ dangerous keys are ignored
  stringify
    ✓ plain values
    ✕ nested values
    ✓ nothing for null, undefined and empty containers
    ✕ round trip (1 ms)

  ● parse › nested objects and arrays

    expect(received).toEqual(expected) // deep equality

    - Expected  - 8
    + Received  + 1

      Object {
    -   "l": Array [
    -     Object {
    -       "x": "1",
    -     },
    -     Object {
    -       "x": "2",
    -     },
    -   ],
    +   "l": Array [],
      }

      23 |     expect(parse('a[b][c]=x')).toEqual({ a: { b: { c: 'x' } } });
      24 |     expect(parse('l[]=1&l[]=2')).toEqual({ l: ['1', '2'] });
    > 25 |     expect(parse('l[][x]=1&l[][x]=2')).toEqual({ l: [{ x: '1' }, { x: '2' }] });
         |                                        ^
      26 |     expect(parse('m[k][]=a&m[k][]=b')).toEqual({ m: { k: ['a', 'b'] } });
      27 |     expect(parse('l[][]=1')).toEqual({ l: [['1']] });
      28 |     expect(parse('a%5Bb%5D=1')).toEqual({ a: { b: '1' } });

      at Object.toEqual (query-string.spec.js:25:40)

  ● parse › keys that are not bracket keys stay plain

    expect(received).toEqual(expected) // deep equality

    - Expected  - 2
    + Received  + 4

      Object {
        "[d]": "3",
    -   "a[b": "1",
    +   "a": "1",
        "c]": "2",
    -   "e[f]g": "4",
    +   "e": Object {
    +     "f": "4",
    +   },
      }

      30 |
      31 |   test('keys that are not bracket keys stay plain', () => {
    > 32 |     expect(parse('a[b=1&c]=2&[d]=3&e[f]g=4')).toEqual({ 'a[b': '1', 'c]': '2', '[d]': '3', 'e[f]g': '4' });
         |                                               ^
      33 |     expect(parse('a[[b]]=1')).toEqual({ 'a[[b]]': '1' });
      34 |   });
      35 |

      at Object.toEqual (query-string.spec.js:32:47)

  ● stringify › nested values

    expect(received).toBe(expected) // Object.is equality

    Expected: "a[b]=1&a[c][d]=2"
    Received: "a=[b]=1&[c]=[d]=2"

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

    - Expected  - 13
    + Received  +  4

      Object {
    -   "deep": Object {
    -     "k": Object {
    -       "v": Array [
    -         "%",
    -       ],
    -     },
    -   },
    +   "[]": "x y",
    +   "deep": "[k]=[v]=[]=%",
        "empty": "",
    -   "list": Array [
    -     "1",
    -     "",
    -     "x y",
    -   ],
    +   "list": "[]=1",
        "q": "a b&c=d+e",
    -   "we[ird": "ok",
    +   "we": "ok",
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
Tests:       4 failed, 6 passed, 10 total
Snapshots:   0 total
Time:        0.269 s, estimated 1 s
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