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
  // A valid bracket key is a non-empty name followed by zero or more [segment].
  const m = key.match(/^([^\[]+)(\[[^\]]*\])*(?![^\[]*\])/);
  if (!m) {
    return { name: key, segments: [] };
  }
  const name = m[1];
  const segments = [...key.matchAll(/\[([^\]]*)\]/g)].map((x) => x[1]);
  return { name, segments };
}

function assign(root, keys, value) {
  let node = root;
  for (let i = 0; i < keys.length - 1; i++) {
    const key = keys[i];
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
  const lastKey = keys[keys.length - 1];
  if (lastKey === '') {
    node.push(value);
  } else {
    node[lastKey] = value;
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

function stringifyValue(value) {
  if (value === null || value === undefined) return null;
  if (Array.isArray(value)) {
    if (value.length === 0) return null;
    const out = [];
    for (const el of value) {
      const v = stringifyValue(el);
      if (v === null) continue;
      out.push('[]=' + v);
    }
    return out.length ? out.join('&') : null;
  }
  if (typeof value === 'object') {
    const keys = Object.keys(value);
    if (keys.length === 0) return null;
    const out = [];
    for (const k of keys) {
      const v = stringifyValue(value[k]);
      if (v === null) continue;
      out.push('[' + encodeComponent(k) + ']=' + v);
    }
    return out.length ? out.join('&') : null;
  }
  return encodeComponent(value);
}

export const stringify = (object) => {
  if (object === null || object === undefined || typeof object !== 'object') {
    return '';
  }
  const out = [];
  for (const key of Object.keys(object)) {
    const v = stringifyValue(object[key]);
    if (v === null) continue;
    out.push(encodeComponent(key) + '=' + v);
  }
  return out.join('&');
};
