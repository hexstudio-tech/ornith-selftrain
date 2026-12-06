Looking at the failures, I need to fix:
1. Bracket key parsing (empty names, nested brackets like `[[b]]`, unclosed brackets)
2. The `set` function's container-type logic (append must be honored at every position, not just the last)
3. `stringify` was double-encoding brackets

Let me rewrite both functions cleanly.

path/query-string.js
```js
// --- decoding -------------------------------------------------------------

const HEX = /[0-9a-fA-F]/;

function decode(str) {
  const withSpaces = str.replace(/\+/g, ' ');
  if (withSpaces.indexOf('%') === -1) {
    return withSpaces;
  }

  const bytes = [];
  for (let i = 0; i < withSpaces.length; ) {
    const ch = withSpaces[i];
    if (ch === '%' && i + 2 < withSpaces.length && HEX.test(withSpaces[i + 1]) && HEX.test(withSpaces[i + 2])) {
      bytes.push(parseInt(withSpaces.substr(i + 1, 2), 16));
      i += 3;
    } else {
      const cp = withSpaces.codePointAt(i);
      if (cp < 0x80) {
        bytes.push(cp);
      } else if (cp < 0x800) {
        bytes.push(0xc0 | (cp >> 6), 0x80 | (cp & 0x3f));
      } else if (cp < 0x10000) {
        bytes.push(0xe0 | (cp >> 12), 0x80 | ((cp >> 6) & 0x3f), 0x80 | (cp & 0x3f));
      } else {
        bytes.push(
          0xf0 | (cp >> 18),
          0x80 | ((cp >> 18) & 0x3f),
          0x80 | ((cp >> 6) & 0x3f),
          0x80 | (cp & 0x3f)
        );
      }
      i += cp > 0xffff ? 2 : 1;
    }
  }

  try {
    return utf8Decode(bytes);
  } catch (e) {
    return withSpaces;
  }
}

function utf8Decode(bytes) {
  const out = [];
  let i = 0;
  const n = bytes.length;
  while (i < n) {
    const b0 = bytes[i];
    let numBytes, cp;
    if (b0 < 0x80) {
      numBytes = 1;
      cp = b0;
    } else if ((b0 & 0xe0) === 0xc0) {
      numBytes = 2;
      cp = b0 & 0x1f;
    } else if ((b0 & 0xf0) === 0xe0) {
      numBytes = 3;
      cp = b0 & 0x0f;
    } else if ((b0 & 0xf8) === 0xf0) {
      numBytes = 4;
      cp = b0 & 0x07;
    } else {
      throw new Error('invalid utf-8');
    }
    if (i + numBytes > n) {
      throw new Error('truncated utf-8');
    }
    for (let j = 1; j < numBytes; j++) {
      const b = bytes[i + j];
      if ((b & 0xc0) !== 0x80) {
        throw new Error('invalid utf-8');
      }
      cp = (cp << 6) | (b & 0x3f);
    }
    if (numBytes === 2 && cp < 0x80) throw new Error('overlong');
    if (numBytes === 3 && cp < 0x800) throw new Error('overlong');
    if (numBytes === 4 && cp < 0x10000) throw new Error('overlong');
    if (cp > 0x10ffff) throw new Error('out of range');
    out.push(String.fromCodePoint(cp));
    i += numBytes;
  }
  return out.join('');
}

// --- bracket key parsing --------------------------------------------------

// Returns [name, ...segments] for a valid bracket key, or null otherwise.
// A valid key is a non-empty name followed by zero or more [segment] parts,
// where each segment contains no '[' or ']'.
function parseKey(key) {
  let i = 0;
  let name = '';
  while (i < key.length && key[i] !== '[') {
    name += key[i++];
  }
  if (name === '') {
    return null;
  }
  const segments = [];
  while (i < key.length) {
    if (key[i] !== '[') {
      return null;
    }
    let end = key.indexOf(']', i + 1);
    if (end === -1) {
      return null;
    }
    const seg = key.slice(i + 1, end);
    if (seg.indexOf('[') !== -1 || seg.indexOf(']') !== -1) {
      return null;
    }
    segments.push(seg);
    i = end + 1;
  }
  return [name, ...segments];
}

const RESERVED = new Set(['__proto__', 'constructor', 'prototype']);

function reservedSegment(seg) {
  return RESERVED.has(seg);
}

// --- parse ----------------------------------------------------------------

export const parse = (text) => {
  const result = {};
  let s = typeof text === 'string' ? text : '';
  if (s[0] === '?') {
    s = s.slice(1);
  }
  const pairs = s.split('&');
  for (const pair of pairs) {
    if (pair === '') {
      continue;
    }
    let eq = pair.indexOf('=');
    let rawKey, rawValue;
    if (eq === -1) {
      rawKey = pair;
      rawValue = '';
    } else {
      rawKey = pair.slice(0, eq);
      rawValue = pair.slice(eq + 1);
    }
    const key = decode(rawKey);
    const value = decode(rawValue);

    const parsed = parseKey(key);
    if (parsed === null) {
      if (RESERVED.has(key)) {
        continue;
      }
      set(result, [key], value, true);
      continue;
    }

    const [name, ...segments] = parsed;
    if (RESERVED.has(name)) {
      continue;
    }
    let ok = true;
    for (const seg of segments) {
      if (RESERVED.has(seg)) {
        ok = false;
        break;
      }
    }
    if (!ok) {
      continue;
    }
    set(result, [name, ...segments], value, false);
  }
  return result;
};

// Assign `value` at the path. `plain` means every token is a plain object key
// (no `[]` appends). Otherwise a `''` token means "append to an array".
function set(root, segments, value, plain) {
  let node = root;
  let parent = null;
  let parentKey = null;

  for (let i = 0; i < segments.length; i++) {
    const seg = segments[i];
    const isLast = i === segments.length - 1;
    const isArrayAppend = !plain && seg === '';
    const nextAppend = i + 1 < segments.length && segments[i + 1] === '';

    if (isArrayAppend) {
      if (!Array.isArray(node)) {
        node = [];
        if (parent !== null) {
          parent[parentKey] = node;
        }
      }
    } else {
      if (typeof node !== 'object' || node === null) {
        node = {};
        if (parent !== null) {
          parent[parentKey] = node;
        }
      }
    }

    if (isLast) {
      if (isArrayAppend) {
        node.push(value);
      } else {
        node[seg] = value;
      }
      return;
    }

    let child;
    if (isArrayAppend) {
      child = nextAppend ? [] : {};
      node.push(child);
    } else {
      child = node[seg];
      if (child === undefined || child === null || typeof child !== 'object') {
        child = nextAppend ? [] : {};
        node[seg] = child;
      } else if (nextAppend && !Array.isArray(child)) {
        child = [];
        node[seg] = child;
      } else if (!nextAppend && Array.isArray(child)) {
        child = {};
        node[seg] = child;
      }
    }

    parent = node;
    parentKey = isArrayAppend ? node.length - 1 : seg;
    node = child;
  }
}

// --- stringify ------------------------------------------------------------

function encode(str) {
  return encodeURIComponent(str).replace(/%20/g, '+');
}

export const stringify = (object) => {
  const pairs = [];
  if (object !== null && object !== undefined && typeof object === 'object') {
    const keys = Object.keys(object);
    for (const key of keys) {
      emit(object[key], encode(key), pairs);
    }
  }
  return pairs.join('&');
};

function emit(value, key, pairs) {
  if (value === null || value === undefined) {
    return;
  }
  if (Array.isArray(value)) {
    if (value.length === 0) {
      return;
    }
    for (let i = 0; i < value.length; i++) {
      emit(value[i], key + '[]', pairs);
    }
    return;
  }
  if (typeof value === 'object') {
    const keys = Object.keys(value);
    if (keys.length === 0) {
      return;
    }
    for (const k of keys) {
      emit(value[k], key + '[' + encode(k) + ']', pairs);
    }
    return;
  }
  pairs.push(key + '=' + encode(String(value)));
}
```