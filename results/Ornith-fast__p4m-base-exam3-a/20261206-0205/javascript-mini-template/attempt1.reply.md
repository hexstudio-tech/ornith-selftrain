Looking at this task, I need to implement a Mustache-like template engine with:
- A tokenizer that handles single/triple braces, sections, inverted sections, comments, and closes
- A tree builder that validates section matching and detects errors
- A renderer with context-stack lookup, value escaping, and section logic

Let me trace through the key requirements carefully (HTML escaping order, dotted-name lookup only searching the stack for the first part, section truthiness rules, and the three error conditions) before writing.

mini-template.js
```javascript
const MISSING = Symbol('missing');

const ESCAPE_MAP = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
};

function escapeHtml(str) {
  return str.replace(/[&<>"']/g, (ch) => ESCAPE_MAP[ch]);
}

function tokenize(template) {
  const tokens = [];
  let i = 0;
  const n = template.length;

  while (i < n) {
    const openIndex = template.indexOf('{{', i);
    if (openIndex === -1) {
      tokens.push({ type: 'text', value: template.slice(i) });
      break;
    }
    if (openIndex > i) {
      tokens.push({ type: 'text', value: template.slice(i, openIndex) });
    }

    const triple = template[openIndex + 2] === '{';
    const closeMarker = triple ? '}}}' : '}}';
    const closeIndex = template.indexOf(
      closeMarker,
      openIndex + (triple ? 3 : 2)
    );
    if (closeIndex === -1) {
      throw new Error('unclosed tag');
    }

    const raw = template.slice(openIndex + (triple ? 3 : 2), closeIndex);
    const trimmed = raw.trim();

    let tag;
    if (trimmed.startsWith('!')) {
      tag = { type: 'comment' };
    } else if (trimmed.startsWith('#')) {
      tag = { type: 'section', name: trimmed.slice(1).trim() };
    } else if (trimmed.startsWith('^')) {
      tag = { type: 'inverted', name: trimmed.slice(1).trim() };
    } else if (trimmed.startsWith('/')) {
      tag = { type: 'close', name: trimmed.slice(1).trim() };
    } else {
      tag = { type: 'var', name: trimmed, triple: triple };
    }

    tokens.push(tag);
    i = closeIndex + closeMarker.length;
  }

  return tokens;
}

function buildTree(tokens) {
  const root = { type: 'root', children: [] };
  const stack = [root];

  for (const token of tokens) {
    if (token.type === 'text' || token.type === 'comment' || token.type === 'var') {
      stack[stack.length - 1].children.push(token);
    } else if (token.type === 'section' || token.type === 'inverted') {
      const node = { type: token.type, name: token.name, children: [] };
      stack[stack.length - 1].children.push(node);
      stack.push(node);
    } else if (token.type === 'close') {
      const top = stack[stack.length - 1];
      if (top.type !== 'section' && top.type !== 'inverted' || top.name !== token.name) {
        throw new Error(`unexpected close: ${token.name}`);
      }
      stack.pop();
    }
  }

  if (stack.length > 1) {
    throw new Error(`unclosed section: ${stack[stack.length - 1].name}`);
  }

  return root;
}

function lookup(name, stack) {
  if (name === '.') {
    return stack[stack.length - 1];
  }

  const parts = name.split('.');
  const first = parts[0];

  let value = MISSING;
  for (let i = stack.length - 1; i >= 0; i--) {
    const ctx = stack[i];
    if (
      ctx !== null &&
      typeof ctx === 'object' &&
      Object.prototype.hasOwnProperty.call(ctx, first)
    ) {
      value = ctx[first];
      break;
    }
  }

  if (value === MISSING) {
    return MISSING;
  }

  for (let i = 1; i < parts.length; i++) {
    if (
      value === null ||
      typeof value !== 'object' ||
      !Object.prototype.hasOwnProperty.call(value, parts[i])
    ) {
      return MISSING;
    }
    value = value[parts[i]];
  }

  return value;
}

function sectionIsActive(value) {
  if (value === MISSING || value === null || value === undefined) return false;
  if (value === false || value === 0 || value === '') return false;
  if (Array.isArray(value)) return value.length > 0;
  return true;
}

function renderTokens(tokens, stack) {
  let result = '';

  for (const token of tokens) {
    switch (token.type) {
      case 'text':
        result += token.value;
        break;

      case 'comment':
        break;

      case 'var': {
        const value = lookup(token.name, stack);
        if (value !== MISSING && value !== null && value !== undefined) {
          const str = String(value);
          result += token.triple ? str : escapeHtml(str);
        }
        break;
      }

      case 'section': {
        const value = lookup(token.name, stack);
        if (!sectionIsActive(value)) break;
        if (Array.isArray(value)) {
          for (const item of value) {
            result += renderTokens(token.children, [...stack, item]);
          }
        } else {
          result += renderTokens(token.children, [...stack, value]);
        }
        break;
      }

      case 'inverted': {
        const value = lookup(token.name, stack);
        if (!sectionIsActive(value)) {
          result += renderTokens(token.children, stack);
        }
        break;
      }
    }
  }

  return result;
}

export const render = (template, data) => {
  const tokens = tokenize(template);
  const tree = buildTree(tokens);
  return renderTokens(tree.children, [data]);
};
```