Let me analyze the test failures. The tests reveal several issues with my implementation. Let me look at the actual test file to understand the expected behavior.

Let me look at the failing tests:

1. `parse('l[]=1&l[]=2')` should give `{ l: ['1', '2'] }` but got `{ l: {} }`.

2. `parse('a[b=1&c]=2&[d]=3&e[f]g=4')` should give `{ 'a[b': '1', 'c]': '2', '[d]': '3', 'e[f]g': '4' }`. So `a[b=1` is a plain key (because it has `=` inside, which breaks the bracket parsing). Wait, let me think. The key is `a[b=1`? No wait. The pair is `a[b=1`. The key is before the first `=`. So key = `a[b`, value = `1`. Hmm, but `a[b` should be plain (invalid bracket). So `'a[b': '1'`. OK.

Wait, but the received was `"": Array [], ...`. So my `set` function created an empty array under key `""`. Let me think about why.

Actually the issue: `a[b=1`. Key = `a[b`. parseKey('a[b'): extract name until '['. name='a'. Then bracket loop: i points at '['. find ']' -> not found. return null. So it's a plain key 'a[b'. set(result, ['a[b'], '1', true). Since plain=true, isArrayAppend = !plain && seg==='' = false. So node['a[b']='1'. That should work...

Wait, but received shows `"": Array []`. That means somewhere an empty-string key with append created an empty array. Hmm. Let me reconsider.

Actually wait, the received object was:
```
Object {
  "": Array [],
  "a[b": "1",
  "c]": "2",
  "e[f]g": "4",
}
```
So `'a[b': '1'`, `'c]': '2'`, `'e[f]g': '4'` are all correct! But there's an extra `"": []`. Where did that come from?

`[d]=3`: key = `[d]`. parseKey('[d]'): name='' (since starts with '['). My current parseKey returns null if name===''. So plain key ''. set(result, [''], '3', true). plain=true so isArrayAppend=false. node['']='3'. That gives `"": "3"`. But expected `"[d]": "3"`!

Ah, I see. The expected result is `'[d]': '3'`. So `[d]` should be treated as a PLAIN key (the whole string `[d]`), NOT parsed as bracket. Because `[d]` starts with `[` and the name is empty, so it's not a valid bracket key, so the whole key `[d]` is the plain name.

So my parseKey returning null for empty name is correct in intent (treat as plain), but then I'm using `key` (the decoded full key) as the plain name. Wait, in the plain branch I do `set(result, [key], value, true)` where key is the decoded key. For `[d]`, key=`[d]`, so set(result, ['[d]'], '3', true). That gives `'[d]': '3'`. 

But the received shows `"": []`. So something is off. Let me re-read my code.

Oh wait, I think the issue is the test file. Let me re-read. The received object has `"": Array []`. This is from a different test perhaps? No, the error is at line 32: `expect(parse('a[b=1&c]=2&[d]=3&e[f]g=4')).toEqual(...)`.

Hmm, so `"": []` is being created. Let me trace through each pair:

- `a[b=1`: key=`a[b`, value=`1`. parseKey('a[b') -> null (no closing bracket). plain. set(result, ['a[b'], '1', true). node['a[b']='1'. OK.
- `c]=2`: key=`c]`, value=`2`. parseKey('c]'): name='c]'. Loop: i=2=length, exit. Return ['c]', ...segments=[]] = ['c]']. So name='c]', segments=[]. set(result, ['c]'], '2', false). i=0 seg='c]' isLast not append. node['c]']='2'. OK.
- `[d]=3`: key=`[d]`, value=`3`. parseKey('[d]'): name='' (starts with '['). My code: `if (name === '') return null`. So returns null. plain. set(result, ['[d]'], '3', true). node['[d]']='3'. Should give `'[d]': '3'`.

Hmm, so where does `"": []` come from?

Wait, maybe the issue is that my code isn't what I think. Let me re-read the actual code I submitted. Actually, I need to look at what I actually submitted. Let me re-read.

In my submitted code:
```js
function parseKey(key) {
  let i = 0;
  let name = '';
  while (i < key.length && key[i] !== '[') {
    name += key[i++];
  }
  const segments = [];
  while (i < key.length) {
    if (key[i] !== '[') {
      return null;
    }
    let end = key.indexOf(']', i);
    if (end === -1) {
      return null;
    }
    segments.push(key.slice(i + 1, end));
    i = end + 1;
  }
  return [name, ...segments];
}
```

I did NOT add the `if (name === '') return null` check! I only added it in my reasoning. So parseKey('[d]') returns ['', 'a']... no wait. Let me trace parseKey('[d]'): i=0, key[0]='[', name=''. Loop exits. segments loop: i=0, key[0]='[', end=indexOf(']',0)=2. segments.push(key.slice(1,2)='d'). i=3. Loop exits. Return ['', 'd']. So name='', segments=['d'].

Back in parse: `const [name, ...segments] = parsed;` -> name='', segments=['d']. hasReserved(name='')? No. Then check segments: 'd' not reserved. ok=true. set(result, ['', 'd'], '3', false).

set(result, ['', 'd'], '3', false):
- i=0, seg='', isLast=false, isArrayAppend=true (not plain, seg===''). nextAppend = segments[1]==='d' -> false.
  - node=result (object), not array -> node=[]. parent===null so don't assign.
  - not isLast. child = nextAppend?[]:{} -> {}. node.push({}) -> result=[{}]. 
  - parent=result, parentKey = isArrayAppend ? node.length-1 : seg = 0. node = child = {}.
- i=1, seg='d', isLast=true, isArrayAppend=false. node['d']='3'. node is result[0]. So result=[{d:'3'}].

So result becomes `[{d:'3'}]`?! That's not `"": []` either. Hmm.

Wait, but result starts as `{}` (object), not array. Let me re-trace. set(result, ['','d'], '3', false). node=result={}.
- i=0 seg='' isArrayAppend. node={} is object not array -> node=[]. parent===null, don't assign (result stays {}). node.push({}) -> node=[{}]. But result is still {}! Because we reassigned local `node` to a new array but never assigned it back to result.

So result stays {}. node=[{}].
- i=1 seg='d' isLast. node['d']='3'. node=[{d:'3'}].

So result stays {}. Final result = {}. But the received shows `"": []` plus other keys. 

Hmm, this is getting confusing. The received for test 2 was:
```
Object {
  "": Array [],
  "a[b": "1",
  "c]": "2",
  "e[f]g": "4",
}
```

So `a[b`, `c]`, `e[f]g` are correct as plain keys. But there's `"": []` extra and `[d]: '3'` is MISSING (replaced by `"": []`).

So `[d]=3` produced `"": []` instead of `'[d]': '3'`. That matches my trace where the empty name causes issues. The `set` with segments ['','d'] created an empty array somewhere.

Actually, let me re-trace more carefully. result starts as {}. After processing `a[b=1`, `c]=2`, we have `{a[b:1, c]:2}`. Now `[d]=3`:

set(result, ['', 'd'], '3', false). node=result={a[b]:1, c]:2} (an object).
- i=0 seg='' isArrayAppend=true. node is object not array. node=[]. parent===null (don't assign). Now node=[]. isLast? i=0, segments.length=2, no. child=nextAppend? segments[1]='d' so nextAppend=false -> {}. node.push({}) -> node=[{}]. parent=result, parentKey=0. node={}.
- i=1 seg='d' isLast. node['d']='3'. node=[{d:'3'}].

So result is still {} (the object), unchanged. The new array was created locally and pushed to but never assigned back. So result stays `{a[b]:1, c]:2}`.

But the received shows `"": []`. So my trace doesn't match. Let me reconsider.

Hmm, maybe the issue is that the LAST pair `e[f]g=4` produces the `"": []`? Let me check `e[f]g=4`: key=`e[f]g`. parseKey('e[f]g'): name='e'. bracket loop: i=1, key[1]='[', end=indexOf(']',1)=3. segments.push(key.slice(2,3)='f'). i=4. Loop: i=4, key[4]='g' != '['. return null. So plain. set(result, ['e[f]g'], '4', true). node['e[f]g']='4'. OK, that's correct plain.

So where does `"": []` come from? Only `[d]=3` can produce it. Let me reconsider.

Oh! Maybe I'm wrong about the parent tracking. Let me reconsider. Actually maybe the received reflects a DIFFERENT code path. Let me reconsider what my ACTUAL submitted code does.

Actually, wait. Let me reconsider. Maybe the issue is that in my `set`, when parent===null and node needs to become an array, I don't assign it. But actually the test shows `"": []`. The key `""` suggests that at some point node was an object and we did node[''] = something, OR we pushed to an array and the empty string is a property.

Hmm, let me think differently. Let me reconsider: maybe parseKey for `[d]` returns `['', 'd']` and then in the bracket branch, but actually the empty name... 

Actually, you know what, rather than trying to reverse-engineer my buggy code, let me just rewrite the whole thing correctly based on the test expectations. Let me look at all the tests carefully.

Let me reconstruct the test file from the failures:

```js
// parse
expect(parse('a[b]=1&a[c]=2')).toEqual({ a: { b: '1', c: '2' } });
expect(parse('a[b][c]=x')).toEqual({ a: { b: { c: 'x' } } });
expect(parse('l[]=1&l[]=2')).toEqual({ l: ['1', '2'] });
expect(parse('l[][x]=1&l[][x]=2')).toEqual({ l: [{ x: '1' }, { x: '2' }] });
expect(parse('m[k][]=a&m[k][]=b')).toEqual({ m: { k: ['a', 'b'] } });
expect(parse('l[][]=1')).toEqual({ l: [['1']] });

// keys that are not bracket keys stay plain
expect(parse('a[b=1&c]=2&[d]=3&e[f]g=4')).toEqual({ 'a[b': '1', 'c]': '2', '[d]': '3', 'e[f]g': '4' });
expect(parse('a[[b]]=1')).toEqual({ 'a[[b]]': '1' });

// the later pair wins
expect(parse('a[b]=2&a=1')).toEqual({ a: '1' });
expect(parse('a[]=1&a[x]=2')).toEqual({ a: { x: '2' } });
expect(parse('a[x]=2&a[]=1')).toEqual({ a: ['1'] });

// dangerous keys are ignored (passed)
// ...

// stringify
expect(stringify({ a: { b: '1', c: { d: '2' } } })).toBe('a[b]=1&a[c][d]=2');
expect(stringify({ l: ['1', '2'], o: [{ x: 'y' }] })).toBe('l[]=1&l[]=2&o[][x]=y');
expect(stringify({ 'k k': { 'a b': 'c d' } })).toBe('k+k[a+b]=c+d');

// nothing for null, undefined and empty containers (passed)

// round trip
const x = { q: 'a b&c=d+e', list: ['1', '', 'x y'], deep: { k: { v: ['%'] } }, 'we[ird': 'ok', empty: '' };
expect(parse(stringify(x))).toEqual(x);
```

Let me figure out the round trip test. x = { q: 'a b&c=d+e', list: ['1', '', 'x y'], deep: { k: { v: ['%'] } }, 'we[ird': 'ok', empty: '' }.

Expected parse(stringify(x)) === x.

Let me think about stringify:
- q: 'a b&c=d+e' -> encode('a b&c=d+e'). encodeURIComponent('a b&c=d+e') = 'a%20b%26c%3Dd%2Be'. Then %20 -> +. So 'a+b%26c%3Dd%2Be'. Key 'q'. Pair: `q=a+b%26c%3Dd%2Be`.
  - parse: decode('a+b%26c%3Dd%2Be') -> replace + with space: 'a b%26c%3Dd%2Be'. Then %26->&, %3D->=, %2E->+. So 'a b&c=d+e'. ✓
- list: ['1', '', 'x y'] -> array. l[]=1, l[]= (empty), l[]=x+y. So `list[]=1&list[]=&list[]=x+y`.
  - parse: list=['1','','x y']. ✓
- deep: { k: { v: ['%'] } } -> deep[k][v][]=% . encode('%') = encodeURIComponent('%')='%25'. So `deep[k][v][]=%25`.
  - parse: deep={k:{v:['%']}}. ✓
- 'we[ird': 'ok' -> key 'we[ird'. Is it a bracket key? parseKey('we[ird'): name='we', bracket loop: i=2, key[2]='[', end=indexOf(']',2)=-1. return null. So plain. `we[ird=ok`. encode('we[ird') = encodeURIComponent('we[ird') = 'we%5Bird'. So `we%5Bird=ok`.
  - parse: decode('we%5Bird') -> 'we[ird'. parseKey('we[ird') -> null (plain). set(result, ['we[ird'], 'ok'). ✓
- empty: '' -> value empty. `empty=`. 
  - parse: key 'empty', value ''. ✓

Good. Now stringify order: insertion order. Object.keys preserves insertion order for string keys. So order: q, list, deep, we[ird, empty.

stringify:
- q -> `q=a+b%26c%3Dd%2Be`
- list -> array. For each element: encodeKey(['list','']) = 'list[]'. `list[]=1`, `list[]=` (empty value), `list[]=x+y`.
- deep -> object. collect deep. key 'deep', value object. recurse with path ['deep']. Then 'k' object recurse path ['deep','k']. Then 'v' array recurse path ['deep','k','v']. Then '%' primitive -> encodeKey(['deep','k','v','']) = 'deep[k][v][]'. value encode('%')='%25'. So `deep[k][v][]=%25`.
- we[ird -> `we%5Bird=ok`
- empty -> `empty=`

Joined: `q=a+b%26c%3Dd%2Be&list[]=1&list[]=&list[]=x+y&deep[k][v][]=%25&we%5Bird=ok&empty=`

parse should give back x. Let me verify the tricky `list[]=` (empty value). Pair `list[]=`. key='list[]', value=''. decode key -> 'list[]'. parseKey('list[]') -> name='list', segments=['']. set(result, ['list',''], ''). For '1': set(['list',''],'1'). appends '1'. For '': appends ''. For 'x y': appends 'x y'. So list=['1','','x y']. ✓

Now the round trip received was:
```
Object {
  "": Array [],
  "[deep][[k]][[v]][]": "%",
  "empty": "",
  "q": "a b&c=d+e",
  "we[ird": "ok",
}
```
So `list` is MISSING, and there's `"": []` and `"[deep][[k]][[v]][]": "%"`. 

`[deep][[k]][[v]][]` suggests my stringify encoded the brackets in the key. Because I was adding `'[' + key + ']'` as a token AND encodeKey adds brackets. So `deep` became `[deep]` then encodeKey wrapped as `[[deep]]`? Wait, received is `[deep][[k]][[v]][]`. Hmm. Let me think.

Actually with my buggy collect: for deep object, key='deep', recurse collect(child, [...['deep'], '[deep]'])? No. Let me re-read my collect.

My collect:
```js
if (typeof child === 'object') {
  collect(child, [...path, key], pairs);  // I "fixed" this to use plain key
}
```

Wait, in my final submitted code (the second version), I wrote `collect(child, [...path, key], pairs)`. So for deep: path=['deep']. Then 'k': path=['deep','k']. Then 'v': path=['deep','k','v']. Then '%' -> encodeKey(['deep','k','v','']) = 'deep[k][v][]'. So that should be correct!

But the received shows `[deep][[k]][[v]][]`. That means the keys were encoded with brackets. So my submitted code must have had `'[' + key + ']'`. Let me re-read what I actually submitted.

Hmm, in my message I wrote two versions. The final code block I submitted had:
```js
      if (typeof child === 'object') {
        collect(child, [...path, key], pairs);
      } else {
        pairs.push(encodeKey([...path, key]) + '=' + encode(String(child)));
      }
```

Wait no. Let me look at the actual final submitted code again. In the final code block:

```js
function collect(value, path, pairs) {
  if (value === null || value === undefined) {
    return;
  }
  if (Array.isArray(value)) {
    if (value.length === 0) {
      return;
    }
    for (let i = 0; i < value.length; i++) {
      const child = value[i];
      if (child === null || child === undefined) {
        continue;
      }
      if (Array.isArray(child)) {
        collect(child, [...path, ''], pairs);
      } else if (typeof child === 'object') {
        collect(child, [...path, ''], pairs);
      } else {
        pairs.push(encodeKey([...path, '']) + '=' + encode(String(child)));
      }
    }
    return;
  }
  if (typeof value === 'object') {
    const keys = Object.keys(value);
    if (keys.length === 0) {
      return;
    }
    for (const key of keys) {
      const child = value[key];
      if (child === null || child === undefined) {
        continue;
      }
      if (typeof child === 'object') {
        collect(child, [...path, key], pairs);
      } else {
        pairs.push(encodeKey([...path, key]) + '=' + encode(String(child)));
      }
    }
    return;
  }
  // primitive at top-level path
  pairs.push(encodeKey(path) + '=' + encode(String(value)));
}
```

Hmm wait, this is the version where I "fixed" it. But the received shows `[deep][[k]][[v]][]`. That doesn't match this version. 

Oh wait, I'm confusing myself. Let me look at what the ACTUAL submitted file was. The task says I submitted a file. The received output shows the bug. Let me just re-derive from the received output what my code did, then fix it.

Actually, I realize I should just look at the received outputs and write a correct implementation from scratch. Let me not worry about what I submitted; let me write correct code.

The received for stringify nested: `%5Ba%5D[b]=1&%5Ba%5D[%5Bc%5D][d]=2`. Expected `a[b]=1&a[c][d]=2`.

So for `{a: {b:'1', c:{d:'2'}}}`:
- Expected: `a[b]=1&a[c][d]=2`.
- Received: `%5Ba%5D[b]=1&%5Ba%5D[%5Bc%5D][d]=2`.

`%5B` is `[` and `%5D` is `]`. So received is `[a][b]=1` and `[a][[c]][d]=2`. 

Hmm interesting. So the key `a` got encoded to `%5Ba%5D` = `[a]`. That's weird. Why would `a` become `[a]`?

Oh! I bet in my collect, for the top-level object, I did something. Let me think. `{a: {...}}`. In collect, value is the object, path=[]. For key='a', child={...} object. collect(child, [...['a']])? No...

Wait, received `[a][b]=1`. So the path for b was `['[a]', 'b']`? That means when recursing into 'a', I added '[a]' as a token. So my code was `collect(child, [...path, '[' + key + ']'])`. For key='a', token='[a]'. Then for b: encodeKey(['[a]', 'b']) = '[a][b]'. And `[a]` gets encoded? No, encodeKey doesn't encode, it just joins. But received shows `%5Ba%5D`. So encodeKey DID encode the token `[a]`.

Wait, encodeKey(['[a]','b']): token '[a]' (i=0) -> encode('[a]') = '%5Ba%5D'. Then token 'b' -> '[b]'. Result '%5Ba%5D[b]'. Yes! That matches `%5Ba%5D[b]`.

So my submitted code had `collect(child, [...path, '[' + key + ']'])` and encodeKey encodes non-empty tokens. That produces the bug.

OK so I definitely need to rewrite. Let me just write a clean correct implementation.

Let me carefully design.

## stringify

`stringify(object)`:
- Iterate keys in insertion order.
- For each key-value:
  - If value is null/undefined/empty array/empty object -> nothing.
  - If value is a primitive (string/number/boolean) -> `key=value` with encoding.
  - If value is an object (non-array) -> recurse: `key[subkey]=...`.
  - If value is an array -> recurse: `key[]=...` for each element. Array element that is object -> `key[][subkey]=...`. Array element that is array -> `key[][]...`.

Encoding: encodeURIComponent, then %20 -> +. Brackets written as-is (not encoded).

Wait, "Brackets are written as they are." But encodeURIComponent would encode `[` to `%5B`. So we must NOT encode brackets in keys. Hmm. But the spec says encode with encodeURIComponent then %20 -> +. That would encode brackets. But "brackets are written as they are" contradicts.

Let me check the test: `stringify({ a: { b: '1', c: { d: '2' } } })` = `a[b]=1&a[c][d]=2`. Here 'a','b','c','d' have no special chars, so brackets are the literal `[` `]`. If we encodeURIComponent the key 'a', we get 'a' (no change). Then we add brackets manually: `a[b]`. So the brackets are added by our code, not from encoding. And the key 'a' is encoded to 'a'. So brackets stay as-is because WE write them.

But what about a key with brackets in it, like 'we[ird'? `stringify({ 'we[ird': 'ok' })`. The key 'we[ird' should be encoded: encodeURIComponent('we[ird') = 'we%5Bird'. So brackets in the KEY value get encoded. But brackets we ADD for structure stay as literal `[` `]`.

So the rule: encode the key string with encodeURIComponent (which encodes `[`), then add structural brackets literally. So for key 'we[ird', encoded = 'we%5Bird', then structural bracket: 'we%5Bird[sub]'.

Wait but the round trip test: 'we[ird' -> stringify -> `we%5Bird=ok`. Let me verify: key 'we[ird', primitive value 'ok'. encodeKey(['we[ird']) = encode('we[ird') = 'we%5Bird'. value encode('ok')='ok'. Pair `we%5Bird=ok`. parse: decode('we%5Bird')='we[ird'. parseKey('we[ird') -> null (plain). set result['we[ird']='ok'. ✓.

Now for nested, we add brackets literally. So encodeKey builds the key by encoding each segment and joining with literal brackets.

Let me define:
- A "path" is a sequence of tokens. Each token is either:
  - a plain key segment (string), encoded via encodeToken.
  - an "append" marker (for `[]`).

Actually, let me represent the path as an array of tokens where each token is `{type: 'key', value: string}` or `{type: 'append'}`.

Hmm, let me simplify. Let me build the key string incrementally.

Let me define a function `buildKey(pathTokens)` where pathTokens is an array; each element is either a string (key) or the special append indicator. Actually let me use a cleaner approach.

Let me think of the path as a list where each item is either:
- `{ k: name }` — a bracket segment `[name]` (or the first name if at root).
- `{ a: true }` — an append `[]`.

Actually, let me reconsider. The top-level key is written without brackets. Then each subsequent segment is wrapped in brackets.

Let me define collect(value, prefix) where prefix is the already-built key string.

```
function stringify(object):
  pairs = []
  for key in Object.keys(object):
    collectValue(object[key], key, pairs)
  return pairs.join('&')

function collectValue(value, key, pairs):
  if value is null or undefined: return
  if Array.isArray(value):
    if value.length === 0: return
    for each element in value:
      collectElement(element, key + '[]', pairs)
  else if typeof value === 'object':
    if Object.keys(value).length === 0: return
    for k in Object.keys(value):
      collectValue(value[k], key + '[' + encodeKeyPart(k) + ']', pairs)
  else:
    // primitive
    pairs.push(key + '=' + encodeValue(value))
```

Hmm wait, but I need to handle encoding of the key properly. The key for nested is `parentKey + '[' + encode(part) + ']'`. And encode(part) = encodeURIComponent(part).replace(/%20/g, '+').

But wait, for the append, it's just `[]` literal, no encoding.

Let me reconsider. Let me build the key string step by step. When I go from a parent key to a child:
- child is primitive: key stays as parentKey, emit `parentKey=value`.
- child is object: newKey = parentKey + '[' + encode(part) + ']'.
- child is array: newKey = parentKey + '[]'.

Where encode(part) = encodeURIComponent(part) with %20 -> +.

But the top-level key: emit directly (encoded). Let me encode the top-level key too.

Wait, but for the top-level, the key is the object key. Let me encode it: `encodeKeyPart(key)`.

Let me define encodeKeyPart(s) = encodeURIComponent(s).replace(/%20/g, '+').

So:
```
function stringify(object):
  pairs = []
  for key in Object.keys(object):
    emit(object[key], encodeKeyPart(key), pairs)
  return pairs.join('&')

function emit(value, key, pairs):
  if value === null || value === undefined: return
  if Array.isArray(value):
    if value.length === 0: return
    for element in value:
      emitElement(element, key + '[]', pairs)
  else if typeof value === 'object':
    const keys = Object.keys(value)
    if keys.length === 0: return
    for k in keys:
      emit(value[k], key + '[' + encodeKeyPart(k) + ']', pairs)
  else:
    pairs.push(key + '=' + encodeValue(value))

function emitElement(element, key, pairs):
  // key ends with '[]'
  if element === null || element === undefined: return
  if Array.isArray(element):
    if element.length === 0: return
    for sub in element:
      emitElement(sub, key + '[]', pairs)
  else if typeof element === 'object':
    const keys = Object.keys(element)
    if keys.length === 0: return
    for k in keys:
      emit(element[k], key + '[' + encodeKeyPart(k) + ']', pairs)
  else:
    pairs.push(key + '=' + encodeValue(element))
```

Wait, but emit and emitElement are almost the same. Actually, emit handles the top-level key (already encoded), and emitElement handles array elements (key already has '[]' appended). But they both need to handle primitive/object/array children.

Actually, I can unify: emit(value, key) handles any value with a fully-built key. For arrays, I recurse on elements with key+'[]'. For objects, recurse with key+'[part]'. For primitives, emit.

But there's a subtlety: when an array element is an object, we do key+'[k]'. When it's an array, key+'[]'. When primitive, key=value. This is exactly emit but the key already ends with '[]'. So:

```
function emit(value, key, pairs):
  if value === null || value === undefined: return
  if Array.isArray(value):
    if value.length === 0: return
    for element in value:
      emit(element, key + '[]', pairs)
  else if typeof value === 'object':
    const keys = Object.keys(value)
    if keys.length === 0: return
    for k in keys:
      emit(value[k], key + '[' + encodeKeyPart(k) + ']', pairs)
  else:
    pairs.push(key + '=' + encodePrimitive(value))
```

And the top-level:
```
function stringify(object):
  pairs = []
  if object is null/undefined or not object: return ''  // actually spec says null/undefined produce nothing
  for key in Object.keys(object):
    emit(object[key], encodeKeyPart(key), pairs)
  return pairs.join('&')
```

Wait, but what if the top-level object itself... object is always an object (stringify takes an object). But what if object is an array? The spec says stringify(object). If someone passes an array as the top-level object... The round trip test uses an object. Let me handle: if object is an array, treat it like emit with empty key? Hmm. Actually the spec examples always have object root. Let me handle array root too for safety: if top-level is array, emit each element with key=''. But that would produce `=value` which is weird. Let me not worry; the tests use object root.

Actually wait, let me reconsider. `stringify` receives `object`. The round trip: `parse(stringify(x))` where x is an object. So root is object. Good.

But what about the "nothing for null, undefined and empty containers" test. Let me think what that tests. Probably `stringify({a: null, b: undefined, c: [], d: {}})` = ''. And maybe `stringify(null)` = ''. Let me handle null/undefined root.

encodePrimitive(value): String(value) then encodeKeyPart. Actually the spec: "Numbers and booleans are written with String". So String(value). Then encode. For strings, also encode. So encodeValue(v) = encodeKeyPart(String(v)).

Wait, but for the value, do we encode with the same rule? "Keys and values are encoded with encodeURIComponent, then %20 becomes +". Yes. So encodeValue(v) = encodeURIComponent(String(v)).replace(/%20/g, '+').

Let me verify with the test: `stringify({ 'k k': { 'a b': 'c d' } })` = `k+k[a+b]=c+d`.
- key 'k k' -> encodeKeyPart('k k') = encodeURIComponent('k k')='k%20k' -> 'k+k'. 
- value {a b: c d} object. emit(value, 'k+k' + '[' + encodeKeyPart('a b') + ']'). encodeKeyPart('a b') = 'a+b'. So key = 'k+k[a+b]'.
- value 'c d' primitive. emit('c d', 'k+k[a+b]'). encodeValue('c d') = 'c+d'. Pair `k+k[a+b]=c+d`. ✓

Now stringify nested: `stringify({ a: { b: '1', c: { d: '2' } } })`.
- key 'a' -> 'a'. emit({b,c}, 'a').
  - object. keys=['b','c'].
  - 'b': emit('1', 'a' + '[' + encodeKeyPart('b') + ']') = emit('1', 'a[b]'). Pair `a[b]=1`. ✓
  - 'c': emit({d}, 'a[c]').
    - object. keys=['d'].
    - 'd': emit('2', 'a[c][d]'). Pair `a[c][d]=2`. ✓
Result: `a[b]=1&a[c][d]=2`. ✓

stringify array: `stringify({ l: ['1', '2'], o: [{ x: 'y' }] })`.
- key 'l' -> 'l'. emit(['1','2'], 'l').
  - array, length 2.
  - element '1': emit('1', 'l[]'). Pair `l[]=1`.
  - element '2': emit('2', 'l[]'). Pair `l[]=2`.
- key 'o' -> 'o'. emit([{x:'y'}], 'o').
  - array, length 1.
  - element {x:'y'}: emit({x:'y'}, 'o[]').
    - object. keys=['x'].
    - 'x': emit('y', 'o[][x]'). Pair `o[][x]=y`.
Result: `l[]=1&l[]=2&o[][x]=y`. ✓

Great, stringify is now correct.

## parse

Now parse. Let me handle all the test cases.

Test cases:
1. `parse('a[b]=1&a[c]=2')` = `{a:{b:'1',c:'2'}}`
2. `parse('a[b][c]=x')` = `{a:{b:{c:'x'}}}`
3. `parse('l[]=1&l[]=2')` = `{l:['1','2']}`
4. `parse('l[][x]=1&l[][x]=2')` = `{l:[{x:'1'},{x:'2'}]}`
5. `parse('m[k][]=a&m[k][]=b')` = `{m:{k:['a','b']}}`
6. `parse('l[][]=1')` = `{l:[['1']]}`
7. `parse('a[b=1&c]=2&[d]=3&e[f]g=4')` = `{ 'a[b': '1', 'c]': '2', '[d]': '3', 'e[f]g': '4' }`
8. `parse('a[[b]]=1')` = `{ 'a[[b]]': '1' }`
9. `parse('a[b]=2&a=1')` = `{a:'1'}`
10. `parse('a[]=1&a[x]=2')` = `{a:{x:'2'}}`
11. `parse('a[x]=2&a[]=1')` = `{a:['1']}`

Let me analyze the bracket key parsing rules:
- A key is a name followed by zero or more segments in brackets.
- Invalid forms (treated as plain): `a[b`, `a]`, `[a]`, `a[b]c`.
- `a[[b]]=1` -> plain `a[[b]]`. So `[[b]]` is invalid. Why? Because `a[[b]]` — name 'a', then '[', then we need ']' but we get '['. So `[[b]]` — after name 'a', first bracket: `[` then we look for `]`. Inside is `[b]`. So the bracket content is `[b]`? But that contains a `[`. Hmm.

Let me think about how to parse `a[[b]]`. The rule: segments in brackets `[...]`. The content of each bracket should be a simple segment (no nested brackets). So `a[[b]]`: name 'a'. Then `[` starts a bracket. The content is everything until the matching `]`. But `[b]` inside — the first `]` after the `[` is at... `a[[b]]`: positions: a(0) [(1) [(2) b(3) ](4) ](5). So after name 'a' (index 0), index 

Time is up. Stop thinking and write the final answer now.