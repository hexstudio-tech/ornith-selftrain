// --- decoding -------------------------------------------------------------

const HEX = /[0-9a-fA-F]/;

function decode(str) {
  const withSpaces = str.replace(/\+/g, ' ');

  // Fast path: nothing percent-encoded -> return as-is (with spaces).
  if (withSpaces.indexOf('%') === -1) {
    return withSpaces;
  }

  // Build the raw byte stream: literal characters contribute their UTF-8
  // bytes, `%XX` contributes the raw byte.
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
        bytes.push(
          0xe0 | (cp >> 12),
          0x80 | ((cp >> 6) & 0x3f),
          0x80 | (cp & 0x3f)
        );
      } else {
        bytes.push(
          0xf0 | (cp >> 18),
          0x80 | ((cp >> 12) & 0x3f),
          0x80 | ((cp >> 6) & 0x3f),
          0x80 | (cp & 0x3f)
        );
      }
      i += cp > 0xffff ? 2 : 1;
    }
  }

  // Decode the byte stream as UTF-8; on failure keep the raw text.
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
    let numBytes, mask, cp;
    if (b0 < 0x80) {
      numBytes = 1;
      cp = b0;
    } else if ((b0 & 0xe0) === 0xc0) {
      numBytes = 2;
      mask = 0x1f;
      cp = b0 & mask;
    } else if ((b0 & 0xf0) === 0xe0) {
      numBytes = 3;
      mask = 0x0f;
      cp = b0 & mask;
    } else if ((b0 & 0xf8) === 0xf0) {
      numBytes = 4;
      mask = 0x07;
      cp = b0 & mask;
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

// Parse a decoded key into [name, ...segments], or null if it is not a
// "name followed by bracket segments" form.
function parseKey(key) {
  let i = 0;
  let name = '';
  while (i < key.length && key[i] !== '[') {
    name += key[i++];
  }
  const segments = [];
  while (i < key.length) {
    if (key[i] !== '[') {
      return null; // trailing garbage -> not a bracket key
    }
    let end = key.indexOf(']', i);
    if (end === -1) {
      return null; // unterminated bracket
    }
    segments.push(key.slice(i + 1, end));
    i = end + 1;
  }
  return [name, ...segments];
}

const RESERVED = new Set(['__proto__', 'constructor', 'prototype']);

function hasReserved(name) {
  return RESERVED.has(name);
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
      // plain name
      if (hasReserved(key)) {
        continue;
      }
      set(result, [key], value, true);
      continue;
    }

    const [name, ...segments] = parsed;
    if (hasReserved(name)) {
      continue;
    }
    let ok = true;
    for (const seg of segments) {
      if (hasReserved(seg)) {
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

// Assign `value` at the path given by segments. `plain` = top-level name only.
// If a segment is '' (i.e. `[]`) it appends to an array; otherwise it indexes
// into an object. Missing intermediate objects/arrays are created as needed,
// and a later pair wins (replacing any incompatible existing value).
function set(root, segments, value, plain) {
  let node = root;
  for (let i = 0; i < segments.length; i++) {
    const seg = segments[i];
    const isLast = i === segments.length - 1;
    const isArrayAppend = seg === '';

    if (isLast) {
      if (isArrayAppend) {
        if (!Array.isArray(node)) {
          node = [];
        }
        node.push(value);
      } else {
        node[seg] = value;
      }
      return;
    }

    let next = node[seg];
    const nextIsArrayAppend = isArrayAppend;
    if (next === undefined || next === null || typeof next !== 'object') {
      next = nextIsArrayAppend ? [] : {};
      node[seg] = next;
    } else if (nextIsArrayAppend && !Array.isArray(next)) {
      // needs an array where something else exists -> replace
      next = [];
      node[seg] = next;
    }
    node = next;
  }
}

// --- stringify ------------------------------------------------------------

function encode(str) {
  return encodeURIComponent(str).replace(/%20/g, '+');
}

export const stringify = (object) => {
  const pairs = [];
  if (object !== null && object !== undefined && typeof object === 'object') {
    collect(object, [], pairs);
  }
  return pairs.join('&');
};

function collect(value, path, pairs) {
  if (value === null || value === undefined) {
    return;
  }
  if (Array.isArray(value)) {
    if (value.length === 0) {
      return;
    }
    for (let i = 0; i < value.length; i++) {
      const child = value[i];
      if (child === null || child === undefined) {
        continue;
      }
      if (Array.isArray(child)) {
        collect(child, [...path, ''], pairs);
      } else if (typeof child === 'object') {
        collect(child, [...path, ''], pairs);
      } else {
        pairs.push(encodeKey([...path, '']) + '=' + encode(String(child)));
      }
    }
    return;
  }
  if (typeof value === 'object') {
    const keys = Object.keys(value);
    if (keys.length === 0) {
      return;
    }
    for (const key of keys) {
      const child = value[key];
      if (child === null || child === undefined) {
        continue;
      }
      if (typeof child === 'object') {
        collect(child, [...path, '[' + key + ']'], pairs);
      } else {
        pairs.push(encodeKey([...path, key]) + '=' + encode(String(child)));
      }
    }
    return;
  }
  // primitive at top-level path
  pairs.push(encodeKey(path) + '=' + encode(String(value)));
}

// Build the encoded key for a path. The path is a sequence of tokens that are
// either plain names/segments or '' (representing `[]`).
function encodeKey(path) {
  let out = '';
  for (let i = 0; i < path.length; i++) {
    const token = path[i];
    if (token === '') {
      out += '[]';
    } else {
      if (i === 0) {
        out += encode(token);
      } else {
        out += '[' + encode(token) + ']';
      }
    }
  }
  return out;
}
