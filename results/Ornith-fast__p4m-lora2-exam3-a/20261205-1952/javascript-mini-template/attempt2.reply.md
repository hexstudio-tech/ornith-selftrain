The failing test reveals a bug: an inverted section (`{{^flag}}`) with a non-empty value (`flag: true`) is incorrectly rendering its content. In my `renderChild`, after the empty-check branch, I forgot to handle the case where an inverted section has a non-empty value (it should render nothing).

Let me fix the section handling:

mini-template.js
```javascript
const escapeHtml = (str) =>
  String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');

const isObject = (v) => v !== null && typeof v === 'object';

const hasOwn = (obj, key) =>
  Object.prototype.hasOwnProperty.call(obj, key);

// Tokenize the template into a flat list of nodes.
const tokenize = (template) => {
  const tokens = [];
  let i = 0;
  const n = template.length;

  while (i < n) {
    const open = template.indexOf('{{', i);
    if (open === -1) {
      tokens.push({ type: 'text', value: template.slice(i) });
      break;
    }
    if (open > i) {
      tokens.push({ type: 'text', value: template.slice(i, open) });
    }

    // Determine whether this is a triple tag by inspecting the char after {{.
    const triple = template[open + 2] === '{';
    const delim = triple ? '}}}' : '}}';
    const close = template.indexOf(delim, open + (triple ? 3 : 2));
    if (close === -1) {
      throw new Error('unclosed tag');
    }

    const content = template.slice(open + (triple ? 3 : 2), close);
    const raw = template.slice(open + 2, close);

    if (triple) {
      tokens.push({ type: 'triple', name: content.trim() });
    } else if (raw.startsWith('!')) {
      tokens.push({ type: 'comment' });
    } else {
      const name = content.trim();
      if (name.startsWith('/')) {
        tokens.push({ type: 'close', name: name.slice(1).trim() });
      } else if (name.startsWith('#')) {
        tokens.push({ type: 'open', name: name.slice(1).trim(), inverted: false });
      } else if (name.startsWith('^')) {
        tokens.push({ type: 'open', name: name.slice(1).trim(), inverted: true });
      } else {
        tokens.push({ type: 'variable', name });
      }
    }

    i = close + delim.length;
  }

  return tokens;
};

// Build a nested tree from the flat token list, validating section nesting.
const buildTree = (tokens) => {
  const root = { type: 'root', children: [] };
  const stack = [root];

  for (const token of tokens) {
    const parent = stack[stack.length - 1];
    switch (token.type) {
      case 'text':
      case 'variable':
      case 'triple':
      case 'comment':
        parent.children.push(token);
        break;
      case 'open': {
        const section = { type: 'section', name: token.name, inverted: token.inverted, children: [] };
        parent.children.push(section);
        stack.push(section);
        break;
      }
      case 'close': {
        const section = stack.pop();
        if (section === root || section.name !== token.name) {
          throw new Error(`unexpected close: ${token.name}`);
        }
        break;
      }
    }
  }

  if (stack.length > 1) {
    throw new Error(`unclosed section: ${stack[stack.length - 1].name}`);
  }

  return root;
};

// Look up a dotted name, searching the context stack from current outward.
const lookup = (name, stack) => {
  if (name === '.') {
    return stack[stack.length - 1];
  }

  const parts = name.split('.');
  let startIdx = -1;
  for (let i = stack.length - 1; i >= 0; i--) {
    const ctx = stack[i];
    if (isObject(ctx) && hasOwn(ctx, parts[0])) {
      startIdx = i;
      break;
    }
  }
  if (startIdx === -1) {
    return undefined;
  }

  let value = stack[startIdx][parts[0]];
  for (let i = 1; i < parts.length; i++) {
    if (!isObject(value) || !hasOwn(value, parts[i])) {
      return undefined;
    }
    value = value[parts[i]];
  }
  return value;
};

const isSectionEmpty = (value) => {
  if (value === undefined || value === null) return true;
  if (value === false) return true;
  if (value === 0) return true;
  if (value === '') return true;
  if (Array.isArray(value) && value.length === 0) return true;
  return false;
};

const writeValue = (value) => {
  if (value === undefined || value === null) return '';
  return String(value);
};

const renderNode = (node, stack) => {
  let out = '';
  for (const child of node.children) {
    out += renderChild(child, stack);
  }
  return out;
};

const renderChild = (child, stack) => {
  switch (child.type) {
    case 'text':
      return child.value;
    case 'comment':
      return '';
    case 'variable': {
      const value = lookup(child.name, stack);
      return value === undefined || value === null ? '' : escapeHtml(String(value));
    }
    case 'triple': {
      const value = lookup(child.name, stack);
      return writeValue(value);
    }
    case 'section': {
      const value = lookup(child.name, stack);
      if (isSectionEmpty(value)) {
        // A section renders nothing; an inverted section renders here.
        return child.inverted ? renderNode(child, stack) : '';
      }
      // Non-empty value: a normal section renders, an inverted section renders nothing.
      if (child.inverted) {
        return '';
      }
      if (Array.isArray(value)) {
        let out = '';
        for (const item of value) {
          out += renderNode(child, stack.concat(item));
        }
        return out;
      }
      return renderNode(child, stack.concat(value));
    }
    default:
      return '';
  }
};

export const render = (template, data) => {
  const tree = buildTree(tokenize(template));
  return renderNode(tree, [data]);
};
```