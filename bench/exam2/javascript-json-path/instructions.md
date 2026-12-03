# JSON path

Write three functions that read and change JSON-like data (plain objects, arrays, strings, numbers, booleans, `null`)
through a path. **The data passed in is never modified.**

```js
get(data, path)
set(data, path, value)
remove(data, path)
```

## Paths

A path is a string made of steps: `users[0].name`, `[2][0]`, `a["key with . and ]"].b`.

- a **name**: one or more characters other than `.`, `[` and `]`. It follows a `.`, except at the start of the path;
- an **index**: `[` digits `]`;
- a **quoted name**: `["..."]`, for names with any character. Inside, `\"` is a quote and `\\` a backslash; a backslash
  before anything else is an error. The name may be empty: `[""]`.

The empty string is the path of the whole data. Any other text that does not follow these rules throws an `Error` with the
message `invalid path: ` followed by the path, before looking at the data.

Name steps only work on plain objects, and only on their **own** properties. Index steps only work on arrays.

## Functions

- `get` returns the value, or `undefined` if any step does not find something.
- `set` returns new data with the value at that path.
  - Objects and arrays that are missing on the way are created: an array if the next step is an index, else an object.
    A missing element or property counts as missing; a `null` does not.
  - Setting an index beyond the end of an array fills the gap with `null`.
  - If a step finds something of the wrong kind (a name step on an array, a number or `null`; an index step on an object, …) it
    throws an `Error` with the message `type mismatch: ` followed by the path.
- `remove` returns new data without that property, or without that array element (the next ones move back by one). If there
  is nothing at the path, it returns the **same** data (`===`). Removing the empty path returns `undefined`.

## Sharing

`set` and `remove` copy only the objects and arrays on the path: every other part of the result is the same object (`===`) as
in the input. If `set` puts a value that is already there (`Object.is`), it returns the same data.
