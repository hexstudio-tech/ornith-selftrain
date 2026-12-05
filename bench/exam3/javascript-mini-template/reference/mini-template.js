const ESC = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };

const tokenize = (t) => {
  const out = [];
  let i = 0;
  while (i < t.length) {
    const open = t.indexOf('{{', i);
    if (open < 0) {
      out.push({ type: 'text', text: t.slice(i) });
      break;
    }
    if (open > i) out.push({ type: 'text', text: t.slice(i, open) });
    if (t.startsWith('{{{', open)) {
      const close = t.indexOf('}}}', open + 3);
      if (close < 0) throw new Error('unclosed tag');
      out.push({ type: 'raw', name: t.slice(open + 3, close).trim() });
      i = close + 3;
      continue;
    }
    const close = t.indexOf('}}', open + 2);
    if (close < 0) throw new Error('unclosed tag');
    const inner = t.slice(open + 2, close).trim();
    const sigil = inner[0];
    if ('#^/!'.includes(sigil) && inner !== '') out.push({ type: sigil, name: inner.slice(1).trim() });
    else out.push({ type: 'var', name: inner });
    i = close + 2;
  }
  return out;
};

const tree = (tokens) => {
  const root = { children: [] };
  const stack = [root];
  for (const tok of tokens) {
    const top = stack[stack.length - 1];
    if (tok.type === '#' || tok.type === '^') {
      const node = { ...tok, children: [] };
      top.children.push(node);
      stack.push(node);
    } else if (tok.type === '/') {
      if (stack.length === 1 || top.name !== tok.name) throw new Error(`unexpected close: ${tok.name}`);
      stack.pop();
    } else if (tok.type !== '!') {
      top.children.push(tok);
    }
  }
  if (stack.length > 1) throw new Error(`unclosed section: ${stack[stack.length - 1].name}`);
  return root.children;
};

const has = (ctx, key) => ctx !== null && typeof ctx === 'object' && key in Object(ctx);

const lookup = (name, contexts) => {
  if (name === '.') return { found: true, value: contexts[contexts.length - 1] };
  const [first, ...rest] = name.split('.');
  let value;
  let found = false;
  for (let i = contexts.length - 1; i >= 0; i--) {
    if (has(contexts[i], first)) {
      value = contexts[i][first];
      found = true;
      break;
    }
  }
  if (!found) return { found: false };
  for (const part of rest) {
    if (!has(value, part)) return { found: false };
    value = value[part];
  }
  return { found: true, value };
};

const empty = (r) => !r.found || r.value === null || r.value === undefined || r.value === false || r.value === 0 ||
  r.value === '' || (Array.isArray(r.value) && r.value.length === 0);

const show = (r) => (empty(r) && r.value !== 0 && r.value !== false && r.value !== '' ? '' : String(r.value));

const run = (nodes, contexts) => nodes.map((n) => {
  if (n.type === 'text') return n.text;
  const r = lookup(n.name, contexts);
  if (n.type === 'var') return show(r).replace(/[&<>"']/g, (c) => ESC[c]);
  if (n.type === 'raw') return show(r);
  if (n.type === '^') return empty(r) ? run(n.children, contexts) : '';
  if (empty(r)) return '';
  if (Array.isArray(r.value)) return r.value.map((v) => run(n.children, [...contexts, v])).join('');
  return run(n.children, [...contexts, r.value]);
}).join('');

export const render = (template, data) => run(tree(tokenize(template)), [data]);
