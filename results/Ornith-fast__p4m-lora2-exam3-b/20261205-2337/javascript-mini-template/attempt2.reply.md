Looking at the failures, I can see the root cause: in my `lookup` function, for a single-part name like `name`, I set `current = ctx` but only index into it inside the inner loop (which doesn't run for a single part). So it returns the whole context object instead of the property value. This makes `{{#items}}` treat the entire `data` object as the value (truthy, not an array), rendering once with `data` as context — hence empty inner lookups.

The fix is to initialize `current = ctx[parts[0]]`.

mini-template.js
```javascript
const escapeHtml = (str) =>
  str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');

const parseTag = (content) => {
  const t = content.trim();
  if (t.startsWith('!')) return { type: 'comment' };
  if (t.startsWith('#')) return { type: 'section', name: t.slice(1).trim() };
  if (t.startsWith('^')) return { type: 'inverted', name: t.slice(1).trim() };
  if (t.startsWith('/')) return { type: 'close', name: t.slice(1).trim() };
  return { type: 'var', name: t };
};

const lookup = (stack, name) => {
  if (name === '.') return stack[stack.length - 1];
  const parts = name.split('.');
  for (let i = stack.length - 1; i >= 0; i--) {
    const ctx = stack[i];
    if (
      ctx !== null &&
      typeof ctx === 'object' &&
      Object.prototype.hasOwnProperty.call(ctx, parts[0])
    ) {
      let current = ctx[parts[0]];
      let found = true;
      for (let j = 1; j < parts.length; j++) {
        if (current === null || current === undefined || typeof current !== 'object') {
          found = false;
          break;
        }
        current = current[parts[j]];
      }
      return found ? current : undefined;
    }
  }
  return undefined;
};

const parse = (template) => {
  const tokens = [];
  let pos = 0;
  while (pos < template.length) {
    const start = template.indexOf('{{', pos);
    if (start === -1) {
      tokens.push({ type: 'text', value: template.slice(pos) });
      break;
    }
    if (start > pos) {
      tokens.push({ type: 'text', value: template.slice(pos, start) });
    }
    let triple = false;
    let content;
    let end;
    if (template[start + 2] === '{') {
      triple = true;
      end = template.indexOf('}}}', start + 3);
      if (end === -1) throw new Error('unclosed tag');
      content = template.slice(start + 3, end);
      pos = end + 3;
    } else {
      end = template.indexOf('}}', start + 2);
      if (end === -1) throw new Error('unclosed tag');
      content = template.slice(start + 2, end);
      pos = end + 2;
    }
    tokens.push({ type: 'tag', content, triple });
  }

  const root = { type: 'root', children: [] };
  const stack = [root];
  for (const token of tokens) {
    if (token.type === 'text') {
      stack[stack.length - 1].children.push(token);
      continue;
    }
    const tag = parseTag(token.content);
    if (tag.type === 'section' || tag.type === 'inverted') {
      const node = { type: tag.type, name: tag.name, children: [] };
      stack[stack.length - 1].children.push(node);
      stack.push(node);
    } else if (tag.type === 'close') {
      const open = stack[stack.length - 1];
      if (open.type !== 'section' && open.type !== 'inverted') {
        throw new Error(`unexpected close: ${tag.name}`);
      }
      if (open.name !== tag.name) {
        throw new Error(`unexpected close: ${tag.name}`);
      }
      stack.pop();
    } else {
      stack[stack.length - 1].children.push({
        type: tag.type,
        name: tag.name,
        triple: token.triple,
      });
    }
  }
  if (stack.length > 1) {
    throw new Error(`unclosed section: ${stack[stack.length - 1].name}`);
  }
  return root.children;
};

const renderChildren = (children, stack) =>
  children.reduce((acc, node) => acc + renderNode(node, stack), '');

const renderSection = (node, stack, inverted) => {
  const value = lookup(stack, node.name);
  let truthy;
  if (Array.isArray(value)) {
    truthy = value.length > 0;
  } else {
    truthy =
      value !== undefined &&
      value !== null &&
      value !== false &&
      value !== 0 &&
      value !== '';
  }
  if (inverted) truthy = !truthy;
  if (!truthy) return '';
  if (Array.isArray(value)) {
    return value.reduce(
      (acc, item) => acc + renderChildren(node.children, [...stack, item]),
      ''
    );
  }
  return renderChildren(node.children, [...stack, value]);
};

const renderNode = (node, stack) => {
  switch (node.type) {
    case 'text':
      return node.value;
    case 'comment':
      return '';
    case 'var': {
      const value = lookup(stack, node.name);
      if (value === undefined || value === null) return '';
      let str = String(value);
      if (!node.triple) str = escapeHtml(str);
      return str;
    }
    case 'section':
      return renderSection(node, stack, false);
    case 'inverted':
      return renderSection(node, stack, true);
    default:
      return '';
  }
};

export const render = (template, data) => {
  const nodes = parse(template);
  return renderChildren(nodes, [data]);
};
```