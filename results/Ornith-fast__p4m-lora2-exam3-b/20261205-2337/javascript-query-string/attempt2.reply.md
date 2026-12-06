Looking at the failures, I need to fix:
1. **parse nested arrays**: `l[][x]=1&l[][x]=2` — empty segments must *append* a new element each time (my code treated `[]` as a property key).
2. **parse bracket-key validation**: `a[b`, `e[f]g` etc. must stay plain (my regex incorrectly extracted partial names).
3. **stringify nesting**: nested keys must build a single bracket path (`a[b]=1&a[c][d]=2`), not separate pairs.

Let me rewrite both functions.

query-string.js
```js
const IGNORED = new Set(['__proto__', 'constructor', 'prototype']);

function decodeComponent(str) {
  str = str.replace(/\+/g, ' ');
  try {
    return decodeURIComponent(str);
  } catch (e) {
    return str;
  }
}

function parseKey(key) {
  // Valid bracket key: a non-empty name followed by zero or more [segment],
  // consuming the whole key. Otherwise the whole key is a plain name.
  const m = key.match(/^([^\[]+)(\[[^\]]*\])*(?![^\[]*[\]])$/);
  if (!m) {
    return { name: key, segments: [] };
  }
  const name = m[1];
  const segments = [...key.matchAll(/\[([^\]]*)\]/g)].map((x) => x[1]);
  return { name, segments };
}

function assign(root, keys, value) {
  let node = root;
  for (let i = 0; i < keys.length; i++) {
    const key = keys[i];
    const isLast = i === keys.length - 1;
    if (key === '') {
      // empty segment -> append a new element to the current array
      let child;
      if (isLast) {
        child = value;
      } else {
        const nextKey = keys[i + 1];
        child = nextKey === '' ? [] : {};
      }
      node.push(child);
      node = child;
    } else if (isLast) {
      node[key] = value;
    } else {
      const nextKey = keys[i + 1];
      let child = node[key];
      if (child === undefined) {
        child = nextKey === '' ? [] : {};
        node[key] = child;
      } else if (nextKey === '') {
        if (!Array.isArray(child)) {
          child = [];
          node[key] = child;
        }
      } else {
        if (Array.isArray(child) || typeof child !== 'object' || child === null) {
          child = {};
          node[key] = child;
        }
      }
      node = child;
    }
  }
}

export const parse = (text) => {
  const root = {};
  let s = typeof text === 'string' ? text : '';
  if (s.startsWith('?')) s = s.slice(1);
  const pairs = s.split('&');
  for (const pair of pairs) {
    if (pair === '') continue;
    const eq = pair.indexOf('=');
    const rawKey = eq === -1 ? pair : pair.slice(0, eq);
    const rawValue = eq === -1 ? '' : pair.slice(eq + 1);
    const key = decodeComponent(rawKey);
    const value = decodeComponent(rawValue);
    const { name, segments } = parseKey(key);
    const keys = [name, ...segments];
    if (keys.some((k) => IGNORED.has(k))) continue;
    assign(root, keys, value);
  }
  return root;
};

function encodeComponent(str) {
  return encodeURIComponent(String(str)).replace(/%20/g, '+');
}

function pathToKey(path) {
  let s = encodeComponent(path[0]);
  for (let i = 1; i < path.length; i++) {
    const seg = path[i];
    s += seg === '' ? '[]' : '[' + encodeComponent(seg) + ']';
  }
  return s;
}

function emit(parts, path, value) {
  if (value === null || value === undefined) return;
  if (Array.isArray(value)) {
    if (value.length === 0) return;
    for (const el of value) {
      emit(parts, [...path, ''], el);
    }
  } else if (typeof value === 'object') {
    const keys = Object.keys(value);
    if (keys.length === 0) return;
    for (const k of keys) {
      emit(parts, [...path, k], value[k]);
    }
  } else {
    parts.push({ path, value: String(value) });
  }
}

export const stringify = (object) => {
  if (object === null || object === undefined || typeof object !== 'object') {
    return '';
  }
  const parts = [];
  for (const key of Object.keys(object)) {
    emit(parts, [key], object[key]);
  }
  return parts
    .map((p) => pathToKey(p.path) + '=' + encodeComponent(p.value))
    .join('&');
};
```