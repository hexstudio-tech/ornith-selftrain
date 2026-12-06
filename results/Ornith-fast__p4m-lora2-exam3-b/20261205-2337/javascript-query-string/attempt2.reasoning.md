Let me analyze the test failures carefully.

**Failure 1: parse › nested objects and arrays**

```
expect(parse('l[][x]=1&l[][x]=2')).toEqual({ l: [{ x: '1' }, { x: '2' }] });
```

My code produced `{ l: [] }`. The issue: when we have `l[][x]=1`, the keys are `['l', '', 'x']`. Let me trace through my `assign`:

```
assign(root, ['l', '', 'x'], '1')
```

- i=0: key='l', nextKey='' (empty string). child = root['l'] = undefined. Since nextKey === '', child = [] (array). root['l'] = []. node = [].
- i=1: key='', nextKey='x'. child = node[''] = undefined. Since nextKey !== '', child = {} (object). node[''] = {}. node = {}.
- lastKey='x'. node['x'] = '1'.

So we get `l = [{ x: '1' }]`. Wait, that should work...

Wait, but the test says `l[][x]=1&l[][x]=2` gives `{ l: [{ x: '1' }, { x: '2' }] }`. Let me re-trace.

Actually wait, the issue is the second pair `l[][x]=2`. Let me trace:

```
assign(root, ['l', '', 'x'], '2')
```

- i=0: key='l', nextKey=''. child = root['l'] = [{ x: '1' }] (array from first). nextKey === '', so check if Array.isArray(child) → yes. node = child = [{ x: '1' }].
- i=1: key='', nextKey='x'. child = node[''] = undefined (node is an array, index '' ... actually node[''] on array). Hmm, arrays can have string properties but they're not indexed. node[''] is undefined. nextKey !== '', so child = {}. node[''] = {}. node = {}.
- lastKey='x'. node['x'] = '2'.

So we get `l = [{ x: '1' }, { '': { x: '2' } }]`. That's wrong.

The problem: for `l[][x]`, each `[]` should append a NEW element to the array. So the second `l[][x]=2` should append a new object `{x:'2'}` to the array `l`.

The semantics: `[]` appends to an array. So when we encounter an empty segment `[]`, we should push a new element onto the array. But my current logic treats `[]` as setting a property with key `''`.

Let me reconsider. The correct approach: when we have an empty segment `[]`, we need to append a new element to the current array. So the node at that point should be an array, and we create a new child (object or array depending on next segment) and push it.

Let me redesign the `assign` function to handle the empty segment specially.

Actually, the cleaner approach: treat `[]` as a special "append" operation. Let me think about the structure.

For `l[][x]=1`:
- keys = ['l', '', 'x']
- `l` is the root name.
- `[]` (empty segment) means append to array `l`.
- `x` is a key in the appended element.

For `l[][x]=2`:
- `[]` means append a NEW element to array `l`.

So the empty segment should always create a new element and push it. Let me rewrite.

Let me think of a recursive/iterative approach where empty segments are handled specially.

Approach: iterate through keys. For each key:
- If it's the last key, set node[key] = value.
- Otherwise, look at nextKey:
  - If nextKey === '' (i.e., current key is the last non-empty before an empty segment), then... hmm.

Actually, let me think differently. The empty segment `[]` indicates array append. Let me handle it by checking if the current key is empty.

Let me restructure: I'll process keys one at a time. When I hit an empty key, it means "append a new element to the current array".

Let me write:

```js
function assign(root, keys, value) {
  let node = root;
  for (let i = 0; i < keys.length; i++) {
    const key = keys[i];
    const isLast = i === keys.length - 1;
    if (key === '') {
      // empty segment: append new element to array
      let child;
      if (isLast) {
        child = value;
      } else {
        const nextKey = keys[i + 1];
        child = nextKey === '' ? [] : {};
      }
      node.push(child);
      node = child;
    } else {
      if (isLast) {
        node[key] = value;
      } else {
        let child = node[key];
        const nextKey = keys[i + 1];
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
    }
  }
}
```

Wait, but there's a subtlety. For `l[][x]=1`, keys = ['l', '', 'x'].
- i=0: key='l', not last. child = root['l'] = undefined. nextKey = '' (keys[1]). So child = []. root['l'] = []. node = [].
- i=1: key='', not last. nextKey = 'x'. child = {}. node.push({}). node = {}.
- i=2: key='x', last. node['x'] = '1'.

Result: `l = [{ x: '1' }]`. 

For `l[][x]=2` (second pair):
- i=0: key='l', not last. child = root['l'] = [{ x: '1' }]. nextKey = ''. Array.isArray → yes. node = child.
- i=1: key='', not last. nextKey = 'x'. child = {}. node.push({}). node = {}.
- i=2: key='x', last. node['x'] = '2'.

Result: `l = [{ x: '1' }, { x: '2' }]`. 

Now for `m[k][]=a&m[k][]=b`:
- keys for `m[k][]=a` = ['m', 'k', ''].
- i=0: key='m', not last. child = undefined. nextKey='k'. child = {}. node = {}.
- i=1: key='k', not last. child = undefined. nextKey = '' (keys[2]). child = []. node = [].
- i=2: key='', last. node.push('a').

Result: `m = { k: ['a'] }`. 

For `m[k][]=b`:
- i=0: key='m'. child = { k: ['a'] }. nextKey='k'. Not empty, not array → child = { k: ['a'] }. node = {}.
- i=1: key='k'. child = ['a']. nextKey=''. Array.isArray → yes. node = ['a'].
- i=2: key='', last. node.push('b').

Result: `m = { k: ['a', 'b'] }`. 

For `l[][]=1`: keys = ['l', '', ''].
- i=0: key='l', not last. child = undefined. nextKey = ''. child = []. node = [].
- i=1: key='', not last. nextKey = ''. child = []. node.push([]). node = [].
- i=2: key='', last. node.push('1').

Result: `l = [['1']]`. 

Now let me check the earlier passing tests still work.

`a[b][c]=x`: keys = ['a', 'b', 'c'].
- i=0: key='a', not last. child=undefined, nextKey='b'. child={}. node={}.
- i=1: key='b', not last. child=undefined, nextKey='c'. child={}. node={}.
- i=2: key='c', last. node['c']='x'.

Result: `{a:{b:{c:'x'}}}`. 

`a[]=1&a[]=2`: keys=['a',''].
- First: i=0 key='a' not last, child=undefined nextKey='' → child=[]. node=[]. i=1 key='' last → node.push('1'). Result a=['1'].
- Second: i=0 key='a' not last, child=['1'] nextKey='' array → node=['1']. i=1 key='' last → node.push('2'). Result a=['1','2']. 

Now **Failure 2: keys that are not bracket keys stay plain**

```
expect(parse('a[b=1&c]=2&[d]=3&e[f]g=4')).toEqual({ 'a[b': '1', 'c]': '2', '[d]': '3', 'e[f]g': '4' });
```

Current received:
```
{
  "[d]": "3",
  "a": "1",       // should be 'a[b': '1'
  "c]": "2",
  "e": { "f": "4" },  // should be 'e[f]g': '4'
}
```

So the issue is my `parseKey` regex. Let me look at the pairs:
- `a[b=1` → key = `a[b`, value = `1`. Key `a[b` has no valid bracket form → should be plain name `a[b`.
- `c]=2` → key = `c]`, value = `2`. Plain name `c]`.
- `[d]=3` → key = `[d]`, value = `3`. Plain name `[d]`.
- `e[f]g=4` → key = `e[f]g`, value = `4`. Plain name `e[f]g`.

My regex: `/^([^\[]+)(\[[^\]]*\])*(?![^\[]*\])/`. Let me test with `a[b`.

`[^\[]+` matches `a` (one or more non-bracket chars). Then `(\[[^\]]*\])*` — next char is `[`, so it tries to match `[b`. `\[[^\]]*\]` matches `[b`? No, `[b` doesn't have a closing `]`. So `(\[[^\]]*\])*` matches zero times. Then `(?![^\[]*\])` — negative lookahead. Hmm, this is getting complicated.

Wait, let me reconsider. The issue is that `a[b` — my regex matched `a` as name and then... let me actually trace.

Actually the received output shows `"a": "1"` which means name was `a` and segments was `['b']`? No wait. If segments was `['b']`, then keys = ['a', 'b'], which would give `{a:{b:'1'}}`. But received shows `"a": "1"`. Hmm.

Wait, let me re-read. Received:
```
{
  "[d]": "3",
  "a": "1",
  "c]": "2",
  "e": { "f": "4" },
}
```

So `a[b=1` gave `a: '1'`. That means name='a', and... if segments was empty, keys=['a'], node['a']='1'. So segments was empty. OK so my regex matched name='a', segments=[].

Hmm wait, but then why didn't it match `[b` as a segment? Because `[b` has no closing `]`. So `(\[[^\]]*\])*` requires a closing `]`. `[b` doesn't have one, so zero segments. Good. So name='a', segments=[]. keys=['a']. node['a']='1'. That gives `a: '1'`. But expected `a[b: '1'`.

The problem: the whole key `a[b` should be treated as a plain name because it doesn't have the exact valid form. My regex incorrectly extracted `a` as the name.

The rule: "If the key does not have exactly that form (for example `a[b`, `a]`, `[a]`, `a[b]c`), the whole key is a plain name."

So the valid form is: a name followed by zero or more segments in brackets, AND the entire key must be consumed. So `a[b` — the name is `a`, then `[b` starts a segment but doesn't close, so the whole thing fails and `a[b` is plain.

My regex has a trailing `(?![^\[]*\])` lookahead which is wrong/confusing. Let me fix.

The valid form: `^[^\[]+(\[[^\]]*\])*$` — a non-empty name of non-`[` chars, followed by zero or more `[...]` segments, and the whole string must match.

Let me test:
- `a[b`: `^[^\[]+` matches `a`. `(\[[^\]]*\])*` tries to match `[b` — needs closing `]`, fails, matches zero. Then `$` — but we're at position 1 (after `a`), and there's still `[b` remaining. So `$` fails. Overall match fails → plain name `a[b`. 
- `a[b]c`: `^[^\[]+` matches `a`. `(\[[^\]]*\])*` matches `[b]`. Then `$` — still `c` remaining. Fails → plain `a[b]c`. 
- `[d]`: `^[^\[]+` requires at least one non-`[` char at start. `[d]` starts with `[`, so `^[^\[]+` fails. → plain `[d]`. 
- `e[f]g`: `^[^\[]+` matches `e`. `(\[[^\]]*\])*` matches `[f]`. `$` — `g` remaining. Fails → plain `e[f]g`. 
- `a[b]`: `^[^\[]+` matches `a`. `(\[[^\]]*\])*` matches `[b]`. `$` — matches. → name='a', segments=['b']. 
- `a`: `^[^\[]+` matches `a`. Zero segments. `$` matches. → name='a', segments=[]. 
- `a[[b]]`: `^[^\[]+` matches `a`. `(\[[^\]]*\])*` — first `[` then `[b]`? `\[[^\]]*\]` matches `[[b]]`? Let's see: `[` matches `[`, `[^\]]*` matches `[b` (no `]` in there), `\]` matches `]`. So it matches `[[b]]`? Wait the string is `a[[b]]`. After `a`, remaining is `[[b]]`. `\[[^\]]*\]`: `[` matches first `[`, `[^\]]*` matches `[b` (chars that aren't `]`), `\]` matches the first `]`. So it matches `[[b]]`. Then `$` matches. So name='a', segments=['[b']? 

Hmm wait. Let me check the test: `expect(parse('a[[b]]=1')).toEqual({ 'a[[b]]': '1' });`. So `a[[b]]` should be plain.

Let me re-trace my regex `/^([^\[]+)(\[[^\]]*\])*$/:
- `a[[b]]`: `^[^\[]+` matches `a`. Then `(\[[^\]]*\])*`:
  - First iteration: `\[[^\]]*\]` — `[` matches `[` (index 1), `[^\]]*` matches `[b` (indices 2-3, chars `[` and `b`), `\]` matches `]` (index 4). So matches `[[b]]`? Wait indices: string `a[[b]]` = a(0) [ (1) [ (2) b (3) ] (4) ] (5). So after matching `a`, we're at index 1. `\[` matches `[` at index 1. `[^\]]*` matches indices 2,3 (`[b`), stops at index 4 (`]`). `\]` matches index 4. So first segment matches indices 1-4 = `[[b]`. Remaining: index 5 = `]`.
  - Second iteration: `\[[^\]]*\]` — `\[` needs `[`, but index 5 is `]`. Fails. So zero more.
  - Then `$` — but we're at index 5, not end. Fails.
- Overall match fails → plain name `a[[b]]`. 

Now let me also double check the segments extraction. I used `[...key.matchAll(/\[([^\]]*)\]/g)]`. For `a[b]`, matchAll finds `[b]` → group 'b'. Good. For `a[b][c]`, finds `[b]` and `[c]`. Good.

But wait, there's a subtle issue. After I confirm the key matches the valid form with the full-match regex, I extract segments with matchAll. But matchAll might find brackets that aren't part of the valid structure. Actually since the whole key matched `^[^\[]+(\[[^\]]*\])*$`, all brackets are well-formed segments. So matchAll will correctly extract them. Let me verify with `a[b][c]`: matchAll finds `[b]`, `[c]`. Good.

Actually, let me simplify and just capture segments in the main regex to avoid double parsing. Let me use:

```js
function parseKey(key) {
  const m = key.match(/^([^\[]+)(?:\[[^\]]*\])*(?![^\[]*[\]])$/);
  ...
}
```

Hmm, let me just use the simple full-match and extract segments separately. Actually, let me capture segments properly. Let me use a regex that captures the whole structure:

```js
const m = key.match(/^([^\[]+)(\[[^\]]*\])*(?![^\[]*[\]])$/);
```

Wait, the `(?![^\[]*[\])` lookahead after the segments — is it needed? Let me think. The `(\[[^\]]*\])*` is greedy and matches as many valid segments as possible. After that, `$` must match. If there's a leftover `[` without closing, then `$` won't match at that position. But could the greedy matching leave a `[` that could be part of... no. Let me just use `^([^\[]+)(\[[^\]]*\])*$` and check if the match consumed the whole string.

Actually `String.match` with `^...$` anchors already ensures full consumption. So:

```js
function parseKey(key) {
  const m = key.match(/^([^\[]+)(\[[^\]]*\])*(?![^\[]*[\]])$/);
  if (!m) {
    return { name: key, segments: [] };
  }
  ...
}
```

Hmm, let me just keep it simple:

```js
function parseKey(key) {
  const m = key.match(/^([^\[]+)(\[[^\]]*\])*(?![^\[]*[\]])$/);
  if (!m) {
    return { name: key, segments: [] };
  }
  const name = m[1];
  const segments = [...key.matchAll(/\[([^\]]*)\]/g)].map((x) => x[1]);
  return { name, segments };
}
```

Wait, do I even need the lookahead `(?![^\[]*[\])`? Let me think about `a[b`. With `/^([^\[]+)(\[[^\]]*\])*$/:
- `a[b`: name=`a`, segments match zero (since `[b` has no close). Then `$` — position after `a` is index 1, but string length is 3. `$` fails. So no match. Good, returns plain.

Actually the `$` anchor handles it. The lookahead is redundant. But let me keep the regex clean:

```js
const m = key.match(/^([^\[]+)(\[[^\]]*\])*(?![^\[]*[\]])$/);
```

Hmm, actually I realize there might be an issue. Let me reconsider `a[b]c`. `/^([^\[]+)(\[[^\]]*\])*$/:
- name=`a`, then `\[[^\]]*\]` matches `[b]`, then `$` — `c` remains, fails. So no match → plain. Good.

OK so the simple regex works. Let me drop the lookahead.

```js
function parseKey(key) {
  const m = key.match(/^([^\[]+)(\[[^\]]*\])*(?![^\[]*[\]])$/);
  ...
}
```

Actually let me just write:

```js
function parseKey(key) {
  const m = key.match(/^([^\[]+)(\[[^\]]*\])*(?![^\[]*[\]])$/);
  if (!m) {
    return { name: key, segments: [] };
  }
  const name = m[1];
  const segments = [...key.matchAll(/\[([^\]]*)\]/g)].map((x) => x[1]);
  return { name, segments };
}
```

Wait, I want to double-check the segments extraction doesn't over-match. For a valid key like `a[b][c]`, matchAll finds `[b]`→'b', `[c]`→'c'. Good. Since the whole key is valid, all brackets are segments. Good.

Now let me verify the test again:
`parse('a[b=1&c]=2&[d]=3&e[f]g=4')`:
- `a[b=1`: key=`a[b`. parseKey: regex `^([^\[]+)(\[[^\]]*\])*$` on `a[b`: name=`a`, segments: `[b` no close, zero. `$` fails (leftover `[b`). No match → plain. name=`a[b`, segments=[]. keys=['a[b']. node['a[b']='1'. 
- `c]=2`: key=`c]`. regex: name=`c]`? `^[^\[]+` matches `c]` (since `]` is not `[`). segments zero. `$` matches. So name=`c]`, segments=[]. keys=['c]']. node['c]']='2'. 
- `[d]=3`: key=`[d]`. regex: `^[^\[]+` needs non-`[` at start, but `[d]` starts with `[`. Fails → plain. name=`[d]`. node['[d]']='3'. 
- `e[f]g=4`: key=`e[f]g`. regex: name=`e`, segments: `[f]` matches, then `$` — `g` remains, fails. No match → plain. name=`e[f]g`. node['e[f]g']='4'. 

Result: `{ 'a[b': '1', 'c]': '2', '[d]': '3', 'e[f]g': '4' }`. 

**Failure 3: stringify › nested values**

```
expect(stringify({ a: { b: '1', c: { d: '2' } } })).toBe('a[b]=1&a[c][d]=2');
```

Received: `a=[b]=1&[c]=[d]=2`. 

The issue: in `stringifyValue`, when I have an object, I produce `[key]=value` for each key, joined by `&`. But then the parent prepends the parent key. Let me trace.

`stringify({ a: { b: '1', c: { d: '2' } } })`:
- key='a', value = { b: '1', c: { d: '2' } }.
- stringifyValue(value): it's an object. keys=['b','c'].
  - k='b': v = stringifyValue('1') = '1'. out.push('[' + encodeComponent('b') + ']=' + '1') = '[b]=1'.
  - k='c': v = stringifyValue({ d: '2' }) = '[d]=2'. out.push('[c]=[d]=2').
  - out = ['[b]=1', '[c]=[d]=2']. joined = '[b]=1&[c]=[d]=2'.
- So out.push('a=' + '[b]=1&[c]=[d]=2') = 'a=[b]=1&[c]=[d]=2'.

The problem: I'm embedding the nested structure as `[b]=1&[c]=[d]=2` and prefixing with `a=`. But the correct output is `a[b]=1&a[c][d]=2`. The brackets should be part of the key path, not separate pairs.

So the issue is my `stringifyValue` for objects returns a string like `[b]=1&[c]=[d]=2`, which then gets prefixed. Instead, I need to build the key path incrementally.

Let me redesign. The `stringifyValue` approach doesn't work well for objects because the nested keys need to be prefixed with the parent path.

Let me use a different approach: build the full key path and emit pairs.

Let me think about the structure. For a value at a given key path:
- If it's a string/number/boolean: emit `path=value`.
- If it's an array: for each element, emit `path[]=elementValue`.
- If it's an object: for each key, emit `path[key]=elementValue`.
- null/undefined/empty: nothing.

So I need a function that takes a key path (array of segments) and a value, and emits pairs.

Let me write:

```js
function emit(parts, path, value) {
  if (value === null || value === undefined) return;
  if (Array.isArray(value)) {
    if (value.length === 0) return;
    for (const el of value) {
      emit(parts, [...path, ''], el);
    }
  } else if (typeof value === 'object') {
    const keys = Object.keys(value);
    if (keys.length === 0) return;
    for (const k of keys) {
      emit(parts, [...path, k], value[k]);
    }
  } else {
    parts.push({ path, value: String(value) });
  }
}
```

Then stringify:
```js
export const stringify = (object) => {
  if (object === null || object === undefined || typeof object !== 'object') {
    return '';
  }
  const parts = [];
  for (const key of Object.keys(object)) {
    emit(parts, [key], object[key]);
  }
  return parts.map(p => encodeComponent(p.path.join('')) + '=' + encodeComponent(p.value)).join('&');
};
```

Wait, but the path joining: for array elements, the segment is `''`, and for object keys, it's the key. The path needs to be joined into bracket notation.

Let me think about how the path becomes the bracket string. For `a[b]`, path = ['a', 'b']. For `a[]`, path = ['a', '']. For `a[][x]`, path = ['a', '', 'x'].

The bracket string: start with the name, then for each subsequent segment, if it's `''`, append `[]`, else append `[segment]`.

So:
```js
function pathToKey(path) {
  let s = encodeComponent(path[0]);
  for (let i = 1; i < path.length; i++) {
    const seg = path[i];
    if (seg === '') {
      s += '[]';
    } else {
      s += '[' + encodeComponent(seg) + ']';
    }
  }
  return s;
}
```

Wait, but for the name (path[0]), should I encode it? Yes, `encodeComponent`. And brackets are written as they are (not encoded). Let me check the test:

`expect(stringify({ 'k k': { 'a b': 'c d' } })).toBe('k+k[a+b]=c+d');`

- key='k k'. path=['k k']. value = { 'a b': 'c d' }.
- emit: path=['k k', 'a b'], value='c d'.
- pathToKey: encodeComponent('k k') = 'k+k'. Then seg='a b': '[' + encodeComponent('a b') + ']' = '[a+b]'. So 'k+k[a+b]'. value = 'c d' → encodeComponent = 'c+d'. So 'k+k[a+b]=c+d'. 

Now for the round trip test:
`const x = { q: 'a b&c=d+e', list: ['1', '', 'x y'], deep: { k: { v: ['%'] } }, 'we[ird': 'ok', empty: '' };`

- q: 'a b&c=d+e'. path=['q'], value='a b&c=d+e'. encodeComponent('q')='q'. value: encodeComponent('a b&c=d+e'). Let me compute: 'a b&c=d+e' → encodeURIComponent: 'a'→'a', ' '→'%20'→'+', 'b'→'b', '&'→'%26', 'c'→'c', '='→'%3D', 'd'→'d', '+'→'%2B', 'e'→'e'. So 'a+b%26c%3Dd%2Be'. So pair: 'q=a+b%26c%3Dd%2Be'.

Hmm wait, but the round trip requires parse(stringify(x)) === x. Let me check that parse can decode this back. decodeComponent('a+b%26c%3Dd%2Be'): replace + with space → 'a b%26c%3Dd%2Be', then decodeURIComponent → 'a b&c=d+e'. 

- list: ['1', '', 'x y']. 
  - '1': path=['list',''], value='1'. key: 'list' + '[]' = 'list[]'. value: encodeComponent('1')='1'. → 'list[]=1'.
  - '': path=['list',''], value=''. value is '' (empty string). Is '' null/undefined? No. Is it array? No. Is it object? No. So emit: parts.push({path:['list',''], value: String('')='' }). key='list[]', value=encodeComponent('')=''. → 'list[]='.
  - 'x y': path=['list',''], value='x y'. key='list[]', value=encodeComponent('x y')='x+y'. → 'list[]=x+y'.
  
  So list produces: 'list[]=1&list[]=&list[]=x+y'.
  
  Let me verify parse: 'list[]=1' → list=['1']. 'list[]=' → list=['1','']. 'list[]=x+y' → decode value: 'x+y' → 'x y'. list=['1','','x y']. 

- deep: { k: { v: ['%'] } }.
  - k: path=['deep','k'], value={ v: ['%'] }.
    - v: path=['deep','k','v'], value=['%'].
      - '%': path=['deep','k','v',''], value='%'. key: 'deep' + '[k]' + '[v]' + '[]' = 'deep[k][v][]'. value: encodeComponent('%')='%25'. → 'deep[k][v][]=%25'.
  
  parse: 'deep[k][v][]=%25' → key 'deep[k][v][]', value decode '%25' → '%'. keys=['deep','k','v','']. assign: deep={k:{v:['%']}}. 

- 'we[ird': 'ok'. path=['we[ird'], value='ok'. key: encodeComponent('we[ird')='we%5Bird'. value: 'ok'. → 'we%5Bird=ok'.
  
  parse: key decode 'we%5Bird' → 'we[ird'. parseKey('we[ird'): regex fails (no closing bracket) → plain. node['we[ird']='ok'. 

- empty: ''. path=['empty'], value=''. value is '' → not null/undefined, not array, not object. So emit: parts.push({path:['empty'], value:'' }). key='empty', value=''. → 'empty='.
  
  parse: 'empty=' → key='empty', value=''. node['empty']=''. 

So the full stringify output:
`q=a+b%26c%3Dd%2Be&list[]=1&list[]=&list[]=x+y&deep[k][v][]=%25&we%5Bird=ok&empty=`

And parse should give back x. Let me trust it.

But wait, there's a subtlety with `empty: ''`. The value is empty string. In my `emit`, empty string is not null/undefined, so it gets emitted as `empty=`. Good. And in the test "nothing for null, undefined and empty containers", empty containers (arrays/objects) produce nothing, but empty string value produces `empty=`. Let me check that test.

Actually the test says: `nothing for null, undefined and empty containers`. So empty containers = empty arrays and empty objects. Empty string is a value, not a container. So `empty: ''` → `empty=`. Good, matches the round trip test.

Now let me reconsider the "nothing for null, undefined and empty containers" test. Let me look at what it might test. Probably `stringify({a: null, b: undefined, c: [], d: {}})` → ''. My emit handles: null → skip, undefined → skip, [] → length 0 skip, {} → keys length 0 skip. Good.

Now let me also double check the earlier passing stringify tests:
- `stringify({ a: { b: '1', c: { d: '2' } } })`:
  - a: path=['a'], value={b:'1', c:{d:'2'}}.
    - b: path=['a','b'], value='1'. key='a[b]', value='1'. → 'a[b]=1'.
    - c: path=['a','c'], value={d:'2'}.
      - d: path=['a','c','d'], value='2'. key='a[c][d]', value='2'. → 'a[c][d]=2'.
  - Result: 'a[b]=1&a[c][d]=2'. 

- `stringify({ l: ['1', '2'], o: [{ x: 'y' }] })`:
  - l: ['1','2'].
    - '1': path=['l',''], value='1'. key='l[]', value='1'. → 'l[]=1'.
    - '2': → 'l[]=2'.
  - o: [{x:'y'}].
    - {x:'y'}: path=['o',''], value={x:'y'}.
      - x: path=['o','','x'], value='y'. key='o[][x]', value='y'. → 'o[][x]=y'.
  - Result: 'l[]=1&l[]=2&o[][x]=y'. 

Now let me reconsider the `emit` function and the path building. There's a concern about efficiency (creating new arrays with spread), but that's fine for correctness.

Actually, let me reconsider whether I should encode the name in pathToKey. Let me check: for the name, I use encodeComponent(path[0]). For segments, encodeComponent(seg). Brackets literal. Good.

Wait, but there's a subtle issue with the empty string segment for arrays. When path[i] === '', I append '[]'. Good. But what about encodeComponent of the segment — for a normal key like 'b', encodeComponent('b')='b'. For 'a b', encodeComponent('a b')='a+b'. Good.

Now, let me also reconsider: in the `emit` function, when value is a string that's empty (''), I emit it. But what about when value is a number 0 or boolean false? String(0)='0', String(false)='false'. The spec says "Numbers and booleans are written with String". Good.

Let me also handle the case where the top-level object is passed. `stringify(object)` where object is the root. I iterate Object.keys(object) and emit with path=[key]. Good.

Now, one concern: the `emit` function checks `typeof value === 'object'`. But what about arrays? I check Array.isArray first, so arrays are handled before the object check. Good. And null: I check `value === null` first. Good.

Let me also reconsider: what if value is a function or something weird? The spec doesn't mention it, so I'll ignore.

Let me now also reconsider the parse side for the `emit`/path building consistency. Actually parse and stringify are independent enough. Let me just make sure the round trip works.

Let me also reconsider the "the later pair wins" test which passed before. Let me make sure my new parse still handles it. I didn't change parse's assign logic except for the empty-segment handling. Let me re-verify with the later-pair test. I don't know exactly what it tests, but let me assume it's like `a=1&a=2` → {a:'2'} and type replacement. My assign handles type replacement. Let me keep it.

Actually wait, I need to double-check the "the later pair wins" test still passes with my new assign. Let me look at what it might test. The spec says: "a key set twice keeps the last value, and if a pair needs an object or an array where something else is, that something else is replaced."

Example: `a=1&a[b]=2` → {a:{b:'2'}} (a was '1', replaced by object). Or `a[b]=2&a=1` → {a:'1'} (a was object, replaced by '1').

Let me trace `a=1&a[b]=2`:
- First: assign(root, ['a'], '1'). lastKey='a'. node['a']='1'. root={a:'1'}.
- Second: assign(root, ['a','b'], '2'). 
  - i=0: key='a', not last. child=root['a']='1'. nextKey='b'. nextKey !== ''. Check: child is '1', typeof !== 'object' → child={}. root['a']={}. node={}.
  - i=1: key='b', last. node['b']='2'.
  - root={a:{b:'2'}}. 

Let me trace `a[b]=2&a=1`:
- First: assign(root, ['a','b'], '2'). root={a:{b:'2'}}.
- Second: assign(root, ['a'], '1'). lastKey='a'. node['a']='1'. root={a:'1'}. 

Now let me reconsider my assign function once more with the new empty-segment handling. Let me rewrite it cleanly:

```js
function assign(root, keys, value) {
  let node = root;
  for (let i = 0; i < keys.length; i++) {
    const key = keys[i];
    const isLast = i === keys.length - 1;
    if (key === '') {
      // empty segment

Time is up. Stop thinking and write the final answer now.