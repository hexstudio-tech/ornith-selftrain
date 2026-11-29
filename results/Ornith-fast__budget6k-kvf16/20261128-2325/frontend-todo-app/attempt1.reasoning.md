Let me build a complete todo-list app with plain HTML, CSS, and JavaScript. Let me carefully go through all the requirements.

Requirements:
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

Let me plan the structure.

index.html:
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

Wait, the checkbox accessible name should be exactly the todo text. For a checkbox input, the accessible name is derived from the associated label or the `aria-label` or `aria-labelledby`. Since the checkbox is inside an `<li>` and there's a `<span class="text">` with the text, I need to make sure the checkbox's accessible name is exactly the todo text.

If I use a `<label>` wrapping the checkbox and span, the accessible name would be the concatenation of both, which might not be exactly the todo text (though it might be, since the text is the same). Actually, if the label contains both the checkbox and the span with the same text, the accessible name would be "Buy milk Buy milk" which is wrong.

So I should use `aria-label` on the checkbox to set its accessible name to exactly the todo text. Or I could use `aria-labelledby` pointing to the span. But `aria-labelledby` would reference the span's text, giving exactly the todo text. That's cleaner.

Actually, let me think. The requirement says: "a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text". 

Using `aria-labelledby` pointing to the span would make the accessible name equal to the span's text content, which is the todo text. That works. But there's a subtlety: if the checkbox is inside a label that also contains the span, the label association might interfere. Let me avoid wrapping in a label.

Actually, let me just use `aria-label` on the checkbox. That's the simplest and most reliable way to set the accessible name to exactly the todo text.

Wait, but there could be an issue: if the checkbox has `aria-label`, and is not associated with a label, that's fine. The accessible name comes from aria-label.

Let me use `aria-label` = todo text on the checkbox.

For the delete button: "a `<button class="delete">` whose accessible name is "Delete " followed by the todo text (e.g. "Delete Buy milk")." 

If I put text inside the button like `<button class="delete">✕</button>`, the accessible name would be "✕" which is not good. I should either use visually-hidden text or aria-label. Using aria-label = "Delete " + text is cleanest. But I also want a visual indicator. I can use aria-label and put a hidden text or an icon.

Let me use aria-label for both. For the delete button, I'll put a visually-hidden span with the text "Delete " + todo text, plus maybe a visible "×" icon. Actually, to be safe with accessibility, let me use aria-label on the button.

Hmm, but actually for the delete button, I want it to have a proper accessible name. Let me use aria-label="Delete " + text. And visually show a "×" or "delete" text.

Let me think about the design. I'll show "×" as the delete icon visually, but set aria-label to the full name.

Actually, let me reconsider. For a cleaner approach, I could put the text inside the button but hide it visually. But aria-label is simpler and reliable.

Let me use aria-label for both checkbox and delete button.

Now for accessibility, checkboxes need accessible names. Using aria-label is fine.

Let me also think about the filter buttons using aria-pressed. That's a proper use of button with aria-pressed for a toggle-like state. Good.

Now let me think about the JS logic.

State: array of `{text, done}`.

Functions:
- `loadTodos()`: read from localStorage, parse, return array. Handle errors.
- `saveTodos()`: write to localStorage.
- `render()`: rebuild the list from state, apply filter, update count, update filter aria-pressed.
- `addTodo(text)`, `toggleTodo(id)`, `deleteTodo(id)`, `clearCompleted()`, `setFilter(filter)`.

I'll assign each todo an id to track them. But the persistence format is `{"text": string, "done": boolean}` — no id. That's fine; I can use an internal id for DOM tracking but not persist it. Actually, since I rebuild the whole list on every change, I don't strictly need ids. But it's cleaner to keep them. Let me use a simple counter or timestamp-based id. Actually, rebuilding the whole list each time means I don't need to preserve ids. But to keep it simple and robust, I'll rebuild the entire `<ul>` from state on every change. That satisfies "in display order" and all the requirements.

Wait, but rebuilding the entire list each time is fine for correctness. Let me do that. It's the simplest approach and avoids stale event listeners.

Let me write render():

```js
function render() {
  const list = document.getElementById('todo-list');
  list.innerHTML = '';
  const filter = currentFilter;
  todos.forEach((todo, index) => {
    const matches =
      filter === 'all' ? true :
      filter === 'active' ? !todo.done :
      todo.done;
    if (!matches) return;
    const li = document.createElement('li');
    if (todo.done) li.classList.add('completed');
    li.dataset.index = index;

    const checkbox = document.createElement('input');
    checkbox.type = 'checkbox';
    checkbox.className = 'toggle';
    checkbox.checked = todo.done;
    checkbox.setAttribute('aria-label', todo.text);
    checkbox.addEventListener('change', () => {
      todos[index].done = checkbox.checked;
      saveTodos();
      render();
    });

    const span = document.createElement('span');
    span.className = 'text';
    span.textContent = todo.text;

    const deleteBtn = document.createElement('button');
    deleteBtn.type = 'button';
    deleteBtn.className = 'delete';
    deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);
    deleteBtn.textContent = '×'; // or visually hidden text
    deleteBtn.addEventListener('click', () => {
      todos.splice(index, 1);
      saveTodos();
      render();
    });

    li.append(checkbox, span, deleteBtn);
    list.append(li);
  });

  // count
  const leftCount = todos.filter(t => !t.done).length;
  const countEl = document.getElementById('count');
  countEl.textContent = leftCount === 1 ? '1 item left' : leftCount + ' items left';

  // filters
  document.querySelectorAll('#filters button').forEach(btn => {
    btn.setAttribute('aria-pressed', btn.dataset.filter === currentFilter ? 'true' : 'false');
  });
}
```

Wait, the count text: "0 items left", "1 item left", "2 items left". So singular "item left" when count is 1, plural "items left" otherwise. Good.

For the delete button text '×', I want the accessible name to be "Delete " + text. Using aria-label handles that. But the visible text '×' is fine. However, some might argue a lone "×" isn't descriptive visually, but the accessible name is what matters for the requirement. Let me keep '×' as a visual but ensure aria-label is set.

Actually, wait. There's a subtle accessibility concern: if a button has visible text '×' AND aria-label, the aria-label overrides the visible text for the accessible name. That's fine and what we want.

Hmm, but for better UX, maybe I should show "Delete" text too. But the requirement just needs accessible name "Delete " + text. Let me keep it simple with '×' visible and aria-label.

Actually, let me reconsider — to be safe and clear, I could add a visually-hidden span. But aria-label alone is sufficient and clean. Let me go with aria-label.

Now the form submit:

```js
const form = document.getElementById('todo-form');
const input = document.getElementById('new-todo');
form.addEventListener('submit', (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  todos.push({ text, done: false });
  input.value = '';
  saveTodos();
  render();
});
```

Filters:

```js
const filters = document.getElementById('filters');
filters.addEventListener('click', (e) => {
  const btn = e.target.closest('button[data-filter]');
  if (!btn) return;
  currentFilter = btn.dataset.filter;
  render();
});
```

Clear completed:

```js
document.getElementById('clear-completed').addEventListener('click', () => {
  todos = todos.filter(t => !t.done);
  saveTodos();
  render();
});
```

Load:

```js
function loadTodos() {
  try {
    const raw = localStorage.getItem('todos');
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(t => t && typeof t.text === 'string');
  } catch (e) {
    return [];
  }
}
```

Save:

```js
function saveTodos() {
  localStorage.setItem('todos', JSON.stringify(todos));
}
```

Init:
```js
let todos = loadTodos();
let currentFilter = 'all';
render();
```

Now, one concern: when we rebuild the entire list on every change, the input focus is lost. But since we clear the input on submit, that's fine. Actually, after submit we clear input and re-render, which removes focus from input — that's acceptable since the input is empty.

But wait, there's a subtle issue: re-rendering the whole list on every toggle/delete means the checkbox loses focus. That's okay for accessibility but let me make sure it doesn't cause problems. It's fine.

Now let me reconsider the accessible name for the checkbox. Using aria-label = todo.text. But what if todo.text contains special characters? aria-label handles it as a string, so it's fine.

Let me also double check: "whose accessible name is exactly the todo text". If the checkbox is inside an `<li>` that also contains a `<span class="text">` with the same text, and the checkbox has aria-label, then the accessible name is the aria-label value = todo text. Good, no concatenation issue because aria-label takes precedence and there's no label association.

But wait — is the checkbox inside a `<label>`? No, I'm not wrapping it in a label. So no label association. Good. The accessible name comes solely from aria-label. 

Actually, let me reconsider whether to use aria-labelledby pointing to the span. That would make accessible name = span text = todo text. Both work. aria-label is simpler. I'll use aria-label.

Hmm, but there's a consideration: for the checkbox, having aria-label means it's not associated with a visible label, which is fine for checkboxes since the visual is the checkbox itself + the text next to it. Screen readers will announce "Buy milk, checkbox, checked/unchecked". That's good.

Now, CSS. Let me design a clean, accessible theme with good contrast.

WCAG 2 AA requires:
- Text contrast ≥ 4.5:1 (normal text), ≥ 3:1 for large text (≥18pt or 14pt bold).
- Focus indicators visible.
- Color not the only indicator (use more than color for done state — I'll use the checkbox and strikethrough).

Let me pick colors:
- Background: #f5f5f5 or white.
- Container: white with border/shadow.
- Text: #222 (dark gray) on white — contrast is high.
- Accent: a dark blue or teal for buttons.

Let me use:
- Body background: #e9eef2 (light).
- Main background: #ffffff.
- Text color: #1a1a1a (very dark) for high contrast.
- Buttons: background #2b6cb0 (blue), text white — need contrast check. #2b6cb0 on white text: luminance of #2b6cb0... Let me compute. Actually, white text (#fff) on #2b6cb0. Contrast ratio: white is 1.0 relative luminance. #2b6cb0: R=43, G=108, B=176. 
  - R: 43/255 = 0.1686 -> ((0.1686+0.055)/1.055)^2.4 = (0.2118/1.055)^2.4 = (0.2008)^2.4. Let me compute: ln(0.2008) = -1.606, *2.4 = -3.854, exp = 0.0212.
  - G: 108/255 = 0.4235 -> ((0.4235+0.055)/1.055)^2.4 = (0.4785/1.055)^2.4 = (0.4536)^2.4. ln(0.4536)=-0.7906*2.4=-1.897, exp=0.150.
  - B: 176/255=0.6902 -> ((0.6902+0.055)/1.055)^2.4=(0.7452/1.055)^2.4=(0.7064)^2.4. ln(0.7064)=-0.3475*2.4=-0.834, exp=0.434.
  - L = 0.2126*0.0212 + 0.7152*0.150 + 0.0722*0.434 = 0.0045 + 0.1073 + 0.0313 = 0.1431.
  - Contrast with white (1.0): (1.0 + 0.05)/(0.1431 + 0.05) = 1.05/0.1931 = 5.44. That's ≥ 4.5. Good. White text on #2b6cb0 passes AA.

- Hover state: darker blue #2c5282.
- Completed text: add strikethrough and maybe gray it out. But if I gray out text, need to keep contrast ≥ 4.5:1. Let me use #666 on white for completed text? #666 = 102. 
  - L: 102/255 = 0.4 -> ((0.4+0.055)/1.055)^2.4 = (0.455/1.055)^2.4 = (0.4313)^2.4. ln(0.4313)=-0.841*2.4=-2.018, exp=0.133.
  - Contrast white(1.0): 1.05/(0.133+0.05)=1.05/0.183=5.74. Good, #666 passes.
  
  Actually, let me use a slightly darker gray for completed to be safe, like #595959. But #666 is fine.

- Border color: #cbd5e0 or #d1d5db.
- Input border: #a0aec0, focus with outline.

Focus indicator: add `outline: 2px solid #2b6cb0; outline-offset: 2px;` on focus. That's accessible.

Let me also make sure the checkbox is large enough and visible.

Let me also consider: the "items left" count and the filter buttons.

Let me write the CSS:

```css
*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 24px 16px;
  background: #e9eef3;
  color: #1a1a1a;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: #ffffff;
  border: 1px solid #cbd5e0;
  border-radius: 10px;
  padding: 24px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.08);
}

h1 {
  margin: 0 0 16px;
  font-size: 1.9rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: #1a1a1a;
}

#todo-form {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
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

#new-todo {
  flex: 1;
  padding: 10px 12px;
  font-size: 1rem;
  color: #1a1a1a;
  background: #fff;
  border: 1px solid #a0aec0;
  border-radius: 6px;
}

#new-todo:focus {
  outline: 2px solid #2b6cb0;
  outline-offset: 1px;
}

button {
  font: inherit;
  cursor: pointer;
}

#todo-form button,
#clear-completed {
  padding: 10px 16px;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: #2b6cb0;
  border: 1px solid #2b6cb0;
  border-radius: 6px;
}

#todo-form button:hover,
#clear-completed:hover {
  background: #2c5282;
  border-color: #2c5282;
}

#todo-form button:focus,
#clear-completed:focus {
  outline: 2px solid #1a202c;
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
  border-top: 1px solid #cbd5e0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 4px;
  border-bottom: 1px solid #edf2f7;
}

.toggle {
  width: 20px;
  height: 20px;
  flex: none;
  cursor: pointer;
}

.toggle:focus {
  outline: 2px solid #1a202c;
  outline-offset: 2px;
}

.text {
  flex: 1;
  color: #1a1a1a;
}

li.completed .text {
  color: #5a5a5a;
  text-decoration: line-through;
}

.delete {
  padding: 6px 10px;
  font-size: 0.9rem;
  font-weight: 600;
  color: #ffffff;
  background: #c53030;
  border: 1px solid #c53030;
  border-radius: 6px;
}

.delete:hover {
  background: #9b2c2c;
  border-color: #9b2c2c;
}

.delete:focus {
  outline: 2px solid #1a202c;
  outline-offset: 2px;
}

/* visually hidden helper */
.sr-only {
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

#count {
  margin: 0 0 16px;
  font-size: 0.95rem;
  color: #2d3748;
}

#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 12px;
}

#filters button {
  padding: 8px 14px;
  font-size: 0.95rem;
  font-weight: 600;
  color: #1a202c;
  background: #edf2f7;
  border: 1px solid #cbd5e0;
  border-radius: 6px;
}

#filters button:hover {
  background: #e2e8f0;
}

#filters button:focus {
  outline: 2px solid #1a202c;
  outline-offset: 2px;
}

#filters button[aria-pressed="true"] {
  color: #ffffff;
  background: #2b6cb0;
  border-color: #2b6cb0;
}
```

Wait, for the filter button with aria-pressed="true", the text is white on blue (#2b6cb0). Contrast 5.44 as computed. Good.

For the filter buttons default (dark text #1a202c on light background #edf2f7): #1a202c is very dark, high contrast. Good.

Now, the delete button uses '×' as visible text with aria-label. Let me reconsider — the requirement says the accessible name must be exactly "Delete " + text. With aria-label set, that's satisfied. The visible '×' is fine. But let me double-check: does having both visible content '×' and aria-label cause the accessible name to be aria-label? Yes, aria-label overrides the visible text for the accessible name computation. So accessible name = "Delete Buy milk". Good.

Hmm, but wait — is it better to just put the text in the button and hide it? Let me think about what's cleanest. Actually, having a visually-hidden text inside the button plus the icon could be nice for visual clarity. But aria-label is sufficient. Let me keep '×' with aria-label.

Actually, I realize there might be an

Time is up. Stop thinking and write the final answer now.