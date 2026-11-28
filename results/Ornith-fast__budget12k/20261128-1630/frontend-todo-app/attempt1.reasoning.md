Let me build a complete todo-list app following the requirements. Let me carefully go through each requirement.

1. `<main>` with `<h1>`, and a `<form id="todo-form">` containing a `<label for="new-todo">`, an `<input id="new-todo">` and a submit button "Add".

2. Submitting the form adds the trimmed text as a new item at the end of `<ul id="todo-list">` and clears the input. Empty or whitespace-only text adds nothing.

3. Each item is an `<li>` containing:
   - a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text;
   - a `<span class="text">` with the todo text;
   - a `<button class="delete">` whose accessible name is "Delete " followed by the todo text.
   Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it. Delete removes the item.

4. `<p id="count">` always shows the number of NOT completed items: "0 items left", "1 item left", "2 items left", ...

5. Filter buttons inside `<div id="filters">`: `<button data-filter="all">All</button>`, `data-filter="active"`, `data-filter="completed"`. Exactly one has `aria-pressed="true"` (the current filter; "all" at start), the others `aria-pressed="false"`. Items not matching the current filter are not visible.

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
      <input id="new-todo" type="text" autocomplete="off" placeholder="What needs doing?">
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

Now the CSS. I need good colour contrast. Let me use a clean design with dark text on light backgrounds.

Let me think about contrast ratios. WCAG 2 AA requires 4.5:1 for normal text and 3:1 for large text.

Let me use a dark text color like #333333 on white background. #333333 on #FFFFFF gives a contrast ratio of about 12.6:1. Good.

Let me design:
- Body background: #f5f5f5 or white
- Text: #333333 (dark gray) - good contrast on white
- Buttons: dark text on light backgrounds, or white text on dark backgrounds

Let me use:
- Primary button (Add): background #3b3b3b, text white - good contrast
- Filter buttons: border styling, dark text

Let me write clean CSS.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #cccccc;
  --accent: #2b2b2b;
  --accent-hover: #000000;
  --danger: #7a1f1f;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: #f0f0f0;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--bg);
  padding: 2rem;
  border-radius: 8px;
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.15);
}

h1 {
  margin: 0 0 1rem;
  text-align: center;
  font-weight: 600;
  letter-spacing: 0.1em;
  color: var(--text);
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

label[for="new-todo"] {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}

#new-todo {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 4px;
}

#new-todo:focus {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button[type="submit"] {
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 4px;
  cursor: pointer;
}

#todo-form button[type="submit"]:hover {
  background: var(--accent-hover);
}

#todo-form button[type="submit"]:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid #eeeeee;
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: none;
  cursor: pointer;
}

.toggle:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.text {
  flex: 1;
  color: var(--text);
}

li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

.delete {
  flex: none;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  color: var(--danger);
  background: transparent;
  border: 1px solid var(--danger);
  border-radius: 4px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger);
  color: #ffffff;
}

.delete:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

#count {
  margin: 1rem 0;
  font-size: 0.9rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  flex: 1;
  padding: 0.5rem;
  font-size: 0.9rem;
  color: var(--muted);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#filters button:hover {
  color: var(--text);
  border-color: var(--accent);
}

#filters button[aria-pressed="true"] {
  color: #ffffff;
  background: var(--accent);
  border-color: var(--accent);
}

#filters button:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 0.6rem;
  font-size: 0.9rem;
  color: var(--text);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#clear-completed:hover {
  color: #ffffff;
  background: var(--accent);
  border-color: var(--accent);
}

#clear-completed:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

/* Hide items not matching the current filter */
li[hidden] {
  display: none;
}
```

Wait, for the filter, I need to decide whether to use `hidden` attribute or a class. The requirement says "Items not matching the current filter are not visible." Using the `hidden` attribute is clean and accessible. But I need to be careful: `hidden` attribute works well. Let me use that.

Actually, let me reconsider. The `hidden` attribute is good for this. Let me use it.

Now the contrast check:
- `--danger: #7a1f1f` on white. Let me compute. Actually the delete button has text `--danger` on transparent (white background). #7a1f1f is a dark red. Contrast with white... Let me estimate. #7a1f1f = rgb(122, 31, 31). Relative luminance... 

Let me compute luminance for #7a1f1f:
- R = 122/255 = 0.478, G = 31/255 = 0.122, B = 31/255 = 0.122
- Linearize: 
  - R: 0.478 > 0.03928, so ((0.478+0.055)/1.055)^2.4 = (0.505)^2.4. ln(0.505) = -0.683, *2.4 = -1.639, e^-1.639 = 0.194
  - G: 0.122 > 0.03928, so ((0.122+0.055)/1.055)^2.4 = (0.1678)^2.4. ln(0.1678) = -1.784, *2.4 = -4.282, e^-4.282 = 0.0138
  - B: same as G = 0.0138
- L = 0.2126*0.194 + 0.7152*0.0138 + 0.0722*0.0138 = 0.0412 + 0.00987 + 0.000996 = 0.0521
- White L = 1.0
- Contrast = (1.0 + 0.05) / (0.0521 + 0.05) = 1.05 / 0.1021 = 10.28:1

Good, that's above 4.5:1.

For the delete button hover, background becomes #7a1f1f and text white. Contrast white on #7a1f1f = 10.28:1. Good.

`--muted: #4a4a4a` on white:
- #4a4a4a = rgb(74, 74, 74). 
- 74/255 = 0.290. > 0.03928, so ((0.290+0.055)/1.055)^2.4 = (0.327)^2.4. ln(0.327) = -1.118, *2.4 = -2.683, e^-2.683 = 0.0684
- L = 0.0684 (all channels same)
- Contrast = 1.05 / (0.0684 + 0.05) = 1.05 / 0.1184 = 8.87:1. Good.

`--text: #1a1a1a` on white:
- 26/255 = 0.102. > 0.03928, so ((0.102+0.055)/1.055)^2.4 = (0.1488)^2.4. ln(0.1488) = -1.905, *2.4 = -4.572, e^-4.572 = 0.01035
- L = 0.01035
- Contrast = 1.05 / (0.01035 + 0.05) = 1.05 / 0.06035 = 17.4:1. Good.

Now the `li.completed .text` uses `--muted` which is 8.87:1, good. But it also has line-through. Fine.

The `#count` uses `--muted`, good.

Filter button default uses `--muted` on white, good. When pressed, white on `--accent` (#2b2b2b):
- #2b2b2b = rgb(43, 43, 43). 43/255 = 0.169. > 0.03928, so ((0.169+0.055)/1.055)^2.4 = (0.2123)^2.4. ln(0.2123) = -1.549, *2.4 = -3.718, e^-3.718 = 0.0243
- L = 0.0243
- Contrast = 1.05 / (0.0243 + 0.05) = 1.05 / 0.0743 = 14.1:1. Good.

Submit button: white on #2b2b2b = 14.1:1. Good.

Clear completed default: `--text` on white = 17.4:1, good. Hover: white on #2b2b2b = 14.1:1. Good.

Now, one concern: the checkbox toggle. When completed, the text gets line-through and muted color. The checkbox itself is fine.

Let me also make sure the accessible name for the checkbox is exactly the todo text. Since the checkbox is a form control, I can use `aria-label` set to the text, OR wrap it, OR use `aria-labelledby`. The requirement says "whose accessible name is exactly the todo text". 

The cleanest way: put `aria-label` on the checkbox with the exact text. But careful — if text contains special characters, aria-label handles it fine as it's a string attribute.

Actually, wait. Let me think. If I use `aria-label` on the checkbox, its accessible name is that text. Good. Alternatively, I could place a `<span>` visually hidden. But `aria-label` is simplest and gives exactly the text.

Hmm, but there's a subtlety. If the checkbox has an `aria-label`, that's the accessible name. Good. Let me use `aria-label`.

For the delete button, accessible name is "Delete " + text. I'll use `aria-label="Delete " + text`.

Let me now write the JS.

```js
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filters = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.length > 0;
        })
        .map(function (t) {
          return { text: t.text, done: Boolean(t.done) };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  }

  function escapeText(text) {
    const div = document.createElement("div");
    div.textContent = text;
    return div.innerHTML;
  }

  function createItem(todo, index) {
    const li = document.createElement("li");
    li.dataset.index = String(index);

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = todo.done;
    checkbox.setAttribute("aria-label", todo.text);
    checkbox.addEventListener("change", function () {
      todos[index].done = checkbox.checked;
      li.classList.toggle("completed", checkbox.checked);
      updateCount();
      applyFilter();
      save();
    });

    const span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete " + todo.text;
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.addEventListener("click", function () {
      todos.splice(index, 1);
      render();
      save();
    });

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);
    return li;
  }

  function render() {
    list.textContent = "";
    todos.forEach(function (todo, index) {
      const li = createItem(todo, index);
      list.appendChild(li);
    });
    applyFilter();
    updateCount();
  }

  function updateCount() {
    const left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function applyFilter() {
    todos.forEach(function (todo, index) {
      const li = list.querySelector('[data-index="' + index + '"]');
      if (!li) return;
      let show = true;
      if (currentFilter === "active") show = !todo.done;
      else if (currentFilter === "completed") show = todo.done;
      li.hidden = !show;
    });
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (text === "") return;
    todos.push({ text: text, done: false });
    input.value = "";
    render();
    save();
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    currentFilter = btn.getAttribute("data-filter");
    filters.querySelectorAll("button").forEach(function (b) {
      b.setAttribute("aria-pressed", b === btn ? "true" : "false");
    });
    applyFilter();
  });

  clearBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    render();
    save();
  });

  render();
})();
```

Wait, there's an issue with `render()` being called after adding an item, which re-renders everything and focuses the input. That's fine. But calling render on every change is a bit heavy but fine for this scale.

Actually, there's a subtle issue: when I call `render()` after form submit, it re-creates all list items. That's fine.

But wait, the `render()` calls `applyFilter()` and `updateCount()`. And in the change handler I call both separately. Let me simplify to avoid double work, but it's not harmful. Actually let me just call render in the change handler too for consistency. Actually, let me reconsider.

Let me restructure. I'll have helper functions:
- `updateCount()`
- `applyFilter()`
- `render()` rebuilds everything
- `save()`

For form submit: push, then render() (which does applyFilter + updateCount) + save.
For toggle change: update the todo.done, toggle class, then updateCount + applyFilter + save. (No need to re-render, just update state and DOM.)
For delete: splice, then render + save.
For clear: filter, then render + save.
For filter click: set currentFilter, update aria-pressed, then applyFilter.

This is good. Let me keep it as is.

Wait, in the toggle handler, I do `todos[index].done = checkbox.checked;` then `li.classList.toggle("completed", checkbox.checked);`. Good. Then updateCount, applyFilter, save. Good.

Now, one concern about the delete button re-rendering: after splice, indices change, so render() rebuilds with correct indices. Good.

Let me double check the "exactly one has aria-pressed=true" requirement. At start, "all" has aria-pressed=true, others false. In HTML I set that. And the JS updates it. Good.

Now, accessibility concerns:
1. The label is visually hidden but associated via `for`. This is fine — it still provides an accessible name. Actually, visually hiding a label that's associated with an input is fine for accessibility; the accessible name is still provided. Good. But some might argue it's better to show it. The requirement just says "a `<label for="new-todo">`". Visually hidden is acceptable and keeps design clean. But let me reconsider — is there any issue with a visually hidden label? No, it's a standard technique. The input still gets its accessible name. Good.

Actually, let me reconsider. Should I keep the label visible? The requirement doesn't specify visibility. A visually-hidden label is a common accessible pattern. I'll keep it visually hidden to maintain a clean UI. Actually, let me make it visible to be safe and simple — no, visually hidden is fine and standard. Let me keep it hidden but functional.

Hmm, actually, let me reconsider. Some automated checks might want to see the label. But the requirement is about accessibility, and a visually-hidden label provides the accessible name properly. It's fine.

2. Focus states: I've added focus outlines for all interactive elements. Good.

3. The checkbox has aria-label = text. Good accessible name.

4. The delete button has aria-label = "Delete " + text. Good.

5. Filter buttons have text and aria-pressed. Good.

6. The count is a `<p>`, visible text. Good.

Let me reconsider the `hidden` attribute usage for filtering. Using `hidden` is good and accessible. Items are "not visible". Good.

Now let me reconsider: the requirement says "Items not matching the current filter are not visible." Using `hidden` attribute. Good.

Let me also double-check: when we render, we set li.hidden based on filter. Initially currentFilter is "all", so all shown. Good.

Let me reconsider the escape. I use textContent for the text span and for the delete button text, so escaping is automatic. Good. And aria-label uses the raw text string, which is fine.

One more: the checkbox aria-label uses raw todo.text. If the text contains quotes or special chars, aria-label is still a single string, fine.

Now let me reconsider whether I should use `aria-label` vs wrapping. There's a subtle issue: for a checkbox input, if I set aria-label, that overrides any implicit name. Good, accessible name = text. 

Let me also verify the delete button. A `<button>` with textContent "Delete Buy milk" and aria-label "Delete Buy milk". The accessible name = aria-label. Good.

Now, let me reconsider the layout for mobile/contrast. I think it's fine.

Let me reconsider: the `:focus` outline uses `var(--accent)` which is #2b2b2b (dark). On white background, dark outline with 2px width and offset — is that visible enough? Focus indicators should be visible. A 2px dark outline with offset is generally acceptable. But to be safe for contrast, maybe use a darker/more visible focus. Actually #2b2b2b on white is high contrast (14:1), so the outline itself has good contrast. Good.

Actually, wait — for focus-visible, some elements might not show outline if there's a mouse click. But that's a minor concern. The requirement is about WCAG 2 A/AA, and having focus styles is good. Let me keep them.

Let me reconsider one thing about the checkbox. When `done` is true, the text is struck through and muted. The checkbox remains checkable. Good.

Let me also make sure the form doesn't navigate. I preventDefault. Good.

Now let me reconsider the render approach for performance and correctness. It's fine.

Let me also handle the edge case: what if localStorage has items but we want display order preserved. JSON array preserves order. Good.

Let me reconsider the `load()` filtering. I filter out invalid entries. Good.

Now, let me reconsider: the requirement says "save the list to localStorage under the key 'todos' as a JSON array of {'text': string, 'done': boolean} in display order." Display order = order in the list = todos array order. Since I never reorder, display order = array order. Good.

Let me finalize.

Actually, let me reconsider the visually hidden label. I want to make sure it doesn't cause any issue. Actually, I realize there might be a concern: some accessibility checkers (like axe) are fine with visually hidden labels. It's a standard technique (sr-only). Good.

But actually, let me reconsider — maybe I should show the label to be safe and user-friendly. Hmm. The task says "a `<label for="new-todo">`". It doesn't say it must be visible. I'll keep it visually hidden for a cleaner design, which is a common pattern. Actually, you know what, let me make it visible to avoid any ambiguity and to be more user-friendly. A visible label is unambiguously accessible.

Wait, but if I make it visible and it's a block element, it might break the flex layout. Let me think. If I put a visible label, I'd need to style it. Let me just keep the label visually hidden — it's the cleaner approach and fully accessible. The accessible name is provided.

Hmm, let me reconsider once more. I'll go with visually hidden sr-only label. It's the most common pattern for todo apps and is fully accessible.

Actually, let me reconsider whether to show it. You know, I'll keep it visually hidden. It's fine.

Let me write the final files.

Actually, let me reconsider the focus outline color choice for consistency. I'll use a consistent focus style. Let me define `--focus: #1a1a1a` or use accent. I'll use a solid outline.

Let me refine CSS a bit. Let me also add a `:focus-visible` consideration but `:focus` is fine.

Let me reconsider the delete button color. #7a1f1f is dark red, good contrast. But maybe I should make it a bit more standard. It's fine.

Let me reconsider: for the hover of delete, background becomes #7a1f1f and text white. Good contrast.

Now, let me also think about the `#clear-completed` button — when there are no completed items, should it be disabled? The requirement doesn't say. I'll leave it enabled. It's fine.

Let me also reconsider: the requirement says filter buttons "Items not matching the current filter are not visible." I use hidden attribute. Good.

Let me write everything out now.

Actually, let me reconsider the structure of createItem and the data-index. When I query `[data-index="0"]`, if there are items with index 0, 1, 2, etc., this works. But data-index values are strings, and querySelector needs exact match. `list.querySelector('[data-index="0"]')` matches li with data-index="0". Good.

But there's a subtle issue: what if two items... no, indices are unique. Good.

Let me finalize the JS. Let me also make sure I call render() at the end to initialize.

Actually, I realize there might be an issue with calling render() in the change handler vs. updating DOM directly. Let me keep the change handler updating DOM directly (toggle class, update count, apply filter) without full re-render, which is more efficient and preserves checkbox focus. Good.

Wait, but if I don't re-render on toggle, the checkbox keeps focus. Good. If I re-render, focus would be lost. So direct DOM update is better here. Good.

Let me finalize.

One more consideration: the `input.focus()` after adding. This is a nice UX touch. Fine.

Let me also double check: after submit, I call render() which rebuilds the list including the new item at the end. todos.push adds to end. render iterates in order. Good, new item at end.

Let me write the final code.

For CSS, let me reconsider body padding and centering. I'll use max-width container centered. Good.

Let me also add `min-height: 100vh`? Not necessary. Keep simple.

Let me reconsider the h1. "TODO" title. Good.

Let me write it all out.

Actually, I want to reconsider the accessibility of the visually-hidden label approach once more and consider an alternative: using a visible label. I'll go with visually-hidden since it's standard and the requirement is met. Final decision: visually hidden.

Hmm, but let me reconsider — actually there's a potential concern. If a screen reader user tabs to the input, they'll hear "New todo, text edit". Good. The label provides the name. 

OK let me also make sure the input has a placeholder as a fallback, which I added. Good.

Let me write final files.

Let me reconsider the CSS for `.toggle:focus`. The checkbox focus outline. Good.

Also, I should make sure the whole thing is responsive. The form is flex with gap. On small screens, it might wrap. Let me add `flex-wrap: wrap`? Or keep single row. For mobile, the input might get squished. Let me add min-width. Actually, let me not over-engineer. Flex with gap and flex:1 on input is fine. On very small screens it could overflow. Let me add `flex-wrap: wrap` so it stacks on tiny screens. Actually with flex:1 the input shrinks. Let me leave it; it's acceptable.

Hmm, let me add `min-width: 0` to input to prevent flex overflow issues. Good practice.

Let me finalize.

Let me reconsider: I'll set `#new-todo { min-width: 0; }`.

OK, writing final.

Let me reconsider the color of text when completed once more. `li.completed .text` gets `--muted` (#4a4a4a) which is 8.87:1 on white. Good. And line-through. Good.

Now, I realize I should double check: does the requirement want the count to show even when 0? "0 items left" — yes, my code handles left === 1 → "1 item left", else → left + " items left" which gives "0 items left". Good.

Final answer time.

Let me write clean, well-organized files.

For app.js, let me make sure there are no errors. Let me trace through:
- load() on init
- render() builds list, applies filter (all → all shown), updates count
- form submit: trim, if empty return, push, clear input, render, save, focus
- toggle change: update done, toggle class, updateCount, applyFilter, save
- delete click: splice, render, save
- filter click: set currentFilter, update aria-pressed, applyFilter
- clear click: filter out done, render, save

All good.

Let me reconsider the filter click handler: `e.target.closest("button[data-filter]")`. If user clicks on the button, closest finds it. Good. If they click outside a button, returns null, ignored. Good.

Let me write it.

Actually, I want to double-check the `aria-pressed` update in filter click. I query all buttons in filters and set aria-pressed based on equality with btn. Good. Exactly one true.

Let me finalize and write out.

I'll also add a small touch: prevent the form's default and ensure Enter key works (submit event covers Enter). Good.

Let me write the final files now.

Let me reconsider whether to include `autocomplete="off"` — yes, good for todo input.

Final CSS — let me make sure I don't have the `.li[hidden]` rule conflict. I use `li[hidden] { display: none; }`. But I also have `#todo-list li { display: flex; }`. The `[hidden]` attribute selector has higher specificity? `li[hidden]` specificity is (0,1,1) = 0,1,1. `#todo-list li` is (0,1,0)... wait `#todo-list` is an id, so (1,0,0) for the id plus `li` (0,0,1) = (1,0,1). That's higher than (0,1,1). So `#todo-list li { display: flex }` would override `li[hidden] { display: none }`! That's a problem.

Wait, `[hidden]` is an attribute selector with specificity (0,1,0), and `li` is (0,0,1), so `li[hidden]` = (0,1,1). And `#todo-list li` = (1,0,0) + (0,0,1) = (1,0,1). (1,0,1) > (0,1,1). So the flex wins. Bad.

But wait — the `hidden` attribute has a UA stylesheet rule: `[hidden] { display: none; }` with specificity (0,1,0). My explicit `li[hidden] { display: none }` has specificity (0,1,1) which beats the UA rule. But `#todo-list li { display: flex }` has (1,0,1) which beats my `li[hidden]`.

So I need to make sure the hidden rule wins. Options:
1. Use `#todo-list li[hidden] { display: none; }` — specificity (1,1,1). Beats (1,0,1). Good.
2. Use `!important`.

Let me use `#todo-list li[hidden] { display: none; }`. Actually, even simpler, since `hidden` attribute natively hides, but the `display: flex` from `#todo-list li` overrides the UA `[hidden]` rule. So I need higher specificity.

Let me use `#todo-list li[hidden] { display: none !important; }` to be safe. Or just `#todo-list li[hidden] { display: none; }`.

Actually, let me reconsider. The UA rule `[hidden]{display:none}` has specificity 0,1,0. My `#todo-list li` is 1,0,1. The inline/author style `#todo-list li { display: flex }` (1,0,1) beats UA `[hidden]` (0,1,0). So the li shows as flex even with hidden. That's the bug.

To fix: `#todo-list li[hidden] { display: none; }` has specificity 1,1,1 which beats 1,0,1. Good. Let me use that.

Actually, to be extra safe, let me use `!important` on the hidden rule. But specificity 1,1,1 should suffice. I'll use `#todo-list li[hidden] { display: none; }`.

Hmm, but actually, let me reconsider using `hidden` at all. An alternative is to use a class like `.hidden` or toggle visibility via a class. But `hidden` attribute is cleanest and most accessible. Let me keep it but fix the specificity.

Let me write `#todo-list li[hidden] { display: none; }`.

Alternatively, I could just not set `display: flex` on the base and instead set it on `#todo-list li:not([hidden])`. But that's more complex. Let me just fix specificity.

OK final.

Let me also reconsider: I'll set the base `#todo-list li { display: flex; align-items: center; }`. And `#todo-list li[hidden] { display: none; }`. Good.

Now writing final files.

Let me reconsider the overall styling once more for polish. I think it's good.

Let me write out all three files.