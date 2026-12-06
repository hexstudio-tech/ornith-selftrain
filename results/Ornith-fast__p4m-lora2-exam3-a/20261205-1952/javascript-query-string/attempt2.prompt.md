The tests failed:
```
 } } });
         |                                ^
      24 |     expect(parse('l[]=1&l[]=2')).toEqual({ l: ['1', '2'] });
      25 |     expect(parse('l[][x]=1&l[][x]=2')).toEqual({ l: [{ x: '1' }, { x: '2' }] });
      26 |     expect(parse('m[k][]=a&m[k][]=b')).toEqual({ m: { k: ['a', 'b'] } });

      at Object.toEqual (query-string.spec.js:23:32)

  ● parse › dangerous keys are ignored

    expect(received).toEqual(expected) // deep equality

    - Expected  - 0
    + Received  + 3

      Object {
    +   "b": Object {
    +     "c": "3",
    +   },
        "ok": "1",
      }

      44 |   test('dangerous keys are ignored', () => {
      45 |     const r = parse('__proto__[x]=1&a[constructor]=2&b[prototype][c]=3&ok=1&constructor=4');
    > 46 |     expect(r).toEqual({ ok: '1' });
         |               ^
      47 |     expect({}.x).toBeUndefined();
      48 |     expect(Object.getPrototypeOf(r)).toBe(Object.prototype);
      49 |   });

      at Object.toEqual (query-string.spec.js:46:15)

  ● stringify › plain values

    expect(received).toBe(expected) // Object.is equality

    Expected: "a=1&b=two+words&c=3&d=true"
    Received: "%5Ba%5D=1&%5Bb%5D=two+words&%5Bc%5D=3&%5Bd%5D=true"

      52 | describe('stringify', () => {
      53 |   test('plain values', () => {
    > 54 |     expect(stringify({ a: '1', b: 'two words', c: 3, d: true })).toBe('a=1&b=two+words&c=3&d=true');
         |                                                                  ^
      55 |     expect(stringify({})).toBe('');
      56 |     expect(stringify({ 'a&b': 'c=d', é: 'ü/?' })).toBe('a%26b=c%3Dd&%C3%A9=%C3%BC%2F%3F');
      57 |   });

      at Object.toBe (query-string.spec.js:54:66)

  ● stringify › nested values

    expect(received).toBe(expected) // Object.is equality

    Expected: "a[b]=1&a[c][d]=2"
    Received: "%5Ba%5D%5Bb%5D=1&%5Ba%5D%5Bc%5D%5Bd%5D=2"

      58 |
      59 |   test('nested values', () => {
    > 60 |     expect(stringify({ a: { b: '1', c: { d: '2' } } })).toBe('a[b]=1&a[c][d]=2');
         |                                                         ^
      61 |     expect(stringify({ l: ['1', '2'], o: [{ x: 'y' }] })).toBe('l[]=1&l[]=2&o[][x]=y');
      62 |     expect(stringify({ 'k k': { 'a b': 'c d' } })).toBe('k+k[a+b]=c+d');
      63 |   });

      at Object.toBe (query-string.spec.js:60:57)

  ● stringify › nothing for null, undefined and empty containers

    expect(received).toBe(expected) // Object.is equality

    Expected: "e=x"
    Received: "%5Be%5D=x"

      64 |
      65 |   test('nothing for null, undefined and empty containers', () => {
    > 66 |     expect(stringify({ a: null, b: undefined, c: [], d: {}, e: 'x', f: [null] })).toBe('e=x');
         |                                                                                   ^
      67 |   });
      68 |
      69 |   test('round trip', () => {

      at Object.toBe (query-string.spec.js:66:83)

  ● stringify › round trip

    expect(received).toEqual(expected) // deep equality

    - Expected  - 15
    + Received  +  5

      Object {
    -   "deep": Object {
    -     "k": Object {
    -       "v": Array [
    -         "%",
    -       ],
    -     },
    -   },
    -   "empty": "",
    -   "list": Array [
    -     "1",
    -     "",
    -     "x y",
    -   ],
    -   "q": "a b&c=d+e",
    -   "we[ird": "ok",
    +   "[deep][k][v]": "%",
    +   "[empty]": "",
    +   "[list]": "x y",
    +   "[q]": "a b&c=d+e",
    +   "[we[ird]": "ok",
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
Tests:       6 failed, 4 passed, 10 total
Snapshots:   0 total
Time:        0.278 s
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