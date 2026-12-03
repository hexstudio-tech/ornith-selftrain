Let me build a complete todo-list app following all the requirements. Let me carefully go through each requirement.

1. A `<main>` with an `<h1>`, and a `<form id="todo-form">` containing a `<label for="new-todo">`, an `<input id="new-todo">` and a submit button "Add".

2. Submitting the form adds the trimmed text as a new item at the end of `<ul id="todo-list">` and clears the input. Empty or whitespace-only text adds nothing.

3. Each item is an `<li>` containing:
   - a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text;
   - a `<span class="text">` with the todo text;
   - a `<button class="delete">` whose accessible name is "Delete " followed by the todo text (e.g. "Delete Buy milk").
   Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it. Delete removes the item.

4. `<p id="count">` always shows the number of NOT completed items: "0 items left", "1 item left", "2 items left", ...

5. Filter buttons inside `<div id="filters">`: `<button data-filter="all">All</button>`, `data-filter="active"` (Active), `data-filter="completed"` (Completed). Exactly one has `aria-pressed="true"` (the current filter; "all" at start), the others `aria-pressed="false"`. Items not matching the current filter are not visible.

6. `<button id="clear-completed">Clear completed</button>` removes all completed items.

7. Persistence: after every change, save the list to `localStorage` under the key `"todos"` as a JSON array of `{"text": string, "done": boolean}` in display order. On page load, restore the list from that key.

8. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me write the HTML first.

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>TODO</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>TODO</h1>
    <form id="todo-form">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" autocomplete="off" required>
      <button type="submit">Add</button>
    </form>
    <ul id="todo-list"></ul>
    <p id="count">0 items left</p>
    <div id="filters">
      <button data-filter="all" aria-pressed="true">All</button>
      <button data-filter="active" aria-pressed="false">Active</button>
      <button data-filter="completed" aria-pressed="false">Completed</button>
    </div>
    <button id="clear-completed">Clear completed</button>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the checkbox accessible name needs to be exactly the todo text. A checkbox with a label... The accessible name of a checkbox. If I use a `<label>` associated with the checkbox, the accessible name would be the label text. But the requirement says the accessible name is exactly the todo text. 

Actually, for a checkbox, the accessible name can be derived from:
- The `aria-label` attribute
- A associated `<label>` element
- The `aria-labelledby` attribute

The simplest way to get the accessible name exactly equal to the todo text is to use `aria-label` on the checkbox. But wait, if I use a `<label>` wrapping or associated, the accessible name would be the label text. Let me think about which is cleaner.

Actually, using `aria-label` on the checkbox is the most reliable way to set the accessible name exactly to the todo text. Let me use that.

Hmm, but there's a subtlety. If I use a `<label>` element associated with the checkbox, the accessible name is the label content. That could also work. But `aria-label` is simpler and guarantees exact match.

Let me use `aria-label` on the checkbox.

For the delete button, accessible name is "Delete " + todo text. I can use `aria-label="Delete " + text`.

Let me now write the app.js.

```js
(function () {
  'use strict';

  const STORAGE_KEY = 'todos';

  const form = document.getElementById('todo-form');
  const input = document.getElementById('new-todo');
  const list = document.getElementById('todo-list');
  const countEl = document.getElementById('count');
  const filters = document.getElementById('filters');
  const clearCompletedBtn = document.getElementById('clear-completed');

  let todos = [];
  let currentFilter = 'all';

  // Load from localStorage
  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          todos = parsed.filter(function (t) {
            return t && typeof t.text === 'string';
          }).map(function (t) {
            return { text: t.text, done: Boolean(t.done) };
          });
        }
      }
    } catch (e) {
      todos = [];
    }
  }

  // Save to localStorage
  function save() {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  }

  function createTodo(text) {
    todos.push({ text: text, done: false });
  }

  function render() {
    list.innerHTML = '';

    todos.forEach(function (todo, index) {
      const li = document.createElement('li');
      if (todo.done) {
        li.classList.add('completed');
      }

      // Determine visibility based on filter
      let visible = true;
      if (currentFilter === 'active') {
        visible = !todo.done;
      } else if (currentFilter === 'completed') {
        visible = todo.done;
      }
      li.hidden = !visible;

      const checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.className = 'toggle';
      checkbox.checked = todo.done;
      checkbox.setAttribute('aria-label', todo.text);
      checkbox.addEventListener('change', function () {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      const span = document.createElement('span');
      span.className = 'text';
      span.textContent = todo.text;

      const deleteBtn = document.createElement('button');
      deleteBtn.className = 'delete';
      deleteBtn.textContent = 'Delete ' + todo.text;
      deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);
      deleteBtn.addEventListener('click', function () {
        todos.splice(index, 1);
        save();
        render();
      });

      li.appendChild(checkbox);
      li.appendChild(span);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    });

    updateCount();
    updateFilters();
  }

  function updateCount() {
    const left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? '1 item left' : left + ' items left';
  }

  function updateFilters() {
    const buttons = filters.querySelectorAll('button');
    buttons.forEach(function (btn) {
      const isActive = btn.getAttribute('data-filter') === currentFilter;
      btn.setAttribute('aria-pressed', isActive ? 'true' : 'false');
    });
  }

  form.addEventListener('submit', function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (text === '') return;
    createTodo(text);
    input.value = '';
    save();
    render();
    input.focus();
  });

  filters.addEventListener('click', function (e) {
    const btn = e.target.closest('button[data-filter]');
    if (!btn) return;
    currentFilter = btn.getAttribute('data-filter');
    render();
  });

  clearCompletedBtn.addEventListener('click', function () {
    todos = todos.filter(function (t) { return !t.done; });
    save();
    render();
  });

  load();
  render();
})();
```

Wait, there's an issue with the delete button. The requirement says the accessible name is "Delete " followed by the todo text. If I set `textContent = 'Delete ' + todo.text` and also `aria-label = 'Delete ' + todo.text`, then the accessible name would be from aria-label. That's fine. But actually, if the button has text content, the accessible name is the text content. Adding aria-label overrides it but should be the same. Let me keep aria-label to be safe and exact.

Actually, wait. There might be a concern: the requirement says the accessible name is exactly "Delete " followed by the todo text. With textContent set, the accessible name is the text content which is exactly that. So I don't strictly need aria-label. But having both is fine. Let me keep just textContent actually, or aria-label. Let me use aria-label to be explicit and exact.

Hmm, but actually there's a subtle issue. If I use aria-label on the checkbox, then the checkbox's accessible name is the todo text. Good.

Now, for the checkbox, I need to make sure the accessible name is exactly the todo text. Using aria-label is the cleanest.

Let me reconsider the visibility. The requirement says "Items not matching the current filter are not visible." Using `li.hidden = true` makes them not visible. That works. Alternatively, I could remove them from DOM, but then re-adding would lose state. Using `hidden` attribute is cleaner for preserving state. But `hidden` attribute removes from accessibility tree too, which is fine since they're not visible.

Actually, let me think about whether `hidden` is the best approach. The requirement says "not visible". `hidden` attribute does that and also hides from assistive tech. That should be fine.

Let me reconsider requirement 4: `<p id="count">` always shows the number of NOT completed items. This is independent of filter. So updateCount counts all non-done items regardless of filter. Good.

Now let me think about accessibility / WCAG.

Colour contrast: I need to ensure good contrast. Let me use dark text on light background. E.g., background white, text dark (#1a1a1a or similar). Buttons should have good contrast.

Let me design a clean, high-contrast theme.

Let me also make sure the label is properly associated with the input via `for`/`id`.

For the checkbox accessible name: using aria-label. Good.

Let me also think about the "Add" button - it's a submit button inside a form, so clicking it submits the form. Good.

Now, one concern: the requirement says "a submit button 'Add'". So `<button type="submit">Add</button>`. Good.

Let me also consider: should the count update on filter change? No, count is about not-completed items regardless of filter. So it stays the same when filtering. Good.

Let me also think about the "Clear completed" button - it removes all completed items. Good.

Now let me refine the CSS for good contrast and accessibility.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #767676;
  --accent: #005a9c;
  --accent-text: #ffffff;
  --danger: #a00020;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
}

h1 {
  text-align: center;
  margin-top: 0;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#todo-form label {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
  border: 0;
}

#todo-form input {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#todo-form input:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button {
  padding: 0.6rem 1.2rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: #004a80;
}

#todo-form button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  padding: 0;
  margin: 0 0 1rem 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.5rem 0.25rem;
  border-bottom: 1px solid #ddd;
}

#todo-list li[hidden] {
  display: none;
}

#todo-list .toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex-shrink: 0;
  cursor: pointer;
}

#todo-list .text {
  flex: 1;
  color: var(--text);
}

#todo-list li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

#todo-list .delete {
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  color: var(--danger);
  background: #fff;
  border: 2px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
}

#todo-list .delete:hover {
  background: var(--danger);
  color: #fff;
}

#todo-list .delete:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#count {
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin: 1rem 0;
}

#filters button {
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button:hover {
  background: #f0f0f0;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  padding: 0.5rem 1rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #f0f0f0;
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}
```

Wait, there's a contrast concern with the border color `#767676` on white. Let me check. `#767676` is a medium gray. For border, contrast isn't as critical as text, but let me ensure text contrast is good.

Text color `#1a1a1a` on white: very high contrast. Good.

The muted color `#4a4a4a` on white: Let me check contrast. `#4a4a4a` = rgb(74, 74, 74). Relative luminance... Let me estimate. Actually, #4a4a4a has a contrast ratio against white of about 7.5:1, which passes AA. Good.

The danger color `#a00020` on white for the delete button border and text. Text `#a00020` on white: contrast ratio? rgb(160, 0, 32). Luminance is low, so contrast is high. Let me estimate: it's a dark red, contrast against white is about 5.5:1 or higher. Should pass AA for normal text. Actually, let me make it a bit darker to be safe. `#a00020` — let me compute.

Actually, for the delete button, the text is `#a00020` on white background. Let me compute the contrast ratio.

For color #a00020:
- R = 160/255 = 0.627
- G = 0
- B = 32/255 = 0.125

Linearize:
- R: (0.627 + 0.055)/1.055^2.4 = (0.682)/1.055^2.4. 1.055^2.4 ≈ e^(2.4*ln(1.055)) = e^(2.4*0.0535) = e^0.1285 ≈ 1.137. So R_lin = 0.682/1.137 ≈ 0.599... 

Hmm, let me use the standard formula. sRGB to linear:
if c <= 0.03928: c/12.92
else: ((c+0.055)/1.055)^2.4

R = 0.627: ((0.627+0.055)/1.055)^2.4 = (0.682/1.055)^2.4 = (0.6464)^2.4
ln(0.6464) = -0.4364, *2.4 = -1.047, e^-1.047 = 0.351
G = 0: 0
B = 0.125: ((0.125+0.055)/1.055)^2.4 = (0.18/1.055)^2.4 = (0.1706)^2.4
ln(0.1706) = -1.768, *2.4 = -4.243, e^-4.243 = 0.0144

Luminance L = 0.2126*R + 0.7152*G + 0.0722*B = 0.2126*0.351 + 0 + 0.0722*0.0144 = 0.0746 + 0.00104 = 0.0757

Contrast against white (L=1.0): (1.0 + 0.05)/(0.0757 + 0.05) = 1.05/0.1257 = 8.35

So #a00020 on white has contrast ~8.35:1. That passes AA. Good.

But wait, when hover, the delete button background becomes `#a00020` and text white. That's fine.

Now, the focus outline color is `var(--accent)` = #005a9c. On white background, contrast of #005a9c: 
R=0, G=90/255=0.353, B=156/255=0.612
This is a blue. Contrast against white... it's medium blue. Let me not worry too much; focus outlines are usually fine. But let me make sure the focus outline is visible. #005a9c on white has contrast maybe ~4:1. That's okay for focus indicator per WCAG 2.5.11 (thoroughfare) which needs 3:1 against adjacent colors. Actually 2.5.11 requires 3:1. Let me make the focus outline a bit darker to be safe. Actually #005a9c might be borderline. Let me use a darker blue for focus, or keep it. Hmm.

Actually, let me reconsider. The focus outline needs 3:1 contrast against adjacent colors per WCAG 2.5.11 (Focus Marker is 2.5.3, which requires the focus indicator to have contrast 3:1 against adjacent colors). #005a9c on white... let me compute.

#005a9c: R=0, G=90, B=156
R_lin: 0
G = 90/255 = 0.353: ((0.353+0.055)/1.055)^2.4 = (0.408/1.055)^2.4 = (0.3868)^2.4
ln(0.3868) = -0.950, *2.4 = -2.28, e^-2.28 = 0.102
B = 156/255 = 0.612: ((0.612+0.055)/1.055)^2.4 = (0.667/1.055)^2.4 = (0.6323)^2.4
ln(0.6323) = -0.458, *2.4 = -1.099, e^-1.099 = 0.333

L = 0.2126*0 + 0.7152*0.102 + 0.0722*0.333 = 0 + 0.073 + 0.024 = 0.097
Contrast against white = 1.05/(0.097+0.05) = 1.05/0.147 = 7.14

So #005a9c on white has contrast ~7.14:1. That's well above 3:1. Good for focus.

Now, the accent button text white on #005a9c: contrast 7.14:1. Passes AA for normal text (needs 4.5:1). Good.

The filter button active state: white text on #005a9c. Good.

Now, one concern: the border color #767676 for the input. That's fine as a border.

Let me also double check: the input border #767676. When focused, outline is #005a9c which contrasts well.

Now let me reconsider the label hiding. I used visually-hidden label. That's a common accessible pattern. The accessible name of the input comes from the label. Good. But wait, the requirement says the checkbox accessible name is the todo text, not the input. The input's accessible name comes from the label "New todo". That's fine.

Actually, let me reconsider whether to hide the label. Hiding the label visually is fine for accessibility as long as it's in the DOM and associated. But some might prefer a visible label. Let me keep it visible actually to be simpler and clearer. Hmm, but a visible label next to the input takes space. Let me just make it visible and place it before the input. Actually, let me keep the visually-hidden approach to keep the design clean, OR make it visible. 

Let me make it visible for clarity and simplicity. Actually, let me reconsider the layout. The form is a flex row with label, input, button. If label is visible, it'd be: "New todo [input] [Add]". That looks fine. Let me make it visible.

Actually, let me keep it simple and visible:

```html
<form id="todo-form">
  <label for="new-todo">New todo</label>
  <input id="new-todo" type="text" autocomplete="off" required>
  <button type="submit">Add</button>
</form>
```

And CSS:
```css
#todo-form label {
  font-weight: 600;
}
```

That's cleaner. Let me do that.

Now, let me reconsider the checkbox accessible name. I'm using aria-label. But there's a subtlety: if a checkbox has both an associated label and aria-label, aria-label wins. I'm not adding a label to the checkbox, just aria-label. Good.

Actually, wait. Let me reconsider. Is there any issue with using aria-label for the checkbox? The accessible name computation for a checkbox: if aria-label is present and non-empty, it's used. Good.

Let me also think: should I use a `<label>` wrapping the checkbox with the text? That would also give the accessible name. But then clicking the label toggles the checkbox, which is nice UX. However, the requirement specifies the exact structure: `<li>` containing a checkbox, a span.text, and a delete button. It doesn't mention a label. So I'll use aria-label on the checkbox.

Hmm, but actually, let me reconsider. If I wrap the checkbox and span in a label, the accessible name would be "checkbox text" which includes extra characters. So aria-label is cleaner. Let me use aria-label.

Now let me reconsider the render function and re-rendering. Every change calls render() which rebuilds the whole list. That's fine for a todo app.

Let me reconsider the `hidden` attribute approach for filtering. When I set `li.hidden = true`, the element is removed from the accessibility tree and not rendered. That satisfies "not visible". Good.

But there's a subtle issue: when filtering, the count should still show all non-completed items. Since updateCount counts from the todos array regardless of filter, that's fine.

Let me also handle the case where the delete button is clicked - it splices the todos array. Since I'm using index from forEach, and I splice at that index, it should be correct because I only remove one element.

Wait, there's a potential issue with using index in forEach and then splicing. If I delete item at index i, the array shifts, but since I only do one deletion and then render() rebuilds everything, it's fine.

Let me also think about the `e.target.closest('button[data-filter]')` for filter clicks. Since the filter buttons are directly in the div, e.target would be the button. But using closest is more robust. Good.

Now, let me reconsider requirement 7: "save the list to localStorage under the key "todos" as a JSON array of {"text": string, "done": boolean} in display order." Display order = the order in the todos array, which is the order they were added. Since I don't reorder, the array order is display order. Good.

Let me also make sure I save after every change: on add, on toggle, on delete, on clear-completed, on filter change. Wait, filter change doesn't change the todos array, so no need to save. But it doesn't hurt. Actually, filter change shouldn't save since it doesn't change data. Let me not save on filter change. Actually, saving on filter change is harmless but unnecessary. Let me not save on filter to keep it clean. Actually, it doesn't matter. Let me not save on filter.

Hmm, but the requirement says "after every change, save the list". Filter change isn't really a change to the list. So I won't save on filter.

Let me finalize the code.

Actually, let me reconsider one thing about the count text. Requirement 4: "0 items left", "1 item left", "2 items left". So singular "item left" for 1, plural "items left" otherwise. My updateCount handles that. Good.

Let me also double check: the count element should always be present and updated. Yes.

Now let me reconsider accessibility more carefully.

WCAG 2 A/AA requirements:
1. Language attribute on html - yes, `lang="en"`.
2. Title - yes.
3. Label inputs - yes, label for new-todo.
4. Accessible names for checkbox and delete button - yes, aria-label.
5. Focus visible - yes, focus outlines.
6. Colour contrast - yes, checked.
7. No content below contrast threshold - the muted text #4a4a4a has ~7.5:1, good.
8. Button state via aria-pressed - yes.

One thing: the filter buttons use aria-pressed which is appropriate for toggle buttons. Good.

Let me also make sure the checkbox is a proper form control. Yes, input type=checkbox.

Let me also consider: should the delete button be inside the li? Yes, requirement 3 says each li contains the checkbox, span, and delete button. Good.

Now, let me reconsider the `required` attribute on the input. If I add `required`, then empty submission won't submit via native validation. But I also handle empty in JS. The `required` attribute would prevent form submission if empty, which is fine, but then the JS check is redundant. Actually, with `required`, if the input is empty, the form won't submit (browser blocks it), so my JS won't even run. That's fine. But whitespace-only: `required` allows whitespace, so my JS trim check handles that. Let me keep `required` for progressive enhancement. Actually, wait—if I keep required, then on empty submit, the browser shows a validation message and doesn't submit. That's good UX. But let me make sure the JS still works. Yes.

Hmm, but actually there's a subtle issue. If `required` is set and the user submits empty, the browser prevents submission and focuses the input with a validation bubble. That's fine. But the requirement says "Empty or whitespace-only text adds nothing." With required, empty won't even submit. Whitespace will submit (required doesn't block whitespace), and my JS trims and checks. Good.

Let me keep `required`.

Actually, let me reconsider. There might be an issue: if `required` is set, and I rely on JS to trim, the whitespace case works. But what if someone disables JS? Then required handles empty. Fine. Let me keep it.

Let me now also think about whether I should prevent the default form submission. Yes, e.preventDefault() to avoid page reload. Good.

Let me write the final files.

Actually, let me reconsider the delete button accessible name once more. The requirement: "a `<button class="delete">` whose accessible name is "Delete " followed by the todo text (e.g. "Delete Buy milk")." 

If I set textContent = "Delete Buy milk", the accessible name is "Delete Buy milk". Good. I'll also set aria-label to be explicit. Actually, having both is redundant but harmless. Let me just use textContent and aria-label both set to the same value. Or just textContent. Let me use aria-label to guarantee exactness. Actually, textContent alone gives the accessible name. Let me use both for safety—no, let me just use textContent since it naturally produces the accessible name. Hmm, but to be safe against any browser quirk, let me set aria-label explicitly. I'll set both.

Wait, if I set both textContent and aria-label to the same string, the accessible name is aria-label (which takes precedence). Both are "Delete Buy milk". Fine.

Let me finalize.

One more consideration: the order of children in li. Requirement 3 lists checkbox, span.text, button.delete. I'll append in that order. Good.

Let me also reconsider: when an item is completed, should the text be struck through? That's a visual indicator. The requirement says the li gets class `completed`. I can add visual styling. Let me add line-through for completed items. That's good UX and doesn't violate anything.

Now, let me also think about the "items left" count when there are 0 items. "0 items left". Good.

Let me write everything out.

Actually, I realize I should double-check the focus visibility on the checkbox. Checkboxes have default focus styling in browsers, but let me add a focus style to be safe. Actually, native checkboxes usually have a focus ring. Let me add `:focus-visible` or `:focus` outline. Let me add outline for checkbox focus.

Let me also reconsider: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." So I need to be thorough. Let me make sure all interactive elements have visible focus and good contrast.

Let me finalize the CSS with focus styles for all interactive elements.

Let me write the final version.

For the checkbox focus, I'll add:
```css
#todo-list .toggle:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}
```

OK let me also reconsider the overall structure. Let me make sure the main element wraps everything.

Let me write the final HTML:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>TODO</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>TODO</h1>

    <form id="todo-form">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" autocomplete="off" required>
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count">0 items left</p>

    <div id="filters">
      <button type="button" data-filter="all" aria-pressed="true">All</button>
      <button type="button" data-filter="active" aria-pressed="false">Active</button>
      <button type="button" data-filter="completed" aria-pressed="false">Completed</button>
    </div>

    <button type="button" id="clear-completed">Clear completed</button>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

I added `type="button"` to the filter and clear-completed buttons since they're not in a form. Good practice.

Now the app.js:

```js
(function () {
  'use strict';

  var STORAGE_KEY = 'todos';

  var form = document.getElementById('todo-form');
  var input = document.getElementById('new-todo');
  var list = document.getElementById('todo-list');
  var countEl = document.getElementById('count');
  var filters = document.getElementById('filters');
  var clearCompletedBtn = document.getElementById('clear-completed');

  var todos = [];
  var currentFilter = 'all';

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        var parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          todos = parsed
            .filter(function (t) {
              return t && typeof t.text === 'string' && t.text.length > 0;
            })
            .map(function (t) {
              return { text: t.text, done: Boolean(t.done) };
            });
        }
      }
    } catch (e) {
      todos = [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* ignore storage errors */
    }
  }

  function updateCount() {
    var left = 0;
    for (var i = 0; i < todos.length; i++) {
      if (!todos[i].done) left++;
    }
    countEl.textContent = left === 1 ? '1 item left' : left + ' items left';
  }

  function updateFilters() {
    var buttons = filters.querySelectorAll('button[data-filter]');
    for (var i = 0; i < buttons.length; i++) {
      var isActive = buttons[i].getAttribute('data-filter') === currentFilter;
      buttons[i].setAttribute('aria-pressed', isActive ? 'true' : 'false');
    }
  }

  function render() {
    list.innerHTML = '';

    for (var i = 0; i < todos.length; i++) {
      var todo = todos[i];

      var li = document.createElement('li');
      if (todo.done) {
        li.classList.add('completed');
      }

      var visible = true;
      if (currentFilter === 'active') {
        visible = !todo.done;
      } else if (currentFilter === 'completed') {
        visible = todo.done;
      }
      li.hidden = !visible;

      var checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.className = 'toggle';
      checkbox.checked = todo.done;
      checkbox.setAttribute('aria-label', todo.text);
      checkbox.addEventListener('change', function () {
        todos[i].done = checkbox.checked;
        save();
        render();
      });

      var span = document.createElement('span');
      span.className = 'text';
      span.textContent = todo.text;

      var deleteBtn = document.createElement('button');
      deleteBtn.className = 'delete';
      deleteBtn.setAttribute('type', 'button');
      deleteBtn.textContent = 'Delete ' + todo.text;
      deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);
      deleteBtn.addEventListener('click', function () {
        todos.splice(i, 1);
        save();
        render();
      });

      li.appendChild(checkbox);
      li.appendChild(span);

Time is up. Stop thinking and write the final answer now.