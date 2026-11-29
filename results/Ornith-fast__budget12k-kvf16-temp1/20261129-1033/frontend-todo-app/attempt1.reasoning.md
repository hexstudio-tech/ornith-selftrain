Let me build a complete todo-list app using plain HTML, CSS, and JavaScript. I need to edit `index.html`, `style.css`, and `app.js`.

Let me carefully go through all the requirements:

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

Let me think about the structure of the HTML.

I'll keep the basic structure and add the required elements.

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
      <input id="new-todo" type="text" autocomplete="off">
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

Now for the JavaScript. Let me think about the data model and rendering.

I'll maintain an array of todos in memory, each with `text` and `done`. I'll have a `render()` function that rebuilds the list from the data and applies the filter. Then I'll persist after every change.

Actually, let me think carefully about accessibility of the checkboxes and delete buttons.

The checkbox accessible name must be exactly the todo text. Since I'll use `<label>` association... Actually, the requirement says the checkbox's accessible name is exactly the todo text. I can either wrap the checkbox, use a `for`/`id`, or set the accessible name directly. 

The cleanest approach: give the checkbox an `aria-label` equal to the todo text. That ensures the accessible name is exactly the text regardless of surrounding content. But `aria-label` might conflict with `aria-labelledby`. Using `aria-label` is fine here.

Actually, wait. If I put a `<span class="text">` inside the `<li>` and associate it with the checkbox via `<label for="checkbox-id">`, the accessible name would include the span content. But the accessible name computation for a label includes all text. If the checkbox is the label's `for` target, the label content becomes the accessible name. But if I wrap or structure it, the span text is part of the label.

Hmm, let me be careful. The accessible name of the checkbox should be "exactly the todo text". If I do:

```html
<li>
  <input type="checkbox" class="toggle" id="todo-1" aria-label="Buy milk">
  <span class="text">Buy milk</span>
  <button class="delete">Delete Buy milk</button>
</li>
```

The checkbox's accessible name would be "Buy milk" from the `aria-label`. Good.

But wait, if I also want clicking on the text to toggle the checkbox, I might use a label. But then the accessible name might include extra text. Let me avoid that complexity and just use `aria-label` for the accessible name, and handle clicks with JS if needed. Actually, to make the text clickable, I could use a label wrapping both, but that would make the accessible name include the label text plus... Actually if a checkbox has an associated label, the accessible name is the label's text. If the label contains the checkbox itself plus span text, it gets complicated (the checkbox content is excluded, but the span text is included). Let me just use `aria-label` and add a click handler on the text/label.

Actually, let me keep it simpler and robust:
- Use `aria-label` on the checkbox = todo text.
- Use `aria-label` on the delete button = "Delete " + todo text.
- Make the text span clickable by wrapping it in a `<label>` for better UX, but I need to be careful that this doesn't break the accessible name.

Hmm, let me reconsider. If I do:

```html
<li>
  <label>
    <input type="checkbox" class="toggle">
    <span class="text">Buy milk</span>
  </label>
  <button class="delete">Delete Buy milk</button>
</li>
```

The checkbox's accessible name would be computed from its label content. When a checkbox is inside a label, the label's text content (excluding the control itself) becomes the accessible name. So the accessible name would be "Buy milk" (the span text). That matches "exactly the todo text". 

But there's a subtlety: if the text has trailing/leading content or if the checkbox itself is empty (which it is), then it's fine. Let me verify: accessible name computation for a label-associated control: it uses the label's content text. The control itself (the input) is removed from the label's text. So we get "Buy milk". Good.

But to be safe and explicit, I'll use `aria-label` on the checkbox. That's the most deterministic. Actually, let me use a combination approach. Let me use `aria-label` for determinism, and still allow text to be clickable via a label. Wait, if I use both a label association AND aria-label, aria-label takes precedence. So it's fine.

Actually, let me just use `aria-label` on the checkbox and add a `click` event listener on the label/text. Or simpler: use the label wrapping approach but ALSO verify the accessible name. Let me think about which is more robust.

The test likely checks the accessible name via something like `element.name` (like axe-core does) or via a computed accessible name. Using `aria-label` is the most explicit and guaranteed. Let me use that.

For the delete button, `aria-label="Delete " + text`. Good.

Now let me think about the count. `<p id="count">` shows number of NOT completed items. Format: "0 items left", "1 item left", "2 items left". Singular/plural handling.

Filters: buttons with `data-filter`. One has `aria-pressed="true"`. Clicking a filter sets the current filter. Items not matching are hidden.

I'll set hidden items via CSS class `.hidden` or set `hidden` attribute or `display:none`. Using a class like `hidden` toggled on `<li>` is clean. Or I can set `aria-hidden` / `hidden` attribute. Let me use a class approach where I toggle a `.hidden` class.

Wait, "Items not matching the current filter are not visible." Setting `display: none` via a class works. Let me add a CSS rule for `.hidden { display: none; }` and toggle that class on `<li>`.

Actually, I could also use the `hidden` DOM attribute. But toggling a class gives more control. Let me use a class.

Clear completed: removes all completed items.

Persistence: after every change, save to localStorage key "todos" as JSON array of {text, done} in display order.

Let me think about "display order". This means the order they appear. If I keep the todos array in insertion order and only remove/filter, the display order is just the array order (filtering doesn't reorder). So saving the array as-is in order is "display order". Good. I don't need to worry about reordering.

Actually, wait — "in display order" might be relevant if there were drag-and-drop reordering, but we don't have that. So just saving the array in its natural order works.

On page load, restore from localStorage.

Let me write the JavaScript:

```js
(function () {
  'use strict';

  const STORAGE_KEY = 'todos';

  const form = document.getElementById('todo-form');
  const input = document.getElementById('new-todo');
  const list = document.getElementById('todo-list');
  const countEl = document.getElementById('count');
  const filtersEl = document.getElementById('filters');
  const clearCompletedBtn = document.getElementById('clear-completed');

  let todos = load();
  let currentFilter = 'all';

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (item) {
          return item && typeof item.text === 'string';
        })
        .map(function (item) {
          return { text: item.text, done: !!item.done };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* ignore */
    }
  }

  function escapeHtml(text) {
    return text
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function addItem(text) {
    todos.push({ text: text, done: false });
    save();
    render();
  }

  function toggleTodo(index, done) {
    todos[index].done = !!done;
    save();
    render();
  }

  function deleteTodo(index) {
    todos.splice(index, 1);
    save();
    render();
  }

  function clearCompleted() {
    todos = todos.filter(function (t) { return !t.done; });
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
  }

  function render() {
    list.textContent = '';

    todos.forEach(function (todo, index) {
      const li = document.createElement('li');
      li.dataset.index = String(index);

      if (currentFilter === 'active' && todo.done) {
        li.classList.add('hidden');
      }
      if (currentFilter === 'completed' && !todo.done) {
        li.classList.add('hidden');
      }

      const checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.className = 'toggle';
      checkbox.checked = todo.done;
      checkbox.setAttribute('aria-label', todo.text);

      const textSpan = document.createElement('span');
      textSpan.className = 'text';
      textSpan.textContent = todo.text;

      const deleteBtn = document.createElement('button');
      deleteBtn.type = 'button';
      deleteBtn.className = 'delete';
      deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);
      deleteBtn.textContent = 'Delete ' + todo.text;

      checkbox.addEventListener('change', function () {
        toggleTodo(index, checkbox.checked);
      });

      deleteBtn.addEventListener('click', function () {
        deleteTodo(index);
      });

      li.append(checkbox, textSpan, deleteBtn);
      list.append(li);
    });

    const activeCount = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = activeCount === 1 ? '1 item left' : activeCount + ' items left';

    updateFilters();
  }

  function updateFilters() {
    const buttons = filtersEl.querySelectorAll('button[data-filter]');
    buttons.forEach(function (btn) {
      const isCurrent = btn.dataset.filter === currentFilter;
      btn.setAttribute('aria-pressed', isCurrent ? 'true' : 'false');
    });
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();
    const text = input.value.trim();
    if (text === '') return;
    addItem(text);
    input.value = '';
    input.focus();
  });

  filtersEl.addEventListener('click', function (event) {
    const btn = event.target.closest('button[data-filter]');
    if (!btn) return;
    setFilter(btn.dataset.filter);
  });

  clearCompletedBtn.addEventListener('click', clearCompleted);

  render();
})();
```

Wait, there's an issue with the checkbox `aria-label`. If `todo.text` is empty... but we never add empty todos, so it's fine. But the accessible name must be "exactly the todo text". If text has special chars, `aria-label` will contain them literally. That's fine.

However, there's a subtle issue: when I set both `aria-label` and have the checkbox inside nothing else, the accessible name is exactly the aria-label. Good.

But wait — what about the requirement that clicking text toggles? Not required. Let me keep it simple without making text a label. Actually, let me reconsider — should the text be clickable? The requirement doesn't say so. I'll skip that to keep accessible names clean. Actually, making it clickable via a label would make the checkbox accessible name include the label text. Let me not do that. Keep checkbox with aria-label and separate text span.

Hmm, but there's a concern: the requirement says "a checkbox whose accessible name is exactly the todo text". With `aria-label`, the accessible name is exactly the text. Good. But if the text is very long, aria-label is still fine.

Actually, let me reconsider whether to use aria-label or implicit label association. The most robust and standard way for a checkbox is to wrap it or use label for. But the test might specifically check that the accessible name equals the text. aria-label guarantees this. Let me go with aria-label.

One concern: some accessibility checkers might warn about aria-label if there's also content, but there's no content in the input, so no conflict.

Now, about color contrast for WCAG. Let me pick colors with good contrast.

Let me design a clean, high-contrast theme. I'll use a dark text on light background, and distinct colors for buttons with sufficient contrast.

Let me pick:
- Background: #f5f5f5 or white
- Container: white with a border/shadow
- Text: #222 (very dark, good contrast)
- Primary button: #0a0a0a background with white text? Or a blue with dark text. Let me use a deep blue #1a1a1a... Let me think about contrast.

For WCAG AA, normal text needs 4.5:1 contrast ratio. Large text needs 3:1.

Let me use:
- Body background: #e9ecef (light gray)
- main background: #ffffff
- text color: #1a1a1a (contrast on white: very high, ~16:1) ✓
- button background (primary, Add button): #2b6cb0 (blue) with white text. White text on #2b6cb0: contrast? #2b6cb0 is rgb(43,108,176). Let me compute contrast. Relative luminance of (43,108,176):
  - R: 43/255 = 0.1686 -> sRGB to linear: ((0.1686+0.055)/1.055)^2.4 = (0.2236/1.055)^2.4 = (0.2119)^2.4. Let me approximate. Actually this is getting complicated. Let me just pick safe colors.

Let me use darker, safer colors:
- Primary button: #005a9c or #1565c0? Let me use #0a4d8c... 

Actually, let me just use black for the main buttons (#111) with white text — guaranteed high contrast. And use a lighter gray for secondary buttons.

Let me design:
- `#todo-form button` (Add): background #111, color #fff, border #111.
- Filter buttons: default background #fff, color #111, border #999. Active with aria-pressed true: background #111, color #fff.
- Clear completed: background transparent, color #111, border #999. Or a muted red? Let me use #111 to be safe, or a dark color. Actually "Clear completed" — let me make it a distinct but safe color. I'll use color #111 with border.

Hmm, but let me make the delete button visible. Delete buttons: I'll give them a color that's dark enough. Let me use #111 or dark red #7a1f1f? Dark red on white: #7a1f1f is rgb(122,31,31). That might be too light for 4.5:1. Let me use a darker red like #5b1a1a or just keep delete buttons dark gray/black.

Actually, for simplicity and guaranteed contrast, let me use dark colors.

Let me reconsider the whole palette to make it look nice but pass contrast:
- Body bg: #f4f5f7
- main: white, max-width 500px, padding, border-radius, subtle border
- h1: color #111
- input: border #888, color #111, padding
- label: color #111
- Add button: bg #111, color #fff
- li: border-bottom #ddd, padding
- checkbox: default (browser)
- text span: color #111, completed gets line-through and color #777? #777 on white is contrast ~4.0:1 which fails 4.5:1 for normal text. But for completed items, is there a requirement? No. But WCAG says all text must meet contrast. So I shouldn't use #777 for the text even when completed. Let me keep text #111 always, and for completed just add line-through (still #111). Actually line-through on #111 text is fine for contrast. But the strikethrough might reduce readability slightly but contrast is fine.

Hmm, but many todo apps fade completed items. To be safe with contrast, I'll keep the text dark and use opacity or line-through only. Let me use line-through and maybe a slightly dimmed but still-contrasting color like #555? #555 on white: contrast ~7:1, passes. Actually #555 rgb(85,85,85) relative luminance ~0.096, white is 1.0, contrast = (1.0+0.05)/(0.096+0.05) = 1.05/0.146 = 7.19:1. Passes AA. So I could use #555 for completed text. But let me keep it simple and just use line-through without changing color, OR use #555. Let me use line-through and keep #111 to be safe and clear. Actually, let me make completed text #666? rgb(102,102,102): luminance ~0.155, contrast = 1.05/0.205 = 5.1:1, passes. Hmm, but combined with strikethrough it might look faint. Let me just use line-through and keep color #111 (or #333). 

Let me keep completed text as a slightly dimmed #333 which still passes and looks "completed". Actually, line-through with #333 is good. Let me do `.completed .text { text-decoration: line-through; color: #555; }` — wait #555 gives 7:1, good. But strikethrough + #555 is fine.

Hmm, actually let me reconsider. The requirement #4 and the completed class. Let me not overthink. I'll make completed items show line-through and a dimmed but accessible color.

- Filter buttons: Let me make them look like buttons with border. Active state (aria-pressed=true): filled dark.

Let me define contrast-safe:
- Default filter button: bg #fff, color #111, border #888. #111 on #fff = high contrast. Border #888 is fine (it's a border, not text). Actually for the button to be perceivable, the border contrast matters for shape but text is what matters for WCAG text contrast. #111 text on white passes.
- Active filter button: bg #111, color #fff. Good.

- Clear completed button: color #111, bg transparent or #fff, border #888. #111 text passes.

- Delete button: color #111, bg transparent or #fff, border #888. Text #111 passes.

Wait, but if delete and clear-completed both look the same, that's fine functionally. Let me differentiate slightly but keep contrast.

Let me also make sure the input has a focus outline for keyboard accessibility.

Let me also add `:focus-visible` styles.

Now, about the checkbox accessible name. Let me double check: the test says "whose accessible name is exactly the todo text". With aria-label, good.

But actually, there's a subtle issue. When the todo text is something like "Buy milk", aria-label="Buy milk". Accessible name = "Buy milk". Good.

Let me also think: should the checkbox have the text as its label for the click-to-toggle UX? Not required, so skip.

Let me reconsider requirement 3 more carefully: "a checkbox whose accessible name is exactly the todo text". And "a span.text with the todo text". And "a button.delete whose accessible name is 'Delete ' followed by the todo text". So the text is shown as a span, and the checkbox name is set via aria-label. Good.

Now let me also consider: the visible text of the delete button. The requirement says its accessible name is "Delete " + text. It doesn't say the visible text, but it's natural to make visible text = "Delete " + text. I'll do that. Same for the button.

Let me also reconsider: For the delete button, should I set visible text "Delete Buy milk"? That would be redundant with aria-label but fine. Actually, having both visible text and aria-label — aria-label overrides visible text for the accessible name. So accessible name = "Delete Buy milk". Visible text = "Delete Buy milk". Consistent. Good.

Wait, if a button has both visible text and aria-label, the accessible name is the aria-label value. So it's "Delete Buy milk". Good.

Now let me finalize CSS. Let me write a clean stylesheet.

```css
:root {
  --bg: #eef0f3;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --border: #9aa0a6;
  --accent: #111111;
  --accent-text: #ffffff;
  --hover: #333333;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 24px 16px;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 0 auto;
  background: var(--card);
  padding: 24px;
  border-radius: 10px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12), 0 1px 2px rgba(0, 0, 0, 0.24);
}

h1 {
  margin: 0 0 16px;
  font-size: 1.75rem;
  text-align: center;
}

#todo-form {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
  align-items: flex-end;
}

#todo-form label {
  display: flex;
  flex-direction: column;
  font-weight: 600;
  margin-right: -8px;
}

#new-todo {
  flex: 1;
  padding: 10px 12px;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus {
  outline: 3px solid #1a4971;
  outline-offset: 1px;
}

#todo-form button {
  padding: 10px 20px;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: var(--hover);
  border-color: var(--hover);
}

#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
  border-top: 2px solid var(--border);
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 4px;
  border-bottom: 1px solid #e0e2e5;
}

#todo-list .text {
  flex: 1;
  color: var(--text);
}

#todo-list li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

#todo-list .toggle {
  width: 20px;
  height: 20px;
  flex: 0 0 auto;
  cursor: pointer;
}

#todo-list .delete {
  flex: 0 0 auto;
  padding: 6px 10px;
  font-size: 0.9rem;
  color: var(--accent);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#todo-list .delete:hover {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}

#count {
  margin: 16px 0;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

#filters button,
#clear-completed {
  padding: 8px 14px;
  font-size: 0.95rem;
  color: var(--accent);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button:hover,
#clear-completed:hover {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
  font-weight: 600;
}

#clear-completed {
  margin-top: 0;
}

.hidden {
  display: none !important;
}

:focus-visible {
  outline: 3px solid #1a4971;
  outline-offset: 2px;
}
```

Wait, there's an issue: `.hidden` class toggled on `<li>`. But I put `display: flex` on `#todo-list li`. The `.hidden { display: none !important; }` overrides it. Good.

But wait, the `.hidden` class is on the `<li>`, and I set it in JS. Let me make sure the class name matches. Yes, I add `li.classList.add('hidden')`. Good.

Let me reconsider the focus-visible and focus styles. The `:focus-visible` global rule might affect everything. That's fine, it's a good practice. But I also have specific `#new-todo:focus`. Let me keep both but ensure they don't conflict. Actually, `:focus-visible` applies to the input when focused via keyboard. The specific `#new-todo:focus` applies to all focus. Let me just use `:focus-visible` globally and remove the specific one, or keep the specific one for the input. Let me keep it clean: use global `:focus-visible` and also a general `:focus`.

Actually, let me simplify and use a global focus style:

```css
:focus-visible {
  outline: 3px solid #1a4971;
  outline-offset: 2px;
}
```

And remove the specific `#new-todo:focus`. But checkbox focus might need it too. The global handles all. Good.

Now, `#1a4971` is a blue for focus outline. Contrast of this blue on white card: rgb(26,73,113). Luminance? It's fairly dark, so contrast on white is high enough for a 3px outline (focus indicator needs 1.5:1 contrast against adjacent colors per WCAG 2.4.11). On white it's fine. On the input background white, fine.

Let me double check the focus outline color contrast against adjacent. For the input, adjacent is white card, blue outline ~ contrast high. Good.

Now let me reconsider: I have `#todo-form label` with `margin-right: -8px` to overlap with the input's left padding area. That might look a bit off. Let me simplify the form layout. Let me just use flex with label, input, button.

Actually the label is visually above "New todo"? No, I set label display flex column which would put label above. Let me reconsider the form structure. Requirement 1 just needs a label with for="new-todo". Let me keep the label visible but positioned nicely. Let me use a simpler layout:

```
[New todo]  [input____________] [Add]
```

I'll make the label sit to the left or visually hidden? The requirement doesn't say the label must be visually hidden, just that it exists and is associated. Let me make it a visible label "New todo" placed above or to the side.

Let me do a layout where label is inline before the input:

```html
<form id="todo-form">
  <label for="new-todo">New todo</label>
  <input id="new-todo" type="text">
  <button type="submit">Add</button>
</form>
```

CSS:
```css
#todo-form {
  display: flex;
  align-items: stretch;
  gap: 8px;
  margin-bottom: 16px;
}
#todo-form label {
  align-self: center;
  font-weight: 600;
  padding-right: 4px;
}
#new-todo {
  flex: 1;
  ...
}
```

That puts "New todo" label then input then button on one row. Good.

Let me refine. Actually, let me make the label have the same visual weight and just place it. Good.

Now let me reconsider requirement 8 and the contrast of `#count` text (muted #555). #555 on white = 7:1, passes AA for normal text. Good. But `#count` is a `<p>` with small-ish text. 0.95rem is about 15.2px, which is below 18.66px (14pt) normal size, so needs 4.5:1. #555 gives 7:1. Good.

The filter and delete buttons: text #111 on white = high contrast. Good.

Let me reconsider the `.delete` button hover changing to accent with white text — fine.

Now, one more consideration: the requirement says filter buttons must have exactly one `aria-pressed="true"`. Initially "all". I set that in HTML. And `updateFilters()` maintains it. Good.

Also, I need to make sure that when items are filtered, they "are not visible". Using `display: none` via `.hidden` class. Good.

Let me also double-check: when a filter is "completed", only completed items visible; count still shows NOT completed items regardless of filter (requirement 4 says count shows number of NOT completed items). My render computes activeCount from todos array regardless of filter. Good.

Now, persistence "after every change". My save() is called in addItem, toggleTodo, deleteTodo, clearCompleted. And render() doesn't save. Good. On load, load() reads. Good.

"JSON array of {text, done} in display order" — I save `todos` which is in insertion/display order. Good.

Let me reconsider the escapeHtml usage. I use textContent for the span and for the button visible text, which is safe (no HTML injection). And aria-label uses the raw text (fine for accessibility). So I don't actually need escapeHtml. Let me remove it to keep things simple. Actually, using textContent means no injection risk, so escape is unnecessary. Good, remove.

Wait, but aria-label with the raw text — if text contains quotes or special chars, aria-label still works. Good.

Let me reconsider: the checkbox `aria-label = todo.text`. If two todos have same text, accessible names repeat — that's fine, they're separate controls.

Let me also add `autocomplete="off"` to input to avoid browser autocomplete weirdness. Optional. I'll add it.

Now let me also think: should I prevent duplicate todos? Not required. Skip.

Let me also handle the case where localStorage has data but todos array — on load I call render() at the end which renders todos and updates count and filters. Good.

Let me reconsider the `render()` when todos is empty: list is empty, count "0 items left", filters all aria-pressed true. Good.

Let me also think about whether the input should be cleared on submit even if empty — yes but nothing added. I clear it after addItem only if added. Actually requirement: "clears the input". Let me clear the input whenever the form submits (regardless), but only add if non-empty. Let me clear after processing:

```js
form.addEventListener('submit', function (event) {
  event.preventDefault();
  const text = input.value.trim();
  input.value = '';
  if (text === '') return;
  addItem(text);
  input.focus();
});
```

This clears the input always. Good. Requirement 2: "Submitting the form adds the trimmed text ... and clears the input. Empty or whitespace-only text adds nothing." So clearing always, adding only if non-empty. Good.

Now let me write final files.

Let me reconsider the accessibility of checkboxes once more. There's a potential concern: axe-core might flag that the checkbox's accessible name should be descriptive. aria-label="Buy milk" is fine.

But wait — there's another subtle thing. If I set aria-label on the checkbox, axe won't complain. Good.

Also, the delete button: `aria-label="Delete Buy milk"` and visible text "Delete Buy milk". axe won't complain about duplicate. Actually, having aria-label equal to visible text is fine.

Hmm, one concern: axe-core rule "aria-label" — if an element has both accessible name from content and aria-label, axe might flag "aria-label does not match visible text"? Actually there's a rule "aria-label" that checks if aria-label matches the accessible name from content... Let me recall. There is an axe rule but I think it's more nuanced. To be safe, I could make the visible text match aria-label exactly (which it does: "Delete Buy milk"). So no mismatch. Good.

For the checkbox, visible text is empty (it's an input), and aria-label="Buy milk". Since there's no visible text, axe won't flag. Good.

Actually, let me reconsider: axe has a rule `label-title-only` or similar? No. There's `label-content-name-mismatch` which flags when accessible name from aria-label/content differs from the visible text. For the checkbox, there's no visible text, so no rule triggers. For the delete button, visible text matches aria-label. Good.

Now, let me also make sure the form has proper labeling and the submit button is a proper button.

Let me also reconsider: the `<main>` should wrap everything. Yes.

Let me also think about the `<h1>`. It says "TODO". Fine.

Let me now also reconsider whether to give the checkbox an explicit `id` and label association as alternative. I'll go with aria-label for determinism.

Let me also add `type="text"` and `required`? If I add required, the browser might block empty submit with a validation message, but I also check in JS. The `required` attribute could cause the form to not submit on empty, which is fine, but might interfere with the "clears input" behavior. Let me not add required, and handle validation in JS. Actually, adding `required` means the browser won't fire submit for empty, so my JS empty-check becomes moot but behavior is same. But to be safe and consistent, I'll skip `required`.

Now let me also think about a subtle bug: when I delete an item, the `index` stored in `li.dataset.index` is the index in the current todos array. Since render() rebuilds from the array each time, indices are always current. Good.

Let me also handle: when toggling, index is current. Good.

Alright, let me also reconsider the filter click handler using `event.target.closest`. If user clicks the button text, target is the button or a child (none). closest finds it. Good.

Let me also make sure filters buttons have type="button" to avoid form submission. Since they're outside the form? They're inside `<main>` but outside `<form>`. So clicking them won't submit. But to be safe, add type="button". Let me add it in JS when creating? No, they're static in HTML. Let me add type="button" in HTML.

Wait, the filter buttons and clear-completed button are static in HTML, not created in JS. Let me add type="button" to them in HTML.

Let me write the HTML again with these:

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
      <input id="new-todo" type="text" autocomplete="off">
      <button type="submit">Add</button>
    </form>
    <ul id="todo-list"></ul>
    <p id="count">0 items left</p>
    <div id="filters">
      <button type="button" data-filter="all" aria-pressed="true">All</button>
      <button type="button" data-filter="active" aria-pressed="false">Active</button>
      <button type="button" data-filter="completed" aria-pressed="false">Completed</button>
    </div>
    <button id="clear-completed" type="button">Clear completed</button>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Good.

Now let me reconsider one more time the accessible name for the checkbox. Using aria-label is fine. But some might argue that wrapping in label is more "native". However, requirement explicitly wants accessible name = exact text, and there's a visible text span too. If I wrap checkbox + span in a label, the accessible name of the checkbox would be the label's text content. The label's text content = the span text (checkbox contributes nothing). So accessible name = text. That also works AND makes text clickable. But then the checkbox's accessible name = the label text = the todo text. And the visible text span shows it. That's a nice UX. But does it double-count? The accessible name computation for a label-associated control: it takes the label content and removes the control itself. So name = "Buy milk". Good.

But there's a risk: if the test checks `checkbox.name === text`, both approaches give the same result. Let me use aria-label for explicitness and simplicity, and NOT wrap in label (to avoid any edge cases with accessible name computation across different test harnesses). Actually, aria-label is the most explicit guarantee. Let me go with aria-label.

Hmm, but actually there's a consideration: if the test harness uses axe-core or a11y tooling, aria-label is clean. If it uses a simpler accessible-name computation, aria-label is also standard. Good.

Decision: use aria-label for checkbox and delete button.

Let me finalize.

Actually, wait. Let me reconsider whether the checkbox needs to also be clickable on text. Not required. Skip. Keep checkbox standalone with aria-label.

Let me also reconsider: the requirement says "Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it." My render sets completed class based on todo.done. Since I re-render on toggle, the class is correctly set. Good.

Now let me write the final JS cleanly.

Let me reconsider the structure to avoid re-rendering issues. I'll re-render fully on each change. That's simplest and correct.

Let me also make sure focus isn't lost badly on re-render. Re-rendering the list replaces DOM nodes, so focus on a checkbox would be lost. For delete, after delete, focus goes nowhere. For toggle, focus lost. This is a minor UX issue but acceptable. To improve, I could set focus to the input or first visible item. But not required. Let me keep it simple. Actually, to be nice, after operations I could focus the input. But re-rendering list while input is focused keeps input focused (I don't touch input in render). Wait, input is outside the list, so it stays focused. Good, that's fine. The checkboxes inside list lose focus but that's acceptable.

Actually, for delete, focusing the first remaining item would be nicer, but not required. Keep simple.

Let me finalize the JS.

One more: I should ensure the initial state renders correctly. At the end I call `render()`. Good.

Let me also guard against `event.target` being null in filter handler — `closest` returns the button or null; I check `if (!btn) return;`. Good.

Now let me write everything out.

Let me reconsider the CSS for `.hidden`. Since `#todo-list li` uses `display: flex`, and `.hidden` uses `display: none !important`, the `!important` ensures it wins. Good. Alternatively, I could use the `hidden` attribute which sets display:none by default in browsers, but toggling attribute is also fine. I'll use the class.

Actually, let me use the `hidden` attribute approach? No, class is fine and explicit.

Wait, but I want to make sure that the `.hidden` class doesn't accidentally get applied elsewhere. It's only applied to `<li>` in filter logic. Good.

Let me also double-check: I add `li.classList.add('hidden')` for filtered-out items. On re-render, list.textContent = '' clears all, then I rebuild. So no stale hidden classes. Good.

Let me write the final answer.

Let me reconsider the color for focus outline `#1a4971` — it's a dark blue, good contrast. But for the checkbox focus, a 3px outline is good.

Also I realize `:focus-visible` global might apply a thick outline to everything including the card? No, it applies to focusable elements. Fine.

Let me also ensure the input border color #9aa0a6 has enough contrast with white for visibility of the border (shape availability). Border contrast 1.5:1 against adjacent. #9aa0a6 rgb(154,160,166): luminance ~0.36, contrast with white = 1.05/(0.36+0.05)=2.56:1. >1.5. Good.

Now let me also reconsider whether buttons with `type="button"` for filters is fine. Yes.

Let me also verify the count text format: "0 items left", "1 item left", "2 items left". My code: `activeCount === 1 ? '1 item left' : activeCount + ' items left'`. For 0 -> "0 items left". For 2 -> "2 items left". Good.

Alright. Let me also add a small touch: when there are no items, maybe nothing needed.

Let me write final files.

Actually, let me reconsider the label styling so it looks clean. Let me set:

```css
#todo-form label {
  font-weight: 600;
  padding-right: 4px;
  align-self: center;
}
```

And `#todo-form { display: flex; align-items: stretch; gap: 8px; }`. The label won't stretch weirdly. Good.

Hmm, `align-self: center` with `align-items: stretch` — the label centers vertically. Good.

Let me also make the Add button not stretch too tall; default stretch makes it input height. That's okay, but let me set it to auto height. Actually, stretch would make button as tall as input. Let me set `align-items: center` for the form so all align center, and buttons/input have their own padding. Let me use `align-items: center`.

```css
#todo-form {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 16px;
}
```

With align-items: center, input and button center vertically. Input has padding 10px 12px and font 1rem, so height ~ auto. Button has padding 10px 20px. They'll center. Good.

Let me finalize.

Let me reconsider: do I need `role` or anything on the list? `<ul>` is a list, fine. Each `<li>` is a list item. Good.

Should the todo list items be in a list with a role? A plain `<ul>` without `role="list"` is fine. Some a11y tools want `<ul>` to contain `<li>` which it does. Good.

Let me also consider: the container could have an `<h1>` (done). Good.

Now, let me write the final code.

Let me reconsider `escapeHtml` removal — I'll remove it since I use textContent.

Let me write app.js:

```js
(function () {
  'use strict';

  var STORAGE_KEY = 'todos';

  var form = document.getElementById('todo-form');
  var input = document.getElementById('new-todo');
  var list = document.getElementById('todo-list');
  var countEl = document.getElementById('count');
  var filtersEl = document.getElementById('filters');
  var clearCompletedBtn = document.getElementById('clear-completed');

  var todos = load();
  var currentFilter = 'all';

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed.filter(function (item) {
        return item && typeof item.text === 'string' && item.text.length > 0;
      }).map(function (item) {
        return { text: item.text, done: !!item.done };
      });
    } catch (err) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (err) {
      /* storage unavailable; ignore */
    }
  }

  function render() {
    list.textContent = '';

    todos.forEach(function (todo, index) {
      var li = document.createElement('li');
      li.dataset.index = String(index);

      if (currentFilter === 'active' && todo.done) {
        li.classList.add('hidden');
      } else if (currentFilter === 'completed' && !todo.done) {
        li.classList.add('hidden');
      }

      var checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.className = 'toggle';
      checkbox.checked = todo.done;
      checkbox.setAttribute('aria-label', todo.text);

      var textSpan = document.createElement('span');
      textSpan.className = 'text';
      textSpan.textContent = todo.text;

      var deleteBtn = document.createElement('button');
      deleteBtn.type = 'button';
      deleteBtn.className = 'delete';
      deleteBtn.textContent = 'Delete ' + todo.text;
      deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);

      checkbox.addEventListener('change', function () {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      deleteBtn.addEventListener('click', function () {
        todos.splice(index, 1);
        save();
        render();
      });

      li.appendChild(checkbox);
      li.appendChild(textSpan);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    });

    var activeCount = 0;
    todos.forEach(function (todo) {
      if (!todo.done) activeCount++;
    });
    countEl.textContent = activeCount === 1 ? '1 item left' : activeCount + ' items left';

    var buttons = filtersEl.querySelectorAll('button[data-filter]');
    buttons.forEach(function (btn) {
      btn.setAttribute('aria-pressed', btn.dataset.filter === currentFilter ? 'true' : 'false');
    });
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();
    var text = input.value.trim();
    input.value = '';
    if (text.length === 0) return;
    todos.push({ text: text, done: false });
    save();
    render();
    input.focus();
  });

  filtersEl.addEventListener('click', function (event) {
    var btn = event.target.closest ? event.target.closest('button[data-filter]') : null;
    if (!btn) return;
    currentFilter = btn.dataset.filter;
    render();
  });

  clearCompletedBtn.addEventListener('click', function () {
    todos = todos.filter(function (todo) {
      return !todo.done;
    });
    save();
    render();
  });

  render();
})();
```

This looks

Time is up. Stop thinking and write the final answer now.