Looking at this task, I need to carefully implement `parse` and `stringify` following all the detailed rules.

Let me analyze the key requirements:
- **parse**: decode (`+`→space, `%XX`→UTF-8 with fallback), structured keys (`a[b][c]`), array appends (`[]`), later-pair-wins with type replacement, forbidden keys ignored.
- **stringify**: reverse with insertion order, `encodeURIComponent` then `%20`→`+`, handle arrays/objects/null/undefined/empty.

Let me verify decode behavior: `decodeURIComponent('%E2%9C%93')` → `'✓'` (UTF-8), and it throws on malformed input so the try/catch fallback works.

query-string.js
```js
const FORBIDDEN = new Set(['__proto__', 'constructor', 'prototype']);

function decode(str) {
  try {
    return decodeURIComponent(str.replace(/\+/g, ' '));
  } catch (e) {
    return str.replace(/\+/g, ' ');
  }
}

// Parse a key into { name, segments }. If the key is not exactly
// "name followed by [seg] segments", the whole key is a plain name.
function parseKey(key) {
  const m = key.match(/^([^\[\]]+)(\[[^\[\]]*\])*(?=$|$)/);
  // Ensure the match consumed the entire key
  if (!m || m[0].length !== key.length) {
    return { name: key, segments: [] };
  }
  const name = m[1];
  const segments = [];
  for (let i = 2; i < m.length; i++) {
    if (m[i]) segments.push(m[i].slice(1, -1));
  }
  return { name, segments };
}

export const parse = (text) => {
  const result = Object.create(null);

  let s = typeof text === 'string' ? text : '';
  if (s.startsWith('?')) s = s.slice(1);

  const pairs = s.split('&');
  for (const pair of pairs) {
    if (pair === '') continue;

    const eq = pair.indexOf('=');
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

    const { name, segments } = parseKey(key);

    // Ignore pairs whose key has a forbidden segment or name.
    if (FORBIDDEN.has(name) || segments.some((seg) => FORBIDDEN.has(seg))) {
      continue;
    }

    const path = [name, ...segments];
    let current = result;

    for (let i = 0; i < path.length - 1; i++) {
      const k = path[i];
      const nextKey = path[i + 1];
      const needArray = nextKey === '';
      let child = current[k];
      let replace = false;
      if (child === undefined) {
        replace = true;
      } else if (needArray) {
        replace = !Array.isArray(child);
      } else {
        replace = Array.isArray(child) || typeof child !== 'object';
      }
      if (replace) {
        child = needArray ? [] : {};
        current[k] = child;
      }
      current = child;
    }

    const lastKey = path[path.length - 1];
    if (lastKey === '') {
      // Append to an array.
      if (!Array.isArray(current)) {
        current = current[name] = [];
      }
      current.push(value);
    } else {
      current[lastKey] = value;
    }
  }

  return result;
};

function encode(str) {
  return encodeURIComponent(str).replace(/%20/g, '+');
}

function emit(obj, prefix, out) {
  if (obj === null || obj === undefined) return;

  if (Array.isArray(obj)) {
    for (const item of obj) {
      if (item === null || item === undefined) continue;
      if (Array.isArray(item) || (typeof item === 'object' && item !== null)) {
        emit(item, prefix + '[]', out);
      } else {
        out.push(encode(prefix) + '=' + encode(String(item)));
      }
    }
    return;
  }

  if (typeof obj === 'object') {
    for (const key of Object.keys(obj)) {
      const val = obj[key];
      if (val === null || val === undefined) continue;
      if (Array.isArray(val) || (typeof val === 'object')) {
        emit(val, prefix + '[' + key + ']', out);
      } else {
        out.push(encode(prefix + '[' + key + ']') + '=' + encode(String(val)));
      }
    }
    return;
  }

  out.push(encode(prefix) + '=' + encode(String(obj)));
}

export const stringify = (object) => {
  if (object === null || object === undefined || typeof object !== 'object') {
    return '';
  }
  const out = [];
  emit(object, '', out);
  return out.join('&');
};
```