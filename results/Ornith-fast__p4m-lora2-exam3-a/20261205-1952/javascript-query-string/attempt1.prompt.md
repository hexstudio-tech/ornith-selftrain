# Task

# Query string

Implement `parse(text)` and `stringify(object)` in `query-string.js`.

## parse

- A leading `?` is ignored. Pairs are separated by `&`; empty pairs are skipped. In a pair, the key is before the first
  `=` and the value after it; a pair without `=` has the value `""`.
- Keys and values are decoded: `+` is a space, then `%XX` sequences are decoded as UTF-8. If decoding fails, the text is
  kept with only `+` replaced.
- A key is a name followed by zero or more segments in brackets: `a[b][c]`, `list[]`. If the key does not have exactly
  that form (for example `a[b`, `a]`, `[a]`, `a[b]c`), the whole key is a plain name. Brackets are recognised after
  decoding, so `a%5Bb%5D` is the same as `a[b]`.
- `a[b]=1` gives `{ a: { b: '1' } }`; `[]` appends to an array: `a[]=1&a[]=2` gives `{ a: ['1', '2'] }`, and
  `a[][x]=1` gives `{ a: [{ x: '1' }] }` (each `[]` appends a new element).
- A later pair wins: a key set twice keeps the last value, and if a pair needs an object or an array where something else
  is, that something else is replaced.
- A pair whose key has a segment (or name) `__proto__`, `constructor` or `prototype` is ignored.
- The result and the nested objects are plain objects, and values are always strings.

## stringify

The opposite, with keys in insertion order: nested objects become `a[b]=...`, arrays `a[]=...` (an array element that is
an object becomes `a[][key]=...`). Keys and values are encoded with `encodeURIComponent`, then `%20` becomes `+`; brackets
are written as they are. Numbers and booleans are written with `String`; `null`, `undefined`, empty arrays and empty
objects produce nothing. Pairs are joined with `&`, without a leading `?`.

`parse(stringify(x))` gives back `x` when `x` only has strings, objects and arrays of strings.


# Editable files

query-string.js
```
export const parse = (text) => {
  throw new Error('Remove this line and implement the function');
};

export const stringify = (object) => {
  throw new Error('Remove this line and implement the function');
};
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.