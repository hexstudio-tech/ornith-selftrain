Let me analyze this task carefully. I need to implement a template rendering engine similar to Mustache.js.

Let me break down the requirements:

## Tags
- `{{name}}` writes a value, HTML-escaped: `&` `<` `>` `"` `'` become `&amp;` `&lt;` `&gt;` `&quot;` `&#39;`.
- `{{{name}}}` writes it without escaping.
- `{{#name}}...{{/name}}` is a section
- `{{^name}}...{{/name}}` is an inverted section
- `{{! text }}` a comment (writes nothing)
- Spaces inside braces around the name are allowed: `{{ name }}`, `{{# list }}`
- Text outside tags is copied as it is

## Names and values
- A name is `.` (current value) or one or more parts separated by dots (`user.address.city`)
- To find `a.b.c`, look for `a` in current context; if not there, look in enclosing contexts outwards up to `data`
- Then follow `b` and `c` from the value found; if any step is missing, value is missing

Writing a value:
- missing, `null`, `undefined` write nothing
- anything else is written with `String(value)`

## Sections
A section's value decides:
- missing, `null`, `undefined`, `false`, `0`, `''` or empty array: nothing
- non-empty array: render once per element, with that element as current context
- any other value: render once, with that value as current context

Inverted section: rendered once (with same context) exactly when a section would render nothing.

## Errors
- `unclosed section: NAME` if a section is never closed (innermost if several)
- `unexpected close: NAME` if a closing tag doesn't match innermost open section
- `unclosed tag` if `{{` has no matching `}}` (or `}}}` for triple tag)

Let me think about the parsing approach.

First, I need to parse the template into a list of nodes. There are two main types of nodes:
1. Text nodes
2. Tag nodes (which can be: variable, triple variable, section open, section close, inverted section open, inverted section close, comment)

Let me think about how to tokenize the template.

I'll scan through the template looking for `{{`. When I find one, I look for the matching `}}`. 

Let me think about the parsing more carefully.

A tag starts with `{{`. Then:
- If followed by `!`, it's a comment
- If followed by `{`, it's a triple variable
- Otherwise, it's a variable, section open, section close, or inverted section

Let me write a tokenizer.

```javascript
function tokenize(template) {
  const tokens = [];
  let i = 0;
  while (i < template.length) {
    const next = template.indexOf('{{', i);
    if (next === -1) {
      // rest is text
      tokens.push({ type: 'text', value: template.slice(i) });
      break;
    }
    if (next > i) {
      tokens.push({ type: 'text', value: template.slice(i, next) });
    }
    // found {{ at next
    // find closing }}
    const close = template.indexOf('}}', next + 2);
    if (close === -1) {
      throw new Error('unclosed tag');
    }
    const content = template.slice(next + 2, close);
    // check for triple
    if (content.startsWith('{')) {
      // triple tag
      const tripleContent = content.slice(1);
      if (tripleContent.endsWith('}')) {
        // valid triple
        const name = tripleContent.slice(0, -1).trim();
        tokens.push({ type: 'triple', name });
      } else {
        throw new Error('unclosed tag');
      }
    } else if (content.startsWith('!')) {
      // comment
      tokens.push({ type: 'comment' });
    } else {
      // variable, section, etc.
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
    i = close + 2;
  }
  return tokens;
}
```

Wait, I need to be careful about the triple tag detection. Let me reconsider.

For a triple tag `{{{name}}}`, the content between `{{` and `}}` is `{{name}`. So `content` starts with `{`. Then I check if it ends with `}`. If `content` is `{{name}`, then after removing the first `{`, I get `{name}`, and I check if it ends with `}`. Yes. So `tripleContent` = `{name}`, and I remove the last `}` to get `name`.

Hmm wait, let me reconsider. `content` = everything between `{{` and `}}`. For `{{{name}}}`, that's `{{name}`. So:
- `content.startsWith('{')` → true
- `tripleContent = content.slice(1)` = `{name}`
- `tripleContent.endsWith('}')` → true
- `name = tripleContent.slice(0, -1)` = `name`

Good.

But wait, what if someone writes `{{{{name}}}}`? That would be ambiguous. Let me not worry about that edge case too much, but let me handle it reasonably.

Actually, let me reconsider the closing detection. For `{{{name}}}`, when I search for `}}` starting from `next + 2`, I'd find it at the right place. Let me trace:
- `template` = `{{{name}}}`
- `next` = 0 (position of `{{`)
- `close` = indexOf('}}', 2). The string is `{{{name}}}`. Positions: 0:{, 1:{, 2:{, 3:n, 4:a, 5:m, 6:e, 7:}, 8:}, 9:}. So indexOf('}}', 2) finds at position 7. So `close` = 7.
- `content` = slice(2, 7) = `{{name}`
- Good.

Now, there's a subtlety. What about `}}}` for a triple tag? The error message says "unclosed tag if a `{{` has no matching `}}` (or `}}}` for a triple tag)". So for a triple tag, we need `}}}`. But actually, the way I've written it, I search for `}}` and then check if there's an extra `{` at the start and `}` at the end. Let me think about whether this handles the triple case correctly.

Actually, let me reconsider. The issue is: how do I distinguish `{{{{name}}}}`? Let me think... Actually this is an edge case. Let me focus on the main cases.

Hmm, but there's a subtle issue with how I detect the closing `}}`. Consider `{{{name}}}`. If I search for `}}` from position 2, I find it at position 7 (the first `}}`). But actually the triple tag needs `}}}`. Let me reconsider.

For `{{{name}}}`:
- The full tag is `{{{name}}}`.
- Between `{{` (positions 0-1) and the closing, we have `{{name}` then `}}`.
- Wait, `{{{name}}}` has 3 `{` at start and 3 `}` at end.
- `{{` matches positions 0-1.
- Then content should be `{{name}` (positions 2-6), and closing `}}` at positions 7-8.
- But there are 3 `}` at the end (positions 7, 8, 9). So the closing `}}` is at positions 8-9, not 7-8.

Hmm, this is getting confusing. Let me recount.

`{{{name}}}`:
- Position 0: `{`
- Position 1: `{`
- Position 2: `{`
- Position 3: `n`
- Position 4: `a`
- Position 5: `m`
- Position 6: `e`
- Position 7: `}`
- Position 8: `}`
- Position 9: `}`

So `{{` is at positions 0-1. Then I search for `}}` from position 2. The first `}}` is at positions 7-8. So `close` = 7. `content` = slice(2, 7) = `{{name}`. 

Then `content.startsWith('{')` → true. `tripleContent = slice(1)` = `{name}`. `tripleContent.endsWith('}')` → true. `name = slice(0, -1)` = `name`. 

But wait, this used positions 7-8 as the closing `}}`, leaving position 9 as a stray `}`. That would then be treated as text `}`. That's wrong!

Hmm. Let me reconsider. For a triple tag, I should search for `}}}` not `}}`.

Actually, let me reconsider the whole approach. Let me think about how Mustache does it.

Actually, the cleanest way: when I find `{{`, I look at what follows.

Let me reconsider. Let me look for the closing delimiter based on the type.

Approach:
1. Find `{{`.
2. Look at the character after `{{`.
3. If it's `{`, this might be a triple tag. Search for `}}}`.
4. If it's `!`, it's a comment. Search for `}}`.
5. Otherwise, search for `}}`.

Wait, but for a triple tag `{{{name}}}`, after `{{` (positions 0-1), the next char (position 2) is `{`. So I search for `}}}`. In `{{{name}}}`, searching for `}}}` from position 3... positions 7,8,9 are `}}}`. So close = 7. content = slice(2, 7) = `{{name}`. Hmm, but that still has the issue.

Let me reconsider. Maybe I should extract content differently.

Let me reconsider: for a triple tag, the format is `{{{name}}}`. The `{{` opens, then there's another `{`, then name, then `}}}` closes. Wait no.

`{{{name}}}` = `{{` + `{{name}}` ... no.

Let me think of it as: `{{{` opens (three braces), `name`, `}}}` closes (three braces).

So:
- `{{` at positions 0-1.
- Then I see `{` at position 2, so it's a triple.
- The content is between position 3 and the closing `}}}`.
- Search for `}}}` from position 3. In `{{{name}}}`, positions 7,8,9 = `}}}`. So close at 7.
- Content = slice(3, 7) = `name`. 

Hmm, that's cleaner. Let me redo.

Actually, let me restructure. When I find `{{` at position `next`:
- Check `template[next+2]`.
- If it's `{`, triple tag: search for `}}}` starting from `next+3`. The content is between `next+3` and the found position.
- Else, search for `}}` starting from `next+2`. The content is between `next+2` and the found position.

Wait, but for a triple tag, after `{{`, the next char is `{`. So content starts at `next+3`. And I search for `}}}`.

Let me re-trace `{{{name}}}`:
- `next` = 0.
- `template[2]` = `{`. Triple tag.
- Search for `}}}` from position 3. Found at 7.
- Content = slice(3, 7) = `name`.
- name = `name`. 

Now for a regular tag `{{name}}`:
- `next` = 0.
- `template[2]` = `n`. Not `{`.
- Search for `}}` from position 2. In `{{name}}`, positions 5,6 = `}}`. close = 5.
- Content = slice(2, 5) = `name`.
- name = `name`. 

Now for `{{ name }}`:
- `next` = 0.
- `template[2]` = ` `. Not `{`.
- Search for `}}` from position 2. In `{{ name }}`, positions 7,8 = `}}`. close = 7.
- Content = slice(2, 7) = ` name `.
- name = ` name `.trim() = `name`. 

Now for the comment `{{! text }}`:
- `next` = 0.
- `template[2]` = `!`. Not `{`.
- Search for `}}` from position 2. Found.
- Content = slice(2, close) = `! text `.
- startsWith('!') → comment. 

Now, the issue with detecting triple: what if content is `{{` but it's actually meant to be something else? Let me not overthink.

Actually wait, there's a subtle issue. Consider `{{#list}}{{name}}{{/list}}`. Let me trace the `{{#list}}`:
- `next` = 0.
- `template[2]` = `#`. Not `{`.
- Search for `}}` from position 2. In `{{#list}}`, positions 7,8 = `}}`. close = 7.
- Content = slice(2, 7) = `#list`.
- name = `#list`.trim() = `#list`. startsWith('#') → open, name = `list`. 

OK here's another subtle issue. When searching for `}}`, I need to make sure I don't accidentally match inside a triple. But since I check for `{` first, that should be fine.

But wait, there's the case where the content itself contains `}}`. Like `{{a}}b}}c`. Hmm, but that's a malformed template. Let me not worry.

Actually, let me reconsider the unclosed tag detection. The error is `unclosed tag` if `{{` has no matching `}}` (or `}}}` for triple). So:
- For a regular/comment tag, if no `}}` found, throw `unclosed tag`.
- For a triple tag, if no `}}}` found, throw `unclosed tag`.

Let me now think about building the AST.

I'll parse tokens into a tree. Let me use a stack-based approach.

```javascript
function buildTree(tokens) {
  const root = { type: 'root', children: [] };
  const stack = [root];
  
  for (const token of tokens) {
    const current = stack[stack.length - 1];
    if (token.type === 'text' || token.type === 'variable' || token.type === 'triple' || token.type === 'comment') {
      current.children.push(token);
    } else if (token.type === 'open') {
      const section = { type: 'section', name: token.name, inverted: token.inverted, children: [] };
      current.children.push(section);
      stack.push(section);
    } else if (token.type === 'close') {
      const section = stack.pop();
      if (section === root) {
        throw new Error(`unexpected close: ${token.name}`);
      }
      if (section.name !== token.name) {
        throw new Error(`unexpected close: ${token.name}`);
      }
    }
  }
  
  if (stack.length > 1) {
    const unclosed = stack[stack.length - 1];
    throw new Error(`unclosed section: ${unclosed.name}`);
  }
  
  return root;
}
```

Wait, I need to double check the "unexpected close" logic. When I pop a section and it doesn't match, I throw. But I've already popped it. That's fine since I'm throwing.

But there's a subtlety: what if the close matches the root? That means there's a `{{/name}}` with no opening section. In that case, `stack.pop()` returns root, and I throw `unexpected close`. Good.

Now for rendering.

```javascript
function renderNode(node, contextStack, data) {
  let result = '';
  for (const child of node.children) {
    result += renderChild(child, contextStack, data);
  }
  return result;
}

function renderChild(child, contextStack, data) {
  if (child.type === 'text') {
    return child.value;
  } else if (child.type === 'comment') {
    return '';
  } else if (child.type === 'variable') {
    const value = lookup(child.name, contextStack, data);
    if (value === undefined || value === null) return '';
    return escape(String(value));
  } else if (child.type === 'triple') {
    const value = lookup(child.name, contextStack, data);
    if (value === undefined || value === null) return '';
    return String(value);
  } else if (child.type === 'section') {
    return renderSection(child, contextStack, data);
  }
}
```

Now the lookup function. A name is either `.` or `a.b.c`.

For `.`, the value is the current context (top of stack).

For `a.b.c`, I look for `a` in the context stack from top to bottom. Once I find `a`, I follow `b` and `c`.

```javascript
function lookup(name, contextStack, data) {
  const parts = name.split('.');
  
  if (name === '.') {
    // current value
    return contextStack[contextStack.length - 1];
  }
  
  // Find first part
  let currentContext;
  let found = false;
  for (let i = contextStack.length - 1; i >= 0; i--) {
    const ctx = contextStack[i];
    if (ctx !== null && typeof ctx === 'object' && parts[0] in ctx) {
      currentContext = ctx[parts[0]];
      found = true;
      break;
    }
    // Also handle array? Hmm.
  }
  
  if (!found) {
    return undefined; // missing
  }
  
  // Follow remaining parts
  let value = currentContext;
  for (let i = 1; i < parts.length; i++) {
    if (value === null || value === undefined || typeof value !== 'object' || !(parts[i] in value)) {
      return undefined; // missing
    }
    value = value[parts[i]];
  }
  
  return value;
}
```

Wait, there's a subtlety with the lookup. The spec says: "look for `a` in the current context; if it is not there (the context is not an object, or does not have the property), look in the enclosing contexts, outwards, up to `data`."

So I look through the context stack. The context stack includes `data` at the bottom. Let me make sure `data` is in the stack.

Actually, let me think about the context stack. Initially, the stack is `[data]`. When entering a section, I push the value.

But wait, there's a subtlety with arrays. When rendering a section over an array, each element becomes the current context. But Mustache has special "context stack" behavior where it also adds the array itself. Let me re-read the spec.

"a non-empty array: the content is rendered once per element, with that element as the current context"

So just the element, not the array. OK, simpler than Mustache.

Let me reconsider the lookup. The spec says "look for `a` in the current context". The current context is the top of the stack. If `a` is not there, look in enclosing contexts outwards up to `data`.

So the stack from bottom to top is: `data`, then section values. I search from top (current) down to bottom (`data`).

Let me reconsider whether `data` should always be in the stack. Yes, I'll initialize the stack with `[data]`.

Now, there's a question: what does "the context is not an object" mean for lookup? If the current context is a string or number, then `a` can't be found in it (well, unless it's a property of a String prototype, but let's not go there). So I check `typeof ctx === 'object' && ctx !== null && parts[0] in ctx`.

Hmm, but what about arrays? `parts[0] in ctx` where ctx is an array and parts[0] is a number string... Actually, for names like `user.address.city`, parts[0] = `user`. If ctx is an array, `user` in array is false (unless the array has a property named `user`, which is unusual). So arrays won't match string keys. Good.

But wait, what if someone does `{{0}}` to access array index 0? Then parts[0] = `0`. `0` in [10, 20] is true. So it would find 10. Hmm, is that intended? The spec doesn't explicitly say. Let me handle it generically with `in`.

Actually, let me reconsider. The `in` operator checks for own and inherited properties. For arrays, `0 in [10,20]` is true. That seems fine.

But there's a subtle issue: `in` also checks inherited properties. For a plain object, `toString in {}` is true (inherited from Object.prototype). So `{{toString}}` would find the toString function. Hmm. That might not be intended, but the spec says "does not have the property". Let me use `hasOwnProperty` to be safe? Actually, let me reconsider.

The spec says: "look for `a` in the current context; if it is not there (the context is not an object, or does not have the property)". So "does not have the property" — I think using `hasOwnProperty` is more correct here to avoid prototype pollution issues. But let me think about whether the tests would care.

Hmm, let me use `hasOwnProperty` to be safe. Actually, wait. Let me reconsider. If I use `hasOwnProperty`, then `a.b.c` where `a` is found via hasOwnProperty but then `b` uses `in`... Let me be consistent. Let me use `hasOwnProperty` for the initial lookup and then follow with property access.

Actually, let me reconsider the whole thing. Let me use a helper that gets a property:

```javascript
function getProp(obj, key) {
  if (obj === null || typeof obj !== 'object' || !(key in obj)) {
    return undefined;
  }
  return obj[key];
}
```

Hmm, but `in` includes inherited. Let me think about what's most correct.

Actually, for the lookup, I think the cleanest is:
- To find `a` in context: if context is an object (non-null) and has own property `a`, use it.

Let me use `Object.prototype.hasOwnProperty.call(ctx, parts[0])`.

Wait, but what about the case where the value is explicitly set to undefined? Like `{a: undefined}`. Then `a` is an own property but its value is undefined. The spec says missing values write nothing. So if `a` is undefined, lookup returns undefined, and writing nothing. That's consistent.

Hmm, but actually, if `a` is an own property with value undefined, then `a` "is there" but its value is undefined. Then following `b` from undefined... undefined is not an object, so missing. OK.

Let me reconsider. Let me just use a clean approach:

```javascript
function lookup(name, contextStack) {
  if (name === '.') {
    return contextStack[contextStack.length - 1];
  }
  
  const parts = name.split('.');
  let ctx = contextStack[contextStack.length - 1];
  
  // Find the first part
  let startIdx = -1;
  for (let i = contextStack.length - 1; i >= 0; i--) {
    if (isObject(contextStack[i]) && hasOwn(contextStack[i], parts[0])) {
      ctx = contextStack[i];
      startIdx = i;
      break;
    }
  }
  
  if (startIdx === -1) {
    return undefined;
  }
  
  let value = ctx[parts[0]];
  for (let i = 1; i < parts.length; i++) {
    if (!isObject(value) || !hasOwn(value, parts[i])) {
      return undefined;
    }
    value = value[parts[i]];
  }
  return value;
}

function isObject(v) {
  return v !== null && typeof v === 'object';
}

function hasOwn(obj, key) {
  return Object.prototype.hasOwnProperty.call(obj, key);
}
```

Hmm wait, but there's a subtlety. The spec says "if it is not there (the context is not an object, or does not have the property), look in the enclosing contexts". So the search for the first part goes through all contexts. But once found, we follow b and c from that value. If b or c is missing at any step, the value is missing.

But actually, re-reading: "To find `a.b.c`, look for `a` in the current context; if it is not there..., look in the enclosing contexts, outwards, up to `data`. Then follow `b` and `c` from the value found; if any step is missing, the value is missing."

So yes, my approach is correct. Find `a` first (searching contexts), then follow `b`, `c`.

But wait, there's a subtle point. When following `b` and `c`, do we search contexts again? No. We follow from the value found. So `b` is a property of the value of `a`, etc. If missing, the whole thing is missing.

OK my approach looks right.

Now, one concern: the spec says "up to `data`". So the search includes `data`. Since I initialize the stack with `[data]`, and search down to index 0, that includes data. Good.

But what if `data` is not an object? Like `data` is a string. Then the search finds nothing (since data is not an object), and lookup returns undefined. That's fine.

Hmm, wait. Actually, let me reconsider. What if the name is just `a` and `a` is directly in `data`? Then I find it in data. Good.

Now, let me reconsider the section rendering.

```javascript
function renderSection(section, contextStack, data) {
  const value = lookup(section.name, contextStack);
  
  // Determine if section should render
  const isEmpty = isSectionEmpty(value);
  
  if (section.inverted) {
    // Render when section would render nothing
    if (isEmpty) {
      return renderNode(section, contextStack, data);
    } else {
      return '';
    }
  } else {
    // Section
    if (isEmpty) {
      return '';
    }
    if (Array.isArray(value) && value.length > 0) {
      let result = '';
      for (const item of value) {
        result += renderNode(section, [...contextStack, item], data);
      }
      return result;
    } else {
      return renderNode(section, [...contextStack, value], data);
    }
  }
}

function isSectionEmpty(value) {
  if (value === undefined || value === null) return true;
  if (value === false) return true;
  if (value === 0) return true;
  if (value === '') return true;
  if (Array.isArray(value) && value.length === 0) return true;
  return false;
}
```

Wait, I need to double-check the inverted section logic. "An inverted section is rendered once (with the same context) exactly when a section would render nothing."

So for inverted:
- If a section would render nothing (isEmpty), render the inverted content once with the same context.
- Otherwise, render nothing.

My code does that. Good.

But wait, there's a subtlety with arrays for inverted sections. If value is an empty array, a section would render nothing, so the inverted section renders. If value is a non-empty array, a section would render per element, so the inverted section renders nothing. My `isSectionEmpty` handles this. Good.

Now, let me reconsider the `renderNode` for sections. When I render the section content, I pass the new context stack. For arrays, I create a new stack with the item appended. For non-array values, I append the value. For the inverted case, I use the same context stack.

Let me reconsider: `renderNode(section, contextStack, data)` iterates over `section.children`. Good.

Now, the escape function:

```javascript
function escape(str) {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}
```

Order matters: `&` first. Good.

Now let me put it all together and handle the `data` parameter. The `render` function takes `template` and `data`.

Let me reconsider: what if `data` is undefined? Then the stack is `[undefined]`. Lookup would search and find nothing (undefined is not an object). So all lookups return undefined, writing nothing. That seems reasonable.

Actually wait, should I even push `data` if it's undefined? Let me think. If data is undefined and I push it, then the stack is `[undefined]`. For a name lookup, I search from top. undefined is not an object, so nothing found. Returns undefined. Fine.

But for `.`, the current value would be undefined. Writing nothing. Fine.

Let me now also reconsider the tokenizer for edge cases.

Edge case: `{{` at the very end with no closing. `template.indexOf('}}', next+2)` returns -1. Throw `unclosed tag`. Good.

Edge case: `{{{name}` (triple but missing closing `}`). Let me trace. `next` = 0. `template[2]` = `{`. Triple. Search for `}}}` from position 3. In `{{{name}`, there's no `}}}`. Returns -1. Throw `unclosed tag`. Good.

Edge case: `{{name}}}`. `next` = 0. `template[2]` = `n`. Not `{`. Search for `}}` from position 2. Found at position 5 (the first `}}`). content = slice(2, 5) = `name`. Then i = 7. Remaining: `}`. That's text. So output includes a stray `}`. Hmm, is that right? `{{name}}}` — the triple detection didn't trigger because template[2] is `n`. So it's treated as a regular tag `{{name}}` followed by text `}`. That seems reasonable.

Edge case: `{{{name}}}`. Already traced, works.

Edge case: What about `{{!comment}}`? `next` = 0. `template[2]` = `!`. Not `{`. Search for `}}` from position 2. Found. content = `!comment`. startsWith('!') → comment. Good.

Edge case: What about a comment with triple braces `{{!!!}}`? `next` = 0. `template[2]` = `!`. Not `{`. Search for `}}` from position 2. Found at... `{{!!!}}`, positions: 0:{,1:{,2:!,3:!,4:!,5:},6:}. Search for `}}` from 2, found at 5. content = slice(2,5) = `!!!`. startsWith('!') → comment. Good.

Now, let me reconsider the triple detection more carefully. The issue is: when I see `{{` and the next char is `{`, I assume it's a triple. But what if it's `{{{{`? Like `{{{{name}}}}`. Hmm. `next` = 0. `template[2]` = `{`. Triple. Search for `}}}` from position 3. In `{{{{name}}}}`, positions: 0:{,1:{,2:{,3:{,4:n,... Let me count: `{{{{name}}}}` = 4 `{`, then `name`, then 4 `}`. Search for `}}}` from position 3. The `}}}` would be found at positions 8,9,10 (the last three `}`). content = slice(3, 8) = `{name`. Then I'd process `{name` as... hmm, this is getting weird. But `{{{{name}}}}` is a malformed template anyway. Let me not worry about it.

Actually, wait. Let me reconsider. There might be a cleaner way to handle the triple detection. Let me reconsider.

Actually, I realize there might be an issue with how I detect triple vs regular. Let me reconsider `{{{name}}}`.

When I find `{{` at position 0, I check `template[2]`. For `{{{name}}}`, template[2] = `{`. So triple. Good.

But what about `{{ {name} }}`? That's `{{`, then ` `, then `{name}`, then ` }}`. template[2] = ` `. Not `{`. So regular tag. content = ` {name} `. name = `{name}`. Hmm, that would look up a property named `{name}`. That's probably fine, it's an unusual case.

OK let me also reconsider: the spec says for triple, we need `}}}`. My search for `}}}` handles that. But what if there's a regular `{{name}}` and I search for `}}`? That's fine.

Let me reconsider one more time the case where content has a trailing `{` but it's not a triple. Like `{{a{}}`. Hmm. `next` = 0. template[2] = `a`. Not `{`. Search for `}}` from position 2. In `{{a{}}`, positions: 0:{,1:{,2:a,3:{,4:},5:}. Search for `}}` from 2, found at 4. content = slice(2,4) = `a{`. name = `a{`. Weird but whatever.

OK, I think my approach is reasonable. Let me also handle the case where the triple detection should check that after removing the leading `{`, there's a trailing `}`. Let me re-examine.

For triple, I search for `}}}`. So content is between position 3 and the `}}}`. Then content should be the name directly (no extra braces). Let me verify: `{{{name}}}`. After `{{` (0-1), triple, search `}}}` from 3. Found at 7 (positions 7,8,9). content = slice(3, 7) = `name`. Good, no extra braces.

But what if someone writes `{{{{name}}}}`? After `{{` (0-1), template[2] = `{`, triple. Search `}}}` from 3. Found at... let me count `{{{{name}}}}`: 0:{,1:{,2:{,3:{,4:n,5:a,6:m,7:e,8:},9:},10:},11:}. Search for `}}}` from 3. The first `}}}` is at positions 8,9,10. content = slice(3, 8) = `{name`. So name = `{name`. Hmm. That's a weird name but it won't crash. It's a malformed template anyway.

Actually, I realize I should double check: is there a scenario where a legitimate tag gets misinterpreted? Let me think about `{{#list}}`. template[2] = `#`. Not `{`. Regular. Good.

What about a name that starts with `{`? Like `{{{obj}}}` where obj is the name. That's a triple. Good.

OK, I'm fairly confident. Let me also think about whether I should handle the case where `{{` is immediately followed by `}}`, i.e., `{{}}`. content = ``. name = ``. Hmm, empty name. That would look up empty string. Probably returns undefined. Let me not worry.

Now let me reconsider the overall structure and write the final code.

Actually, wait. Let me reconsider the lookup for the `.` case and sections. When I have a section `{{#list}}`, and list is an array, I render each element with that element as context. The element could be a primitive (string, number) or an object. If it's a primitive, then lookups like `{{name}}` inside would search contexts. The primitive is not an object, so it won't match. Then it falls back to outer contexts. That's correct per Mustache.

But for `.`, the current value is the primitive. So `{{.}}` writes the primitive. Good.

Let me reconsider: in renderSection, for arrays, I push each item. For non-arrays, I push the value. But what if the value is a primitive like a string "hello"? Then I push "hello" as context. Inside, `{{.}}` writes "hello". And `{{name}}` would search outer contexts. Good.

Now, let me reconsider the inverted section with arrays. If value is a non-empty array, isSectionEmpty returns false, so inverted renders nothing. Good. If value is empty array, isSectionEmpty returns true, so inverted renders once with same context. Good.

Let me now also reconsider: the spec says for a section, "any other value: the content is rendered once, with that value as the current context." So even for a truthy value like a number 5 or a string, I push the value as context. Good.

But wait, what about a value like `true`? isSectionEmpty(false) → false (not empty). So section renders once with `true` as context. Inside, `{{.}}` writes "true". And `{{name}}` searches outer. Good.

Hmm, but actually, let me reconsider. For a section with a truthy scalar value, Mustache renders the content once with the scalar as context. But lookups inside would fail to find properties (since scalar is not object) and fall back. That's the Mustache behavior. OK.

Now let me reconsider potential issues with the `in` operator vs hasOwnProperty. I decided to use hasOwnProperty. Let me make sure that's consistent.

Actually, let me reconsider. There's a subtle issue. Consider `data = { user: { name: 'Bob' } }` and template `{{user.name}}`. 

lookup('user.name', [data]):
- parts = ['user', 'name']
- Search for 'user' from top (only data). data is object, hasOwn(data, 'user') = true. ctx = data, startIdx = 0.
- value = data['user'] = { name: 'Bob' }
- i=1: parts[1] = 'name'. is

Time is up. Stop thinking and write the final answer now.