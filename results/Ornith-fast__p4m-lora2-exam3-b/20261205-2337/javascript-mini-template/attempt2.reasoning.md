Let me analyze the test failures.

There are several issues:

1. **HTML escaping test failed**: `render('{{s}}', data)` should produce escaped output but got... let me look. The expected is `&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;` but received something else. Wait, the error shows the line but not the received value clearly. Let me think.

Actually wait, the first failure shows:
```
 = { s: `<a href="x">Tom & 'Jerry'</a>` };
    > 15 |     expect(render('{{s}}', data)).toBe('&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;');
```

Hmm, the received value isn't shown. But the escaping function looks correct. Let me re-check. Actually maybe the issue is that the received value is different. Wait, actually maybe the problem is the order of replacements. Let me check: `&` first, then `<`, `>`, `"`, `'`. That's correct order.

Wait, actually maybe the received value is the unescaped one? No... Let me think about why it would fail. Actually, maybe the issue is something else entirely. Let me reconsider.

Hmm, actually the escaping looks right. Let me look more carefully. Maybe the problem is that `render` is being called but the whole thing fails earlier. Actually no, the test at line 15 is the first failure.

Wait, actually maybe the received value equals the input because... no. Let me reconsider.

Actually, wait. Let me reconsider the escaping. The input is `<a href="x">Tom & 'Jerry'</a>`. 

- `&` → `&amp;`: `<a href="x">Tom &amp; 'Jerry'</a>`
- `<` → `&lt;`: `&lt;a href="x">Tom &amp; 'Jerry'</a>`
- `>` → `&gt;`: `&lt;a href=&quot;x&quot;&gt;Tom &amp; 'Jerry'</a>` 

wait let me redo.

Original: `<a href="x">Tom & 'Jerry'</a>`

Step 1: replace `&` with `&amp;`:
`<a href="x">Tom &amp; 'Jerry'</a>`

Step 2: replace `<` with `&lt;`:
`&lt;a href="x">Tom &amp; 'Jerry'</a>`

Step 3: replace `>` with `&gt;`:
`&lt;a href="x"&gt;Tom &amp; 'Jerry'</a>`

Step 4: replace `"` with `&quot;`:
`&lt;a href=&quot;x&quot;&gt;Tom &amp; 'Jerry'</a>`

Step 5: replace `'` with `&#39;`:
`&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;</a>`

Wait, the last `</a>` doesn't have a quote. Let me recheck. Original ends with `</a>`. So after step 5:
`&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;`

Yes! That matches the expected. So the escaping is correct.

So why did it fail? The received value must be something else. Hmm. But the escaping code is correct...

Wait, maybe the issue is that the test file has multiple tests and the first one that failed is actually due to a different reason. Let me re-read.

Actually, the error output for the first test doesn't show "Expected" and "Received" clearly. It just shows the line. Hmm, that's odd. Maybe the received value is the same as expected but there's some whitespace issue? No.

Wait, actually maybe the received is different. Let me think about what could cause `{{s}}` to not escape. 

Oh wait! Maybe the issue is the `parseTag` function. Let me check. For `{{s}}`, content is `s`. `parseTag('s')` — doesn't start with `!`, `#`, `^`, `/`. So returns `{ type: 'var', name: 's' }`. Good.

Then `renderNode` for var: `lookup(stack, 's')` returns the string. `String(value)` then escape. Should work.

Hmm, so why fail? Let me look at the received value. The error message format usually shows:
```
Expected: "..."
Received: "..."
```

But for the first test, it's not shown. That's strange. Maybe the test framework truncated. Actually, maybe the received value IS correct and the issue is elsewhere. But the test says it failed.

Wait, let me reconsider. Maybe the issue is that `render` throws an error for some earlier test, but no, the first test is line 15.

Hmm, actually, let me reconsider. The first failure output:
```
 = { s: `<a href="x">Tom & 'Jerry'</a>` };
    > 15 |     expect(render('{{s}}', data)).toBe('&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;');
```

The line above `= { s: ...` is probably `const data = { s: ...`. And there's no "Expected/Received" shown. This is weird. Maybe jest shows it differently. 

Actually, maybe the received value is being shown but got cut off. Let me not worry about the exact received and instead think about whether there's a bug.

Actually, wait. Let me reconsider the whole thing. All the section tests are failing with "Received: []" or "Received: '<>'" etc. This suggests that sections aren't rendering at all — the content is empty.

For the escaping test, maybe the received is also empty or wrong.

Hmm, let me reconsider. The common thread: sections render nothing. Let me look at `renderSection`.

```javascript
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
  ...
};
```

This looks correct. For `{ items: [{ name: 'a' }, { name: 'b' }] }`, `lookup` returns the array, truthy = true (length > 0). Then renders each element. So why "[]"?

Wait, the received is "[]" which means the section content rendered empty for each element. So `{{name}}` inside didn't render. That means `lookup(stack, 'name')` returned undefined when stack has the item `{ name: 'a' }`.

Let me check `lookup`:
```javascript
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
      ...
    }
  }
  return undefined;
};
```

For `name = 'name'`, `parts = ['name']`. Stack is `[{ items: [...] }, { name: 'a' }]`. i=1: ctx = `{ name: 'a' }`, typeof object, hasOwnProperty('name') = true. current = ctx, found = true. j loop from 1 to 0, doesn't execute. Return current = 'a'. 

So `lookup` should return 'a'. Then renderNode var returns 'a'. So `{{name}}` → 'a'. Then `[{{name}}]` → `[a]`. So `[a][b]`. That should work!

Wait, unless... hmm. Let me reconsider. Maybe the issue is that `render` isn't even getting to sections. Let me reconsider the escaping failure.

Actually, wait. Let me reconsider. Maybe ALL tests fail because of the escaping test failing first, and then... no, each test is independent.

Let me reconsider. Actually, maybe the received value for the escaping test IS correct and jest is showing it weirdly. But the test failed, so received != expected.

Hold on. Let me re-read the first failure. It doesn't have "Expected/Received" lines. That's really strange for jest. Unless... the test threw an error? No, `expect().toBe()` doesn't throw, it fails.

Actually, maybe the received value contains something that jest couldn't display, or maybe it's a snapshot issue. Hmm.

Wait, actually, maybe the issue is different. Let me reconsider the escaping. What if `render` returns the escaped string but there's a subtle issue.

Actually, let me reconsider. Let me look at the received for the list test: "Received: '[]'". And for false values: "Received: '<yes>'". And for other values: "Received: ' is '". And for names looked up: "Received: '|'". And for nested: "Received: '()'".

So the pattern is: section content is empty. The `{{name}}` inside sections renders nothing.

For "other values render once": `render('{{#user}}{{name}} is {{age}}{{/user}}', { user: { name: 'Bo', age: 7 } })`. Received " is ". So `{{name}}` and `{{age}}` rendered empty. The section rendered once with value = `{ name: 'Bo', age: 7 }`. Then `{{name}}` should look up 'name' in stack `[{ user: {...} }, { name: 'Bo', age: 7 }]`. i=1: ctx = `{ name: 'Bo', age: 7 }`, hasOwnProperty('name') = true. Return 'Bo'. So `{{name}}` → 'Bo'.

But received is " is " meaning name and age are empty. So lookup returned undefined.

Hmm, so why would lookup fail? Let me check `Object.prototype.hasOwnProperty.call(ctx, parts[0])`. For ctx = `{ name: 'Bo', age: 7 }`, parts[0] = 'name'. hasOwnProperty('name') = true. So it should work.

Wait, unless the stack isn't what I think. Let me re-examine `renderSection`:
```javascript
return renderChildren(node.children, [...stack, value]);
```

For the section, stack is `[{ user: {...} }]`, value = `{ name: 'Bo', age: 7 }`. New stack = `[{ user: {...} }, { name: 'Bo', age: 7 }]`. Good.

Hmm, so this should work. Unless... the issue is that `renderChildren` is being called but the children are wrong.

Wait, let me reconsider. Maybe the parsing is broken. Let me check the section parsing.

For `{{#user}}`, content = `#user`. `parseTag('#user')`: starts with `#`, so `{ type: 'section', name: 'user' }`. Good.

Then node pushed to stack. Good.

Hmm. Let me reconsider. Actually, maybe the issue is that the tests are failing because of a completely different reason — maybe the whole `render` function throws an error, and jest catches it.

Wait, but the received values are actual strings, not errors. So render is returning strings.

Let me reconsider the escaping test more carefully. Actually, maybe the escaping test failure is the KEY. If escaping fails, maybe the parse is failing for `{{s}}`.

Hmm, wait. Let me reconsider. What if the issue is that `render` is defined but the module has a syntax issue... no, other tests pass (4 passed).

Actually, 4 tests passed. Which ones? The ones not in the failure list. Let me see which tests exist. The failures are:
1. (escaping, line 15) — some test
2. sections › lists (line 29)
3. sections › false values render nothing (line 36)
4. sections › other values render once (line 43)
5. sections › names are looked up outwards (line 51)
6. sections › nested sections with the same name (line 62)

That's 6 failures shown but it says 7 failed. So there's one more not shown. And 4 passed.

The 4 passed are probably: comments, inverted sections basics, triple escaping maybe, etc.

OK here's the thing. The escaping test at line 15 failed but shows no Expected/Received. Let me think about what's special. 

OH WAIT. I think I see. Let me reconsider. Maybe the escaping test is in a different describe block and the received value IS correct but... no.

Actually, let me just re-read: the first block shows:
```
 = { s: `<a href="x">Tom & 'Jerry'</a>` };
    > 15 |     expect(render('{{s}}', data)).toBe('&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;');
         |                                   ^
```

The `^` points to the `toBe` call. And there's no Expected/Received. This is bizarre. 

Hmm, maybe jest's output got truncated in the problem statement. Let me assume the escaping test failed because received != expected.

Actually, you know what, let me reconsider. Maybe ALL the failures stem from ONE root cause. Let me look at what's common.

The escaping test: `{{s}}` where s is a string. This is a simple var, no section.
The list test: section with array.
The false values test: section with falsy.
The other values test: section with object.
The names looked up test: nested sections.
The nested test: nested sections same name.

If the escaping test failed with received being the raw string (unescaped), that would mean var rendering isn't escaping. But the var rendering code looks right.

Wait, actually, maybe the received for the escaping test is the escaped version but the test expects... no, expected is clearly the escaped version.

Hmm, let me think differently. What if there's a bug where `render` returns something unexpected for the escaping case?

Actually, let me reconsider. What if the issue is that the tests were passing before my changes and my changes broke them? No wait, the original code just throws an error. So all tests should fail with the original. But 4 passed. That means... the 4 passed tests are not actually testing anything? Or the spec file has some tests that pass trivially?

Wait, no. The task says "The tests failed". So these are the results with MY code. 4 passed, 7 failed.

Let me reconsider. Which 4 passed? Probably tests that don't involve my buggy code path.

Hmm, let me reconsider the escaping. Actually, maybe the escaping test passed and it's a different test at line 15. No, line 15 is clearly the escaping test.

OK let me just carefully re-examine my code for bugs.

Actually, wait. Let me reconsider `renderChildren`:
```javascript
const renderChildren = (children, stack) =>
  children.reduce((acc, node) => acc + renderNode(node, stack), '');
```

This looks fine.

`renderNode`:
```javascript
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
```

This looks fine.

Hmm, so why would sections render empty? Let me trace through the list test very carefully.

`render('{{#items}}[{{name}}]{{/items}}', { items: [{ name: 'a' }, { name: 'b' }] })`

parse:
- pos=0, template.indexOf('{{', 0) = 0. start=0.
- start == pos, so no text pushed.
- template[2] = '#' (from '{{#'). Wait, template = `{{#items}}[{{name}}]{{/items}}`. template[0]='{', template[1]='{', template[2]='#'. So triple = false.
- end = indexOf('}}', 2). The first `}}` is after `items`. `{{#items}}` — positions: 0,1 = {{, 2 = #, 3-7 = items, 8,9 = }}. So end = 8. content = template.slice(2, 8) = '#items'. pos = 10.
- token: { type: 'tag', content: '#items', triple: false }.

Continue from pos=10. template[10] = '['.
- start = indexOf('{{', 10). The next `{{` is at `{{name}}`. Let me count: `{{#items}}[{{name}}]{{/items}}`. 
  - 0-1: {{
  - 2: #
  - 3-7: items
  - 8-9: }}
  - 10: [
  - 11-12: {{
  - 13-16: name
  - 17-18: }}
  - 19: ]
  - 20-21: {{
  - 22: /
  - 23-27: items
  - 28-29: }}
- So start = 11. start > pos (11 > 10), so push text template.slice(10, 11) = '['.
- triple: template[13] = 'n', not '{'. So triple = false.
- end = indexOf('}}', 13) = 17. content = slice(13, 17) = 'name'. pos = 19.
- token: { type: 'tag', content: 'name', triple: false }.

Continue from pos=19.
- start = indexOf('{{', 19) = 20. start > pos (20 > 19), push text slice(19, 20) = ']'.
- triple: template[22] = '/', not '{'. triple = false.
- end = indexOf('}}', 21) = 29. content = slice(21, 29) = '/items'. pos = 31.
- token: { type: 'tag', content: '/items', triple: false }.

Continue from pos=31. 31 == template.length (30 chars, indices 0-29, so length is 30). Wait, let me recount. Actually `{{#items}}[{{name}}]{{/items}}` — let me count characters:
`{{#items}}` = 10 chars (indices 0-9)
`[` = 1 char (index 10)
`{{name}}` = 8 chars (indices 11-18)
`]` = 1 char (index 19)
`{{/items}}` = 10 chars (indices 20-29)
Total = 30 chars. Length = 30.

pos=31 > 30, so loop ends. Good.

Tokens:
1. { type: 'tag', content: '#items' }
2. { type: 'text', value: '[' }
3. { type: 'tag', content: 'name' }
4. { type: 'text', value: ']' }
5. { type: 'tag', content: '/items' }

Parse into tree:
- root = { type: 'root', children: [] }
- stack = [root]
- token 1: section 'items'. node = { type: 'section', name: 'items', children: [] }. root.children.push(node). stack.push(node). stack = [root, itemsNode].
- token 2: text '['. stack top = itemsNode. itemsNode.children.push({ text, '[' }).
- token 3: tag 'name'. parseTag('name') = { type: 'var', name: 'name' }. itemsNode.children.push({ type: 'var', name: 'name', triple: false }).
- token 4: text ']'. itemsNode.children.push({ text, ']' }).
- token 5: tag '/items'. parseTag('/items') = { type: 'close', name: 'items' }. open = stack top = itemsNode. open.type = 'section', open.name = 'items' == tag.name 'items'. Good. stack.pop(). stack = [root].
- stack.length = 1, no unclosed.

Return root.children = [itemsNode].

render: renderChildren([itemsNode], [data]).
- renderNode(itemsNode, [data]): section. renderSection(itemsNode, [data], false).
  - value = lookup([data], 'items') = [{ name: 'a' }, { name: 'b' }].
  - Array, truthy = length > 0 = true.
  - Not inverted.
  - truthy true.
  - Array: reduce over [{name:'a'}, {name:'b'}]:
    - item {name:'a'}: renderChildren(itemsNode.children, [data, {name:'a'}]).
      - children: [text '[', var 'name', text ']'].
      - renderNode(text '[', ...) = '['.
      - renderNode(var 'name', [data, {name:'a'}]): lookup([data, {name:'a'}], 'name'). parts = ['name']. i=1: ctx = {name:'a'}, typeof object, hasOwnProperty('name') = true. current = {name:'a'}, found=true. j loop 1 to 0, none. return current = 'a'. str = 'a'. not triple, escapeHtml('a') = 'a'. return 'a'.
      - renderNode(text ']', ...) = ']'.
      - concat: '[a]'.
    - item {name:'b'}: similarly '[b]'.
    - result: '[a][b]'.
  - return '[a][b]'.
- return '[a][b]'.

So my code SHOULD produce '[a][b]'. But the test says received '[]'. 

This is very strange. Unless... the actual code that's running is different from what I think. Or there's some caching issue.

Wait, maybe the issue is that the test file imports from a different place, or there's a module resolution issue. But 4 tests passed, so the module loads.

Hmm, let me reconsider. Actually, maybe the received values in the test output are from a PREVIOUS run or the test framework is showing stale values. But that doesn't make sense.

Wait, actually, let me reconsider. Maybe there IS a bug I'm missing. Let me re-read the received values:
- lists: Received "[]" — so each item rendered '[]'. That means `{{name}}` inside rendered empty.
- other values: Received " is " — `{{name}}` and `{{age}}` rendered empty.
- names looked up: Received "|" — everything empty.
- nested: Received "()" — everything empty.

So in ALL section cases, the inner var lookups return empty. But the section itself renders (content appears, just with empty vars).

So the section logic works (it enters the section), but the var lookup inside fails.

But my trace shows lookup should work... unless `lookup` has a bug.

Let me re-read `lookup`:
```javascript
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
      let current = ctx;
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
```

For name='name', parts=['name'], parts.length=1. Stack=[data, {name:'a'}]. i=1: ctx={name:'a'}. typeof object, hasOwnProperty('name')=true. current={name:'a'}, found=true. j loop: j=1, j<1 false, skip. return found?current:undefined = {name:'a'}.

Wait! It returns `current` which is `{name:'a'}`, NOT `'a'`! Because the inner loop didn't execute (parts.length=1), `current` is still `ctx` = `{name:'a'}`, not `ctx['name']`.

THAT'S THE BUG! When there's only one part, `current` should be `ctx[parts[0]]`, but I set `current = ctx` and only index into it in the inner loop for j >= 1. So for a single-part name, it returns the whole context object instead of the property value.

So `lookup(stack, 'name')` returns `{name:'a'}` (an object), then `String({name:'a'})` = '[object Object]'. Hmm, but the received is empty, not '[object Object]'.

Wait, let me re-check renderNode var:
```javascript
case 'var': {
  const value = lookup(stack, node.name);
  if (value === undefined || value === null) return '';
  let str = String(value);
  ...
}
```

value = {name:'a'}, not undefined/null. str = String({name:'a'}) = '[object Object]'. So it should return '[object Object]', not ''.

But received is '[]'. Hmm. So `{{name}}` rendered ''? That means value was undefined or null.

Wait, unless String({name:'a'}) ... no.

Hmm, wait. Let me reconsider. Maybe the received '[]' comes from something else. Let me reconsider.

Actually wait, maybe I misread. Let me reconsider. If `{{name}}` returns '[object Object]', then `[{{name}}]` = '[[object Object]]', not '[]'.

So received '[]' means `{{name}}` returned ''. Which means value was undefined or null.

But my trace says lookup returns {name:'a'}...

Unless the bug is different. Let me reconsider.

Hmm, wait. Actually maybe the issue is that `lookup` returns the object, and then... no.

Let me reconsider. Actually, maybe I need to reconsider whether `String(value)` for an object gives something. `String({name:'a'})` = '[object Object]'. So `{{name}}` = '[object Object]'.

But received is '[]'. So that's not it either.

Wait, unless the actual behavior is that lookup returns undefined. Let me reconsider the hasOwnProperty check.

`Object.prototype.hasOwnProperty.call(ctx, parts[0])` where ctx = {name:'a'}, parts[0] = 'name'. This returns true. So we enter the branch.

Hmm. Unless ctx is not {name:'a'}. Let me reconsider the stack.

Actually, wait. Let me reconsider `renderSection` for arrays:
```javascript
if (Array.isArray(value)) {
  return value.reduce(
    (acc, item) => acc + renderChildren(node.children, [...stack, item]),
    ''
  );
}
```

stack = [data], item = {name:'a'}. [...stack, item] = [data, {name:'a'}]. Good.

So lookup([data, {name:'a'}], 'name') should find it.

OK so the bug is definitely in `lookup` returning the whole object for single-part names. But that gives '[object Object]', not ''.

Let me reconsider. Maybe the received values are from a different version. Actually, let me just reconsider the whole thing.

Hmm, wait. Actually, maybe the issue is that `lookup` returns the object, and then in renderNode, `String(value)` = '[object Object]', and then escapeHtml. But the test expects 'a'. So received would be '[object Object]' not 'a'. But the test shows received '[]'.

I'm confused. Let me just reconsider from scratch. Maybe I'm misreading the test output.

Actually, you know what, let me just reconsider. The received '[]' for the list test. If `{{name}}` returns '[object Object]', received would be '[[object Object]]'. That's not '[]'.

Unless... hmm. Let me reconsider whether lookup returns undefined.

Oh wait! Maybe the bug is that `lookup` returns the object `{name:'a'}`, and then in renderNode, `String(value)` = '[object Object]', and then escapeHtml. But the test expects 'a'. So received would be '[object Object]' not 'a'. But the test shows received '[]'.

I'm confused. Let me just reconsider from scratch. Maybe I'm misreading the test output.

Actually, you know what, let me just reconsider. The received '[]' for the list test. If `{{name}}` returns '[object Object]', received would be '[[object Object]]'. That's not '[]'.

Unless... hmm. Let me reconsider whether lookup returns undefined.

Oh wait! Maybe the bug is that `lookup` returns the object `{name:'a'}`, and then in renderNode, `String(value)` = '[object Object]', and then escapeHtml. But the test expects 'a'. So received would be '[object Object]' not 'a'. But the test shows received '[]'.

I'm confused. Let me just reconsider from scratch. Maybe I'm misreading the test output.

Actually, let me reconsider. Maybe the received values ARE showing '[object Object]' but got truncated/mangled in display. No, '[]' is clearly shown.

OK let me take yet another approach. Let me reconsider: what if `lookup` returns the object, and then... Actually, let me reconsider the case where value is an object and `String()` is applied. Actually, maybe jest's `toBe` with '[object Object]'... no.

Hmm, let me just reconsider. Actually, maybe the issue is that `lookup` returns the object, and then in renderNode, `String(value)` = '[object Object]', and then escapeHtml. But the test expects 'a'. So received would be '[object Object]' not 'a'. But the test shows received '[]'.

I'm overthinking. Let me just reconsider the received values assuming the bug is the single-part lookup returning the object:

- lists: `[{{name}}]` for each. name lookup returns {name:'a'} → String → '[object Object]'. So '[[object Object]]'. Test received '[]'. Doesn't match.

So the bug is NOT the single-part lookup. Let me reconsider.

What would make `{{name}}` return ''? If lookup returns undefined or null.

When would lookup return undefined for name='name' in stack [data, {name:'a'}]?

If the hasOwnProperty check fails. `Object.prototype.hasOwnProperty.call({name:'a'}, 'name')`. This is true. So we enter.

Unless ctx is not {name:'a'}. 

Hmm wait, maybe the stack is different. Let me reconsider renderSection. Actually, wait, maybe the issue is that for the array case, the reduce doesn't work as expected.

Actually, let me reconsider. What if `value` for 'items' is not the array? lookup([data], 'items'). parts = ['items']. i=0: ctx = data = {items: [...]}. typeof object, hasOwnProperty('items') = true. current = data, found = true. j loop: j=1, j<1 false. return current = data = {items: [...]}.

WAIT. Same bug! lookup returns `data` (the whole object) instead of `data['items']`!

So `value` = {items: [...]} (the whole data object), not the array.

Then in renderSection: `Array.isArray(value)` = false (it's an object). So truthy check: value !== undefined, !== null, !== false, !== 0, !== ''. All true. So truthy = true.

Then not array, so `renderChildren(node.children, [...stack, value])` = renderChildren(children, [data, data]).

So the section renders once with context = data (the whole object), not per-element.

Then `{{name}}` in stack [data, data]: lookup([data, data], 'name'). parts=['name']. i=1: ctx=data={items:...}. hasOwnProperty('name')? data has 'items' but not 'name'. So false. i=0: ctx=data. same. return undefined. So `{{name}}` = ''.

So `[{{name}}]` = '[]'. That matches received '[]'!

And for the "other values" test: `{{#user}}...{{/user}}`, value = lookup([data], 'user') = data (whole object, due to bug). truthy. render with context [data, data]. `{{name}}` lookup in [data, data] = undefined (data has no 'name'). So ' is '. Matches received ' is '!

And for escaping test: `{{s}}`, value = lookup([data], 's') = data (whole object). String(data) = '[object Object]'. Hmm, but expected is the escaped string. Received would be '[object Object]'. But the test output didn't show received for that one.

Hmm wait, but the escaping test is a var, not a section. lookup([data], 's') where data = {s: '<a...>'}. parts=['s']. i=0: ctx=data, hasOwnProperty('s')=true. current=data, found=true. j loop none. return current = data = {s: '<a...>'}. So value = {s: '...'} object. String = '[object Object]'. escapeHtml = '[object Object]'. So received '[object Object]', expected escaped string. Test fails.

But the output didn't show received for escaping. Maybe it was truncated. Anyway.

So the ROOT BUG is in `lookup`: for single-part names, it returns the whole context object instead of the property value.

The fix: when parts.length === 1, return `ctx[parts[0]]` (or current after indexing parts[0]).

Let me rewrite lookup:
```javascript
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
```

The key change: `current = ctx[parts[0]]` instead of `current = ctx`.

Let me verify with the multi-part case: `a.b.c`. parts = ['a','b','c']. i finds ctx with 'a'. current = ctx['a']. j=1: check current (ctx['a']), current = current['b']. j=2: current = current['c']. Return current = ctx['a']['b']['c']. Correct.

Single-part: `name`. parts=['name']. current = ctx['name']. j loop none. return ctx['name']. Correct.

Now let me verify the "names looked up outwards" test:
`render('{{#rows}}{{#cells}}{{.}}{{sep}}{{/cells}}|{{/rows}}', data)` where data = { sep: '-', rows: [{ cells: ['a', 'b'] }, { cells: ['c'], sep: '+' }] }.

Expected: 'a-b-|c+|'.

Let me trace:
- Section 'rows': value = data.rows = [{cells:['a','b']}, {cells:['c'], sep:'+'}]. Array, truthy. Render per element.
  - Element {cells:['a','b']}: stack = [data, {cells:['a','b']}].
    - Section 'cells': value = lookup([data, {cells:['a','b']}], 'cells') = ['a','b']. Array, truthy. Render per element.
      - 'a': stack = [data, {cells:['a','b']}, 'a'].
        - `{{.}}`: lookup returns stack top = 'a'. String('a') = 'a'. 
        - `{{sep}}`: lookup([data, {cells:['a','b']}, 'a'], 'sep'). parts=['sep']. i=2: ctx='a', typeof object? No, 'a' is string. Skip. i=1: ctx={cells:['a','b']}, hasOwnProperty('sep')? No. i=0: ctx=data, hasOwnProperty('sep')? Yes! current = data['sep'] = '-'. j loop none. return '-'. 
        - So 'a' + '-' = 'a-'.
      - 'b': similarly 'b-'.
      - cells content: 'a-b-'.
    - `|`: text '|'.
    - rows element content: 'a-b-|'.
  - Element {cells:['c'], sep:'+'}: stack = [data, {cells:['c'], sep:'+'}].
    - Section 'cells': value = ['c']. Render.
      - 'c': stack = [data, {cells:['c'], sep:'+'}, 'c'].
        - `{{.}}`: 'c'.
        - `{{sep}}`: lookup([data, {cells:['c'], sep:'+'}, 'c'], 'sep'). i=2: 'c' string skip. i=1: {cells:['c'], sep:'+'}, hasOwnProperty('sep')? Yes. current = '+'. return '+'. 
        - 'c+'.
      - cells content: 'c+'.
    - `|`: '|'.
    - rows element content: 'c+|'.
  - Total: 'a-b-|' + 'c+|' = 'a-b-|c+|'. Correct!

Now the nested test:
`render('{{#t}}({{#t}}{{v}}{{/t}}){{/t}}', data)` where data = { t: [{ t: [{ v: 1 }, { v: 2 }] }, { t: [] }] }.
Expected: '(12)()'.

- Section 't': value = data.t = [{t:[{v:1},{v:2}]}, {t:[]}]. Array, truthy.
  - Element {t:[{v:1},{v:2}]}: stack = [data, {t:[{v:1},{v:2}]}].
    - `(`: '('.
    - Section 't': value = lookup([data,

Time is up. Stop thinking and write the final answer now.