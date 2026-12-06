Let me analyze this task carefully. I need to implement a template language similar to Mustache in `mini-template.js`.

Let me break down the requirements:

## Tags
- `{{name}}` writes a value, HTML-escaped: `&` → `&amp;`, `<` → `&lt;`, `>` → `&gt;`, `"` → `&quot;`, `'` → `&#39;`
- `{{{name}}}` writes without escaping
- `{{#name}}...{{/name}}` is a section
- `{{^name}}...{{/name}}` is an inverted section
- `{{! text }}` a comment (writes nothing)
- Spaces inside braces around the name are allowed: `{{ name }}`, `{{# list }}`
- Text outside tags is copied as is

## Names and values
- A name is `.` (current value) or one or more parts separated by dots (`user.address.city`)
- To find `a.b.c`, look for `a` in current context; if not there, look in enclosing contexts outwards up to `data`. Then follow `b` and `c` from the value found; if any step missing, value is missing.
- Writing a value: missing, `null`, `undefined` write nothing; anything else is written with `String(value)`

## Sections
- Section's value decides:
  - missing, `null`, `undefined`, `false`, `0`, `''`, empty array: nothing
  - non-empty array: content rendered once per element, with that element as current context
  - any other value: content rendered once, with that value as current context
- Inverted section: rendered once (with same context) exactly when a section would render nothing

## Errors
- `unclosed section: NAME` if a section is never closed (innermost if several)
- `unexpected close: NAME` if closing tag doesn't match innermost open section
- `unclosed tag` if `{{` has no matching `}}` (or `}}}` for triple tag)

Let me think about the parsing and rendering.

First, I need to tokenize the template. Let me think about how to parse tags.

A tag starts with `{{` and ends with `}}`. But we need to handle triple braces `{{{`. Let me think...

Actually, `{{{name}}}` has three opening braces and three closing braces. So when I see `{{`, I need to check if it's `{{{` (triple) or `{{` (single).

Let me write a tokenizer that finds all tags and the text between them.

Let me think about the algorithm:

```
function tokenize(template) {
  const tokens = [];
  let i = 0;
  while (i < template.length) {
    const openIndex = template.indexOf('{{', i);
    if (openIndex === -1) {
      // rest is text
      tokens.push({ type: 'text', value: template.slice(i) });
      break;
    }
    // text before tag
    if (openIndex > i) {
      tokens.push({ type: 'text', value: template.slice(i, openIndex) });
    }
    // find closing
    const closeIndex = template.indexOf('}}', openIndex + 2);
    if (closeIndex === -1) {
      throw new Error('unclosed tag');
    }
    // Determine if triple
    // Check if it's a triple tag
    let triple = false;
    if (template[openIndex + 2] === '{') {
      triple = true;
    }
    // ... 
  }
}
```

Wait, let me think about triple tags more carefully. `{{{name}}}`. The `{{` at index 0, then index 2 is `{`, so triple. Then the content is `name`, and closing is `}}}`.

Actually, let me reconsider. When I find `{{` at openIndex, I check if the character at openIndex+2 is `{`. If so, it's a triple tag, and I need to find `}}}` for closing. Otherwise, I look for `}}`.

But there's a subtlety. Consider `{{{name}}}`. If I look for `}}` starting from openIndex+2, I'd find... let me see. `{{{name}}}` - the `}}` would be found at index 8 (the last two braces). But actually the content is `name` and it's a triple tag.

Hmm, let me be careful. Let me handle it this way:

When I find `{{`:
1. Check if next char (index+2) is `{`. If triple, the tag content starts at index+3.
2. Find the closing. For triple, find `}}}`. For single, find `}}`.
3. If not found, throw `unclosed tag`.

Wait, but there's a tricky case. What about `{{{{{name}}}}}`? That's ambiguous but let's not worry about that edge case too much. Actually let me think... `{{{{{` - hmm. Actually this is `{{` followed by `{{{name}}}`? Or `{{{{` ... Let me not overthink.

Actually, let me reconsider the triple detection. A cleaner approach:

When I encounter `{{`:
- Look ahead. If the character at position openIndex+2 is also `{`, then this is a triple-brace tag. The content begins at openIndex+3 and closes at the next `}}}`.
- Otherwise, it's a single-brace tag. Content begins at openIndex+2 and closes at the next `}}`.

Let me trace `{{{name}}}`:
- openIndex = 0 (found `{{` at 0)
- template[2] = '{', so triple
- content starts at 3: `name}}}`
- find `}}}` starting from 3: found at index 7 (positions 7,8,9 are `}}}`)
- content = `name`

Good.

Let me trace `{{name}}`:
- openIndex = 0
- template[2] = 'n', not '{', so single
- content starts at 2: `name}}`
- find `}}` from 2: found at index 4
- content = `name`

Good.

Now let me tokenize into a list of nodes: text nodes and tag nodes.

Tag node has: type (`var`, `escaped`, `section`, `inverted`, `comment`, `close`), name.

Let me parse the content:
- Trim the content.
- If it starts with `!`, it's a comment.
- If it starts with `#`, it's a section. Name is the rest trimmed.
- If it starts with `^`, it's an inverted section. Name is the rest trimmed.
- If it starts with `/`, it's a close. Name is the rest trimmed.
- If it starts with `{{{` (well, after trimming), it's a triple (unescaped).
- Otherwise, it's a var (escaped).

Wait, but for triple tags, the content is `{{{name}}}`. After finding the content (between the braces), the content is `{{{name}}}` minus the outer braces... let me re-check.

Actually, when I extract content for a triple tag, I've already stripped the outer `{{{` and `}}}`. So content = `name`. Then I need to detect that it's a triple tag.

Hmm, let me reconsider. Let me track whether it's triple separately.

Let me restructure:

```
function tokenize(template) {
  const tokens = [];
  let i = 0;
  while (i < template.length) {
    const openIndex = template.indexOf('{{', i);
    if (openIndex === -1) {
      tokens.push({ type: 'text', value: template.slice(i) });
      break;
    }
    if (openIndex > i) {
      tokens.push({ type: 'text', value: template.slice(i, openIndex) });
    }
    // determine triple
    let triple = template[openIndex + 2] === '{';
    let closeMarker = triple ? '}}}' : '}}';
    let closeIndex = template.indexOf(closeMarker, openIndex + (triple ? 3 : 2));
    if (closeIndex === -1) {
      throw new Error('unclosed tag');
    }
    let content = template.slice(
      openIndex + (triple ? 3 : 2),
      closeIndex
    );
    // parse content
    let trimmed = content.trim();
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
      tag = { type: triple ? 'var' : 'var', name: trimmed, triple: triple };
    }
    tokens.push(tag);
    i = closeIndex + closeMarker.length;
  }
  return tokens;
}
```

Wait, there's a subtle issue with triple detection and content extraction. Let me re-examine.

For `{{{name}}}`:
- openIndex = 0
- template[2] = '{', triple = true
- closeMarker = '}}}'
- closeIndex = indexOf('}}}', 3). Content between 3 and closeIndex.
- template = `{{{name}}}`, positions: 0:{, 1:{, 2:{, 3:n, 4:a, 5:m, 6:e, 7:}, 8:}, 9:}
- indexOf('}}}', 3) = 7
- content = template.slice(3, 7) = 'name'
- Good.

For `{{name}}`:
- openIndex = 0
- template[2] = 'n', triple = false
- closeMarker = '}}'
- closeIndex = indexOf('}}', 2). 
- template positions: 0:{,1:{,2:n,3:a,4:m,5:e,6:},7:}
- indexOf('}}', 2) = 6
- content = template.slice(2, 6) = 'name'
- Good.

Now, there's a tricky case for triple tags. What about `{{{name}}}`? We handled it. But what about a case like `{{a}} {{{b}}} {{c}}`? Let me trace:
- i=0, openIndex=0, triple? template[2]='a', no. closeMarker='}}'. closeIndex=indexOf('}}',2)=3. content='a'. token var 'a'. i=5.
- i=5: template[5]=' '. openIndex=indexOf('{{',5). template=`{{a}} {{{b}}} {{c}}`. Let me index: 0:{,1:{,2:a,3:},4:},5: ,6:{,7:{,8:{,9:b,10:},11:},12:},13: ,14:{,15:{,16:c,17:},18:}
- openIndex=indexOf('{{',5)=6. text token ' ' (from 5 to 6). 
- template[8]='{', triple=true. closeMarker='}}}'. closeIndex=indexOf('}}}',9)=11. content=slice(9,11)='b'. token var 'b' triple. i=14.
- i=14: openIndex=indexOf('{{',14)=14. text from 14 to 14 = '' (skip since openIndex==i). template[16]='c', not triple. closeMarker='}}'. closeIndex=indexOf('}}',16)=17. content=slice(16,17)='c'. token var 'c'. i=20.
- i=20 = length, done.

Good.

But wait, there's a subtle issue with the triple detection when there might be false positives. Consider `{{a}}`. What if someone writes `{{{`? Let me not worry.

Actually, wait. There's a real subtlety. What about `{{` followed by content that itself contains `}}`? Like `{{a}}b}}c`? Hmm, the content is `a`, then `b}}c` is text. Let me trace:
- openIndex=0, triple? template[2]='a' no. closeIndex=indexOf('}}',2)=3. content='a'. i=5.
- i=5: text 'b}}c'.
Good.

Now another subtlety: what if a triple tag's content contains `}}`? Like `{{{ a}}b }}}`? Hmm, this is getting complicated. Let me not worry about pathological cases.

Actually wait, there's an important subtlety with the triple detection. Consider `{{{name}}}`. When checking `template[openIndex + 2]`, that's index 2 which is `{`. Good. But what about `{{ {{name}} }}`? That's a weird case with spaces. Let me not worry.

Hmm, but actually there's a real concern. What about a single tag whose content, when we search for `}}`, we might accidentally... no, I think it's fine.

Let me reconsider one thing: the triple detection. Consider `{{{name}}}`. Actually, I realize there might be an issue if we have `{{{` but it's meant to be `{{` + `{`. But per the spec, `{{{name}}}` is the triple syntax, so we treat three braces as triple. I think that's the standard interpretation.

Now, let me think about rendering.

I'll build a tree structure or use a stack-based approach. Let me build a tree.

Actually, let me think about the rendering with a stack. The tokens are a flat list. I'll use a recursive approach or a stack.

Let me think about a tree approach. I'll parse tokens into a list of nodes where sections contain child nodes.

Actually, a cleaner approach: render the token list with a context stack.

Let me define a function that renders a list of tokens given a context stack (array of context objects, innermost last or first?).

Let me think. The "current context" is the top of the stack. When we enter a section, we push the section's value onto the stack.

For name lookup `a.b.c`:
- Start from the innermost context (top of stack) and go outward to `data`.
- Actually, we need to find `a` first. Let me think about the algorithm.

The spec says: "To find `a.b.c`, look for `a` in the current context; if it is not there (the context is not an object, or does not have the property), look in the enclosing contexts, outwards, up to `data`. Then follow `b` and `c` from the value found; if any step is missing, the value is missing."

So the algorithm:
1. Find `a`: iterate from innermost context outward. For each context, if it's an object (or has the property) and has property `a`, use it. Otherwise continue outward.
2. Once we have the value of `a`, follow `b`: from the value of `a`, look at `b`. Hmm, but does `b` also use the context stack? 

Let me re-read: "Then follow `b` and `c` from the value found; if any step is missing, the value is missing."

So once we find `a`, we follow `b` from the value of `a` (i.e., value.a.b), then `c` from that (value.a.b.c). So `b` and `c` are just property accesses, not context lookups.

Wait, but that's a bit unusual. Let me re-read the Mustache spec interpretation here.

"To find `a.b.c`, look for `a` in the current context; if it is not there (the context is not an object, or does not have the property), look in the enclosing contexts, outwards, up to `data`. Then follow `b` and `c` from the value found; if any step is missing, the value is missing."

Yes, so `a` is looked up in the context stack (outwards), and then `b` and `c` are property accesses on the found value. So it's `context.a.b.c` essentially, where `context` is the first context (from innermost outward) that has `a`.

Hmm wait, but actually in Mustache, the lookup for each part is done. Let me re-read carefully. The spec here is specific: only `a` (the first part) is looked up in the context stack. `b` and `c` are just property accesses.

Actually, let me reconsider. This is the "context stack" lookup. In Mustache, the dotted names are handled by: for each part, search the context stack. But this spec says only the first part searches the stack. Let me follow the spec exactly.

Actually, wait. Let me re-read once more: "look for `a` in the current context; if it is not there ..., look in the enclosing contexts, outwards, up to `data`. Then follow `b` and `c` from the value found".

OK so it's clear: only `a` searches the stack. Then `b` and `c` are property accesses on the result.

Hmm, but actually there's ambiguity. Let me think about what "the value found" means. We found `a` in some context. Then we follow `b` from `a`'s value, i.e., `a.b`. Then `c` from `a.b`'s value, i.e., `a.b.c`. These are plain property accesses.

Let me implement:

```
function lookup(name, stack) {
  const parts = name.split('.');
  // find first part in stack
  let value;
  let found = false;
  for (let i = stack.length - 1; i >= 0; i--) {
    const ctx = stack[i];
    if (ctx != null && typeof ctx === 'object' && parts[0] in ctx) {
      value = ctx[parts[0]];
      found = true;
      break;
    }
  }
  if (!found) {
    return MISSING;
  }
  // follow remaining parts
  for (let i = 1; i < parts.length; i++) {
    if (value == null || typeof value !== 'object' || !(parts[i] in value)) {
      return MISSING;
    }
    value = value[parts[i]];
  }
  return value;
}
```

Wait, but what about `.` (current value)? If name is `.`, parts = ['.']. We look for `.` in the context. Hmm. Actually, `.` means the current value. So if name is `.`, we should return the current context's value.

Let me handle `.` specially. If name === '.', return the innermost context (top of stack).

Actually, let me reconsider. When name is `.`, it refers to the current value. In Mustache, `{{.}}` outputs the current section value.

So:
```
if (name === '.') {
  return stack[stack.length - 1]; // current context
}
```

But wait, what if the stack is empty? Then there's no current value. Hmm. Actually `data` is always on the stack, so stack is never empty when rendering. Let me make sure data is always in the stack.

Let me reconsider the lookup for `.`. Actually, let me think: for `.`, should I search the stack for a property named `.`? That doesn't make sense. Let me handle it as: the current context value.

But actually, what if the current context is a value like a number or string? Then `.` returns that value. OK.

Hmm, but there's a subtlety. What if name is `.` and we're at the top level (stack = [data])? Then current context is `data`. So `{{.}}` at top level outputs `String(data)`. That seems reasonable.

Let me now think about the MISSING sentinel. I'll use a special symbol or object.

Now for sections. Let me think about how to render a section.

```
function renderSection(node, stack) {
  const value = lookup(node.name, stack);
  // Determine truthiness
  const truthy = value !== MISSING && value !== null && value !== undefined 
    && value !== false && value !== 0 && value !== '' 
    && !(Array.isArray(value) && value.length === 0);
  // Actually, let me reconsider. 
}
```

Wait, let me re-read the section rules:
- missing, `null`, `undefined`, `false`, `0`, `''` or an empty array: nothing;
- a non-empty array: the content is rendered once per element, with that element as the current context;
- any other value: the content is rendered once, with that value as the current context.

So:
```
function shouldRenderSection(value) {
  if (value === MISSING || value === null || value === undefined) return false;
  if (value === false) return false;
  if (value === 0) return false;
  if (value === '') return false;
  if (Array.isArray(value)) return value.length > 0;
  return true;
}
```

Then:
```
function renderSection(node, stack) {
  const value = lookup(node.name, stack);
  if (!shouldRenderSection(value)) {
    return '';
  }
  if (Array.isArray(value)) {
    // render once per element
    let result = '';
    for (const item of value) {
      result += renderTokens(node.children, [...stack, item]);
    }
    return result;
  } else {
    return renderTokens(node.children, [...stack, value]);
  }
}
```

For inverted sections:
```
function renderInverted(node, stack) {
  const value = lookup(node.name, stack);
  if (!shouldRenderSection(value)) {
    // render once with same context
    return renderTokens(node.children, stack);
  }
  return '';
}
```

Now, the tree building. Let me parse tokens into a tree.

Actually, I realize I should build the tree during tokenization using a stack, or do a separate pass. Let me do a separate pass for clarity.

```
function buildTree(tokens) {
  const root = { children: [] };
  const stack = [root];
  for (const token of tokens) {
    if (token.type === 'text' || token.type === 'var' || token.type === 'comment') {
      stack[stack.length - 1].children.push(token);
    } else if (token.type === 'section' || token.type === 'inverted') {
      const node = { type: token.type, name: token.name, children: [] };
      stack[stack.length - 1].children.push(node);
      stack.push(node);
    } else if (token.type === 'close') {
      // find matching open
      const top = stack[stack.length - 1];
      if (top.type === 'section' || top.type === 'inverted') {
        if (top.name !== token.name) {
          throw new Error(`unexpected close: ${token.name}`);
        }
        stack.pop();
      } else {
        throw new Error(`unexpected close: ${token.name}`);
      }
    }
  }
  if (stack.length > 1) {
    // unclosed section
    const unclosed = stack[stack.length - 1];
    throw new Error(`unclosed section: ${unclosed.name}`);
  }
  return root;
}
```

Wait, but the error for unclosed section should be the innermost one. When we reach the end and stack has more than just root, the innermost unclosed is the top of the stack (stack[stack.length-1]). Let me verify: stack = [root, sectionA, sectionB]. If we're at the end, sectionB is the innermost unclosed. stack[stack.length-1] = sectionB. Good.

But wait, there's a subtlety with the "unexpected close" error. Let me reconsider. The spec says: "unexpected close: NAME if a closing tag does not match the innermost open section". So when we encounter a close tag, we check if it matches the innermost open section (top of stack). If not, throw `unexpected close: NAME` where NAME is the close tag's name.

Hmm, but what if the top of the stack is not a section (e.g., root, or a text node)? That would also be an unexpected close. Let me handle that.

Actually, wait. Let me reconsider the tree-building approach with the stack. The issue is that when I push a section node onto the stack, the top of the stack is always either root or a section node (since only sections get pushed). So `top.type` is always 'section' or 'inverted' when we hit a close (unless it's root). Let me check: root is pushed initially. Sections are pushed. So the stack alternates... no. The stack is [root, section, section, ...]. Text/var nodes are children, not on the stack. So the top of stack is always a section or root.

So when we hit a close:
- If top is root: that means there's no open section, so it's an unexpected close.
- If top is a section: check name match.

Let me refine:
```
} else if (token.type === 'close') {
  const top = stack[stack.length - 1];
  if (top === root || top.name !== token.name) {
    throw new Error(`unexpected close: ${token.name}`);
  }
  stack.pop();
}
```

Hmm wait, but what if top is root? Then top.name is undefined, and token.name is something, so top.name !== token.name would be true. But to be safe, let me check top === root explicitly. Actually if top is root, top.name is undefined, and token.name is a string, so undefined !== string is true, so it throws. That works. But let me keep the explicit check for clarity. Actually, let me reconsider: what if token.name is also undefined? That can't happen for a close tag since it has a name. OK.

Now, let me reconsider the unclosed section detection. After processing all tokens, if stack.length > 1, there's an unclosed section. The innermost is stack[stack.length - 1]. Its name is the one to report.

But wait, what if there are multiple unclosed sections? The spec says "the innermost one if several". So stack[stack.length-1] is correct.

Let me also double check: what if a close matches but there are still unclosed sections below? E.g., `{{#a}}{{#b}}{{/a}}`. Processing:
- push section a. stack = [root, a]
- push section b. stack = [root, a, b]
- close a. top = b. b.name = 'b' !== 'a'. Throw `unexpected close: a`. 

Hmm, is that right? The innermost open section is b, and we got a close for a. So it's an unexpected close. Yes, that's correct per spec.

What about `{{#a}}{{/b}}`? 
- push a. stack = [root, a]
- close b. top = a. a.name = 'a' !== 'b'. Throw `unexpected close: b`. Correct.

What about `{{#a}}`? (never closed)
- push a. stack = [root, a]
- end. stack.length = 2 > 1. Throw `unclosed section: a`. Correct.

What about `{{#a}}{{#b}}`? (two unclosed)
- push a. stack = [root, a]
- push b. stack = [root, a, b]
- end. stack.length = 3 > 1. Innermost = b. Throw `unclosed section: b`. Correct (innermost).

Good.

Now let me think about the rendering function.

```
function renderTokens(tokens, stack) {
  let result = '';
  for (const token of tokens) {
    if (token.type === 'text') {
      result += token.value;
    } else if (token.type === 'comment') {
      // write nothing
    } else if (token.type === 'var') {
      const value = lookup(token.name, stack);
      if (value !== MISSING && value !== null && value !== undefined) {
        let str = String(value);
        if (!token.triple) {
          str = escapeHtml(str);
        }
        result += str;
      }
    } else if (token.type === 'section') {
      result += renderSection(token, stack);
    } else if (token.type === 'inverted') {
      result += renderInverted(token, stack);
    }
  }
  return result;
}
```

Now escapeHtml:
```
function escapeHtml(str) {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}
```

Order matters: `&` must be escaped first. Good.

Now the lookup function. Let me reconsider the `.` case and the stack.

```
const MISSING = Symbol('MISSING');

function lookup(name, stack) {
  if (name === '.') {
    return stack[stack.length - 1];
  }
  const parts = name.split('.');
  let value = MISSING;
  let found = false;
  for (let i = stack.length - 1; i >= 0; i--) {
    const ctx = stack[i];
    if (ctx !== null && typeof ctx === 'object' && Object.prototype.hasOwnProperty.call(ctx, parts[0])) {
      value = ctx[parts[0]];
      found = true;
      break;
    }
  }
  if (!found) {
    return MISSING;
  }
  for (let i = 1; i < parts.length; i++) {
    if (value === null || typeof value !== 'object' || !Object.prototype.hasOwnProperty.call(value, parts[i])) {
      return MISSING;
    }
    value = value[parts[i]];
  }
  return value;
}
```

Hmm, wait. Should I use `hasOwnProperty` or `in`? The spec says "if it is not there (the context is not an object, or does not have the property)". Let me use `in` or hasOwnProperty. Using `in` would include inherited properties. For plain objects and arrays, this usually doesn't matter. Let me use `hasOwnProperty` to be safe, but actually, hmm. Let me think.

Actually, for the "current context" being an object, and we look for a property. If the context is an array, we look for string keys. Let me just use a check that works for both objects and arrays.

Actually, let me reconsider. The context could be an array (when iterating). But we usually don't look up properties on arrays in sections. Hmm. Let me just check `ctx != null && typeof ctx === 'object' && (parts[0] in ctx)`. Using `in` allows inherited props but that's probably fine for this task. Actually, let me use a try or a safe check.

Hmm, let me reconsider. `typeof null === 'object'`, so I need to check `ctx !== null`. Also `typeof [] === 'object'`. And `typeof 'str' === 'string'`. And `typeof 5 === 'number'`.

Let me use:
```
if (ctx != null && typeof ctx === 'object' && parts[0] in ctx) {
```

Wait, `ctx != null` handles both null and undefined. And `typeof ctx === 'object'` handles objects and arrays. Good.

But `parts[0] in ctx` for an array with parts[0] = '0' would be true. That's fine.

Hmm, but there's a subtle issue: what if ctx is a string object or something weird? Let me not worry.

Actually, let me reconsider using `in` vs hasOwnProperty. Consider the case where the context is a plain object created via `{}`. `in` checks the prototype chain too. For example, `constructor in {}` is true (from Object.prototype). But we're looking up specific names, so this is unlikely to cause issues. Let me use `in` for simplicity, but actually let me reconsider.

Hmm, actually there might be edge cases. Let me use hasOwnProperty to be precise: "does not have the property" suggests own property. Let me use:
```
Object.prototype.hasOwnProperty.call(ctx, parts[0])
```

This is cleaner and avoids prototype pollution issues. Let me go with that.

Wait, but for arrays, hasOwnProperty works too. `['a','b'].hasOwnProperty('0')` is true. Good.

Now let me reconsider the section value lookup and rendering.

Let me also reconsider: for a section, when the value is truthy and it's an array, we render once per element with that element as the current context. When it's any other truthy value, we render once with that value as the current context.

But wait, there's a subtlety with the "current context" for `.`. When we render a section with value V, the stack becomes [...stack, V]. So `.` refers to V. Good.

Let me also reconsider: what about when a section's value is a truthy non-array, non-object, like a number or string? Then we render once with that value as context. So `{{#num}}.{{/num}}` with num=5 would output "5". And `{{#str}}.{{/str}}` with str="hello" would output "hello". That seems right per spec.

Now, let me reconsider the inverted section. "An inverted section is rendered once (with the same context) exactly when a section would render nothing." So if the value is falsy/missing, render the children once with the current stack (no change). Good.

Let me now also handle the edge case where a section name lookup returns the current context for `.`. E.g., `{{#.}}...{{/.}}`. If the current value is a non-empty array, iterate; if truthy object, render once; etc. That should work with the lookup returning stack[top].

Now, let me put it all together and also handle the top-level render.

```
export const render = (template, data) => {
  const tokens = tokenize(template);
  const tree = buildTree(tokens);
  return renderTokens(tree.children, [data]);
};
```

Wait, I need to make sure data is always on the stack. Yes, [data].

Let me also reconsider the lookup for the first part when the stack has data at the bottom. For a top-level `{{name}}`, we look for `name` in data. Good.

Let me now trace through some examples.

Example 1: `render("Hello {{name}}!", { name: "World" })`.
- tokens: text "Hello ", var "name", text "!".
- render with stack [data].
- text "Hello " → "Hello "
- var "name": lookup "name" in [data]. data.name = "World". Not missing/null/undefined. escapeHtml("World") = "World". → "World"
- text "!" → "!"
- Result: "Hello World!"

Example 2: `render("{{&raw}}", { raw: "<b>" })` — wait, triple is `{{{raw}}}`. Let me use that.
- `render("{{{raw}}}", { raw: "<b>" })`
- tokens: var "raw" triple.
- lookup "raw" = "<b>". triple, no escape. → "<b>"
- Result: "<b>"

Example 3: HTML escaping. `render("{{x}}", { x: "&\"'" })`.
- escapeHtml("&\"'") = "&amp;&quot;&#39;". 

Let me verify: `&` → `&amp;`, `"` → `&quot;`, `'` → `&#39;`. So "&\"'" → "&amp;&quot;&#39;". Good.

Example 4: Section with array. `render("{{#items}}{{name}}{{/items}}", { items: [{name:'a'}, {name:'b'}] })`.
- section items. lookup items = [{name:'a'}, {name:'b'}]. Non-empty array. Render children once per element.
- element {name:'a'}: stack [data, {name:'a'}]. children: var name. lookup name = 'a'. → "a".
- element {name:'b'}: → "b".
- Result: "ab".

Example 5: Inverted section. `render("{{^items}}none{{/items}}", { items: [] })`.
- inverted items. lookup items = []. Empty array → shouldRenderSection returns false → render children once with same context. → "none".

Example 6: `render("{{^items}}none{{/items}}", { items: [1,2] })`.
- inverted items. lookup = [1,2]. Non-empty array → shouldRenderSection true → render nothing. → "".

Example 7: Nested context lookup. `render("{{a.b}}", { a: { b: 42 } })`.
- lookup "a.b": parts ['a','b']. Find 'a' in [data]. data.a = {b:42}. Then follow b: 42. → "42".

Example 8: Context stack. `render("{{#user}}{{name}}{{/user}}", { user: { name: 'Bob' }, name: 'Alice' })`.
- section user. lookup user = {name:'Bob'}. Render children with stack [data, {name:'Bob'}].
- var name. lookup name: from top, {name:'Bob'}.name = 'Bob'. → "Bob".

Example 9: Comment. `render("{{! comment }}X", {})`.
- comment, then text "X". → "X".

Example 10: Errors.
- `render("{{#a}}", {})` → unclosed section: a.
- `render("{{#a}}{{/b}}", {})` → unexpected close: b.
- `render("{{unclosed", {})` → unclosed tag.

Let me trace the unclosed tag. `render("{{unclosed", {})`.
- tokenize: openIndex = 0. triple? template[2]='u', no. closeMarker='}}'. closeIndex = indexOf('}}', 2) = -1. Throw 'unclosed tag'. 

Now, let me reconsider some tricky parsing cases.

Case: `{{ name }}` with spaces.
- tokenize: openIndex=0. triple? template[2]=' ', no. closeIndex=indexOf('}}', 2). template = "{{ name }}". positions: 0:{,1:{,2: ,3:n,4:a,5:m,6:e,7: ,8:},9:}. indexOf('}}',2)=8. content=slice(2,8)=" name ". trimmed = "name". Not starting with special chars. var name. Good.

Case: `{{# list }}`.
- content trimmed = "# list". starts with '#'. section, name = "list" (slice(1).trim() = " list".trim() = "list"). Good.

Case: `{{! comment }}`.
- content trimmed = "! comment". starts with '!'. comment. Good.

Case

Time is up. Stop thinking and write the final answer now.