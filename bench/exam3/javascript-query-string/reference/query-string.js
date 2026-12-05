const BANNED = new Set(['__proto__', 'constructor', 'prototype']);

const decode = (s) => {
  const plus = s.replace(/\+/g, ' ');
  try {
    return decodeURIComponent(plus);
  } catch {
    return plus;
  }
};

const split = (key) => {
  const m = /^([^[\]]+)((?:\[[^[\]]*\])*)$/.exec(key);
  if (!m) return [key];
  return [m[1], ...[...m[2].matchAll(/\[([^[\]]*)\]/g)].map((x) => x[1])];
};

const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);

export const parse = (text) => {
  const out = {};
  for (const pair of text.replace(/^\?/, '').split('&')) {
    if (pair === '') continue;
    const at = pair.indexOf('=');
    const key = decode(at < 0 ? pair : pair.slice(0, at));
    const value = at < 0 ? '' : decode(pair.slice(at + 1));
    const parts = split(key);
    if (parts.some((p) => BANNED.has(p))) continue;
    let node = out;
    for (let i = 0; i < parts.length; i++) {
      const part = parts[i];
      const last = i === parts.length - 1;
      const nextIsArray = !last && parts[i + 1] === '';
      if (part === '' && i > 0) {
        // node is an array here
        if (last) node.push(value);
        else {
          const child = nextIsArray ? [] : {};
          node.push(child);
          node = child;
        }
        continue;
      }
      if (last) {
        node[part] = value;
      } else {
        const want = nextIsArray ? Array.isArray : isObject;
        if (!want(node[part])) node[part] = nextIsArray ? [] : {};
        node = node[part];
      }
    }
  }
  return out;
};

const encode = (s) => encodeURIComponent(s).replace(/%20/g, '+');

const pairs = (prefix, value, out) => {
  if (value === null || value === undefined) return;
  if (Array.isArray(value)) {
    for (const v of value) pairs(`${prefix}[]`, v, out);
  } else if (typeof value === 'object') {
    for (const [k, v] of Object.entries(value)) pairs(`${prefix}[${encode(k)}]`, v, out);
  } else {
    out.push(`${prefix}=${encode(String(value))}`);
  }
};

export const stringify = (object) => {
  const out = [];
  for (const [k, v] of Object.entries(object)) pairs(encode(k), v, out);
  return out.join('&');
};
