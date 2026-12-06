Let me analyze the failing test.

```javascript
expect(render('{{#flag}}on{{/flag}}{{^flag}}off{{/flag}}', { flag: true })).toBe('on');
```

Expected: "on", Received: "onoff"

So the issue is that `{{^flag}}` is rendering "off" even though `flag` is `true`.

Wait, let me look at my `isSectionEmpty` function. For `flag: true`, `isSectionEmpty(true)` should return false (since it's not empty). So the inverted section `{{^flag}}` should NOT render.

Wait, let me re-read. The received is "onoff". So `{{#flag}}on{{/flag}}` rendered "on" (correct), and `{{^flag}}off{{/flag}}` rendered "off" (incorrect - should be empty).

Hmm, so why is the inverted section rendering "off"?

Let me look at my inverted section handling. When we parse `{{^flag}}`, I create a section with `inverted: true`. Then in `renderChild`, for a section:

```javascript
case 'section': {
  const value = lookup(child.name, stack);
  if (isSectionEmpty(value)) {
    return child.inverted ? renderNode(child, stack) : '';
  }
  ...
}
```

For `flag: true`, `isSectionEmpty(true)` returns false. So we skip the inverted branch. Then:

```javascript
if (Array.isArray(value)) { ... }
return renderNode(child, stack.concat(value));
```

Wait! Here's the bug. When the value is `true` (not an array, not empty), we go to `renderNode(child, stack.concat(value))`. But `value` is `true`, so `stack.concat(true)` gives `[data, true]`. Then `renderNode` renders the children with context `true`. The child is just text "off"... wait no.

Wait, let me re-read the test. The inverted section `{{^flag}}off{{/flag}}`. The value of `flag` is `true`. `isSectionEmpty(true)` is false. So we go to the non-empty branch. Since it's not an array, we do `renderNode(child, stack.concat(true))`.

But this is an INVERTED section! I forgot to check `child.inverted` in the non-empty branch.

For an inverted section with a non-empty value, we should render nothing.

Let me fix this:

```javascript
case 'section': {
  const value = lookup(child.name, stack);
  if (isSectionEmpty(value)) {
    return child.inverted ? renderNode(child, stack) : '';
  }
  if (child.inverted) {
    // inverted section with non-empty value: render nothing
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
```

Wait, but the spec says:

"An inverted section is rendered once (with the same context) exactly when a section would render nothing."

So an inverted section renders when the section would render nothing (i.e., empty). And it renders once with the same context.

So for inverted sections:
- If empty: render once with same context
- If not empty: render nothing

My fix handles this correctly. Let me add the `if (child.inverted) return '';` after the empty check.

Actually, let me reconsider. The structure should be:

```javascript
case 'section': {
  const value = lookup(child.name, stack);
  if (isSectionEmpty(value)) {
    // section renders nothing; inverted renders here
    return child.inverted ? renderNode(child, stack) : '';
  }
  // section has content
  if (child.inverted) {
    return ''; // inverted section with non-empty value renders nothing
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
```

This is correct. Let me update the code.