Let me build this todo-list app according to the requirements. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me plan out the implementation.

### index.html

Requirements:
- A `<main>` with an `<h1>`, and a `<form id="todo-form">` containing a `<label for="new-todo">`, an `<input id="new-todo">` and a submit button "Add".
- `<ul id="todo-list">`
- `<p id="count">`
- Filter buttons inside `<div id="filters">`: `<button data-filter="all">All</button>`, `data-filter="active"`, `data-filter="completed"`
- `<button id="clear-completed">Clear completed</button>`

Let me write the HTML structure.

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

### style.css

I need to ensure WCAG 2.1 A/AA accessibility, including colour contrast. Let me use good contrast colors.

Let me think about contrast. Text should have at least 4.5:1 contrast ratio against background for normal text. 

Let me use a white background (#ffffff) and dark text (#1a1a1a or similar). 

Let me design a clean todo app.

```css
:root {
  --bg: #f5f5f5;
  --card-bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --accent: #005a9c;
  --accent-hover: #004273;
  --border: #767676;
  --danger: #9b0000;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card-bg);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
}

h1 {
  margin: 0 0 1rem;
  font-size: 2rem;
  font-weight: 700;
  letter-spacing: 0.1em;
  text-transform: uppercase;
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

#new-todo {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

#new-todo:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button {
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

#todo-form button:hover {
  background: var(--accent-hover);
}

#todo-form button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 1rem;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.5rem 0;
  border-bottom: 1px solid #e0e0e0;
}

.toggle {
  width: 1.2rem;
  height: 1.2rem;
  flex-shrink: 0;
  cursor: pointer;
}

.text {
  flex: 1;
  color: var(--text);
  word-break: break-word;
}

li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

.delete {
  padding: 0.3rem 0.6rem;
  font-size: 0.9rem;
  color: #fff;
  background: var(--danger);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

.delete:hover {
  background: #7a0000;
}

.delete:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#count {
  margin: 0 0 1rem;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#filters button:hover {
  background: #f0f0f0;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: #fff;
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  color: #fff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

#clear-completed:hover {
  background: var(--accent-hover);
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* Visually hide items not matching filter */
li[hidden] {
  display: none;
}
```

Wait, I need to think about the filter visibility. The requirement says "Items not matching the current filter are not visible." I can use the `hidden` attribute on the `<li>` elements. That's the cleanest approach.

Let me reconsider the contrast. Let me check some colors:
- `--accent: #005a9c` on white text: Let me compute contrast. #005a9c - RGB(0, 90, 156). Relative luminance... Actually let me just pick safe colors.

For white text on #005a9c:
- R=0, G=90, B=156
- Normalize: r = 0/255 = 0, g = 90/255 = 0.353, b = 156/255 = 0.612
- Linearize:
  - r: 0 <= 0.03928, so r_lin = 0
  - g: (0.353+0.055)/1.055 = 0.3868, ^2.4 = ? Let me compute. 0.3868^2.4. ln(0.3868) = -0.9499, *2.4 = -2.2798, exp = 0.1023
  - b: (0.612+0.055)/1.055 = 0.6322, ^2.4. ln(0.6322) = -0.4585, *2.4 = -1.1004, exp = 0.3327
- L = 0.2126*0 + 0.7152*0.1023 + 0.0722*0.3327 = 0 + 0.07316 + 0.02402 = 0.09718
- White L = 1.0
- Contrast = (1.0 + 0.05) / (0.09718 + 0.05) = 1.05 / 0.14718 = 7.13

So #005a9c with white text gives 7.13:1. Good, passes AA.

- `--danger: #9b0000` on white text:
  - R=155, G=0, B=0
  - r: (155/255+0.055)/1.055 = (0.6078+0.055)/1.055 = 0.6628/1.055 = 0.6283, ^2.4. ln(0.6283) = -0.4647, *2.4 = -1.1153, exp = 0.3279
  - g = 0, b = 0
  - L = 0.2126*0.3279 = 0.06971
  - Contrast = 1.05 / (0.06971+0.05) = 1.05/0.11971 = 8.77

Good.

- `--text: #1a1a1a` on white:
  - Very dark, contrast ~ 17:1. Good.
- `--muted: #4a4a4a` on white:
  - R=G=B=74
  - (74/255+0.055)/1.055 = (0.2902+0.055)/1.055 = 0.3452/1.055 = 0.3272, ^2.4. ln(0.3272) = -1.117, *2.4 = -2.681, exp = 0.0685
  - L = 0.0685 (same for all channels, so L = 0.0685)
  - Contrast = 1.05/(0.0685+0.05) = 1.05/0.1185 = 8.86. Good.

- `--border: #767676` on white: This is a border, not text, so contrast for borders isn't strictly required to be 4.5:1, but let me check anyway.
  - (76/255+0.055)/1.055 = (0.2980+0.055)/1.055 = 0.353/1.055 = 0.3346, ^2.4. ln(0.3346) = -1.095, *2.4 = -2.628, exp = 0.0722
  - L = 0.0722
  - Contrast = 1.05/0.1222 = 8.59. Fine.

Good, all colors have sufficient contrast.

Now for the checkbox text color when completed: `--muted: #4a4a4a` on white, that's fine.

Actually, wait. When text is line-through and muted, is 4.5:1 still needed? Yes, but #4a4a4a gives 8.86:1, so fine.

Let me reconsider the `#filters button[aria-pressed="true"]` - white text on #005a9c = 7.13:1. Good.

Now let me think about focus visibility. I've added outlines for focus. Good.

### app.js

Now the JavaScript logic.

Requirements:
1. Submitting the form adds the trimmed text as a new item at the end of `<ul id="todo-list">` and clears the input. Empty or whitespace-only text adds nothing.
2. Each item is an `<li>` containing:
   - a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text;
   - a `<span class="text">` with the todo text;
   - a `<button class="delete">` whose accessible name is "Delete " followed by the todo text.
   Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it. Delete removes the item.
3. `<p id="count">` always shows the number of NOT completed items.
4. Filter buttons. Exactly one has `aria-pressed="true"`. Items not matching the current filter are not visible.
5. Clear completed removes all completed items.
6. Persistence: after every change, save to localStorage under key "todos" as JSON array of {"text": string, "done": boolean} in display order. On page load, restore.
7. No WCAG 2 A/AA violations.

Let me write the JS.

```javascript
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filters = document.getElementById("filters");
  const clearCompletedBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      // sanitize
      return parsed
        .filter((t) => t && typeof t === "object" && typeof t.text === "string")
        .map((t) => ({
          text: t.text,
          done: Boolean(t.done),
        }));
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

  function escapeHtml(str) {
    const div = document.createElement("div");
    div.textContent = str;
    return div.innerHTML;
  }

  function createLi(todo) {
    const li = document.createElement("li");
    li.dataset.id = crypto.randomUUID();

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = todo.done;
    checkbox.setAttribute("aria-label", todo.text);
    checkbox.addEventListener("change", function () {
      todo.done = checkbox.checked;
      li.classList.toggle("completed", checkbox.checked);
      update();
    });

    const span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    const deleteBtn = document.createElement("button");
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete ";
    // accessible name = "Delete " + text
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);

    deleteBtn.addEventListener("click", function () {
      const index = todos.indexOf(todo);
      if (index !== -1) {
        todos.splice(index, 1);
      }
      li.remove();
      update();
    });

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);

    if (todo.done) {
      li.classList.add("completed");
    }

    return li;
  }

  function update() {
    save();
    updateCount();
    applyFilter();
  }

  function updateCount() {
    const left = todos.filter((t) => !t.done).length;
    countEl.textContent =
      left === 1 ? "1 item left" : left + " items left";
  }

  function applyFilter() {
    list.querySelectorAll("li").forEach(function (li) {
      const todo = todos.find((t) => t.id === li.dataset.id);
      // Actually we stored id on todo via dataset.id, but todo object doesn't have id. Let me reconcile.
    });
  }
  ...
})();
```

Hmm, I need to reconcile the id. Let me store id on the todo object itself. Actually, let me add an id to each todo.

Let me restructure. I'll give each todo an `id` (a unique string). Then I can match `<li>` to todo by id.

Actually, a cleaner approach: store a reference to the todo on the li via a WeakMap or just use the id. Let me use id.

Let me rewrite:

```javascript
function createLi(todo) {
  const li = document.createElement("li");
  li.dataset.id = todo.id;

  const checkbox = document.createElement("input");
  checkbox.type = "checkbox";
  checkbox.className = "toggle";
  checkbox.checked = todo.done;
  checkbox.setAttribute("aria-label", todo.text);
  checkbox.addEventListener("change", function () {
    todo.done = checkbox.checked;
    li.classList.toggle("completed", checkbox.checked);
    update();
  });

  const span = document.createElement("span");
  span.className = "text";
  span.textContent = todo.text;

  const deleteBtn = document.createElement("button");
  deleteBtn.className = "delete";
  deleteBtn.textContent = "Delete ";
  deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
  deleteBtn.addEventListener("click", function () {
    todos = todos.filter((t) => t.id !== todo.id);
    li.remove();
    update();
  });

  li.appendChild(checkbox);
  li.appendChild(span);
  li.appendChild(deleteBtn);

  if (todo.done) {
    li.classList.add("completed");
  }

  return li;
}
```

Then applyFilter:

```javascript
function applyFilter() {
  list.querySelectorAll("li").forEach(function (li) {
    const todo = todos.find((t) => t.id === li.dataset.id);
    if (!todo) {
      li.hidden = true;
      return;
    }
    if (currentFilter === "active") {
      li.hidden = todo.done;
    } else if (currentFilter === "completed") {
      li.hidden = !todo.done;
    } else {
      li.hidden = false;
    }
  });
}
```

Wait, but the requirement says "in display order" for the JSON. Since todos array is maintained in display order (append at end, splice on delete), that's fine. The filter only hides DOM elements, doesn't reorder the todos array. Good.

Now the count. The requirement: number of NOT completed items. That's `todos.filter(t => !t.done).length`. This is independent of filter. Good.

Filter button handling:

```javascript
filters.addEventListener("click", function (e) {
  const btn = e.target.closest("button[data-filter]");
  if (!btn) return;
  currentFilter = btn.dataset.filter;
  filters.querySelectorAll("button").forEach(function (b) {
    b.setAttribute("aria-pressed", b === btn ? "true" : "false");
  });
  applyFilter();
});
```

Clear completed:

```javascript
clearCompletedBtn.addEventListener("click", function () {
  todos = todos.filter((t) => !t.done);
  list.querySelectorAll("li.completed").forEach((li) => li.remove());
  update();
});
```

Form submit:

```javascript
form.addEventListener("submit", function (e) {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  const todo = { id: crypto.randomUUID(), text: text, done: false };
  todos.push(todo);
  list.appendChild(createLi(todo));
  input.value = "";
  input.focus();
  update();
});
```

Now rendering on load:

```javascript
function renderAll() {
  list.innerHTML = "";
  todos.forEach(function (todo) {
    list.appendChild(createLi(todo));
  });
  update();
}
```

Wait, but update() calls applyFilter() which uses currentFilter. That's fine.

Let me initialize. On load, todos = load(), then renderAll().

Let me also set the initial filter aria-pressed correctly. "all" at start. I set that in HTML. Good.

Let me also think: should I use `crypto.randomUUID()`? It's available in modern browsers and secure contexts. It should be fine. But to be safe against older environments, maybe I could use a fallback. Actually, crypto.randomUUID is widely supported now. But let me add a fallback just in case to be robust.

Actually, let me use a simpler unique id approach that doesn't rely on crypto:

```javascript
let idCounter = 0;
function nextId() {
  return "todo-" + Date.now().toString(36) + "-" + (idCounter++);
}
```

Hmm, but Date.now() could collide if called rapidly. Let me combine. Actually crypto.randomUUID is cleaner and universally supported in modern browsers. Let me use it but with a fallback:

```javascript
function makeId() {
  if (typeof crypto !== "undefined" && crypto.randomUUID) {
    return crypto.randomUUID();
  }
  idCounter += 1;
  return "id-" + Date.now().toString(36) + "-" + idCounter;
}
```

That's robust.

Now, about the accessible name of the checkbox. The checkbox has no visible text label next to it (the label is for the input, not the checkbox). Wait, the `<label for="new-todo">` is for the text input, not the checkbox. The checkbox's accessible name must be exactly the todo text. Since the checkbox has no associated label element and no text content, I set `aria-label` to the todo text. That gives it an accessible name. Good.

But wait — there's a subtlety. The checkbox and the text span are siblings inside the li. The accessible name of the checkbox via aria-label is just the todo text. Good. But could the checkbox's accessible name accidentally be computed from surrounding content? With aria-label present, it takes precedence. Good.

Actually, let me reconsider: the checkbox is inside the li which contains the text span. Without aria-label, a screen reader might announce the checkbox name based on... nothing (checkboxes don't get their name from adjacent text unless labeled). So setting aria-label explicitly is correct and gives exactly the todo text.

Now, the delete button accessible name: "Delete " + todo text. I set textContent = "Delete " and aria-label = "Delete " + text. Since the button has text content "Delete " (with trailing space) plus aria-label, the aria-label takes precedence, giving "Delete <text>". Good. Actually, wait — should I even set textContent? If I set textContent to "Delete " and aria-label to "Delete <text>", the accessible name is "Delete <text>" (aria-label wins). The visible text shows "Delete ". That's fine — it's a reasonable visible label. 

Actually, let me reconsider whether to show "Delete" text visibly. The requirement only specifies the accessible name. Showing visible "Delete" text is good UX. Let me keep textContent = "Delete".

Hmm, but if textContent is "Delete" (no trailing space) and aria-label is "Delete " + text, then accessible name = "Delete <text>" which matches "Delete Buy milk". Good. Let me use textContent = "Delete" and aria-label = "Delete " + text. Actually the requirement says accessible name is "Delete " followed by text, i.e., "Delete Buy milk" (with a space between Delete and Buy). So aria-label = "Delete " + text = "Delete Buy milk". Good.

Let me double check: text = "Buy milk". aria-label = "Delete " + "Buy milk" = "Delete Buy milk". 

Now, let me reconsider the label for the text input. The requirement says a `<label for="new-todo">`. I'll put visible text "New todo" or hide it. For accessibility, a visible label is good, but it might look odd. Let me make it visually hidden but still accessible, OR show it. Actually, showing "New todo" as a visible label next to the input is fine and clear. But it might look cluttered. Let me visually hide it but keep it accessible via sr-only class. Either works for WCAG. Let me show it but style it minimally... Actually, a hidden label is cleaner visually. Let me use sr-only.

Hmm, but actually for a todo app, having a visible "New todo" label might be nice. Let me just visually hide it to keep the design clean, since the input has placeholder... wait, should I add a placeholder? The requirement doesn't mention a placeholder. A placeholder is NOT a substitute for a label. Since I have a label (hidden but accessible), that's fine. Let me keep the label sr-only and no placeholder, OR add a placeholder too. I'll keep the label sr-only.

Actually, let me reconsider. Let me make the label visible but styled as part of the form. Hmm. Let me go with sr-only for cleanliness. Actually, you know what, let me make it visible — it's clearer and avoids any confusion. Let me style it.

Wait, actually, many todo apps use a placeholder. But placeholder text has poor contrast sometimes and isn't a reliable label. Since the requirement explicitly wants a `<label for="new-todo">`, I'll include it. Let me make it sr-only to keep the design clean, which is a common accessible pattern.

Let me finalize.

One more consideration: the `<p id="count">` — I should initialize it. update() is called in renderAll, which sets it. Good.

Let me also handle the edge case where the count for 0 items: "0 items left". My code: left === 1 ? "1 item left" : left + " items left". For left=0, "0 items left". For left=1, "1 item left". For left=2, "2 items left". Good.

Now let me reconsider the filter and hidden attribute. Using `hidden` attribute hides the element. That's accessible (screen readers won't announce hidden content). Good.

Let me also make sure that when items are added, they respect the current filter. In the submit handler, I append the li then call update() which calls applyFilter(). For a new item (not done), with filter "all", it's visible. With filter "completed", it would be hidden. That's correct behavior.

Now, let me also think about whether `list.querySelectorAll("li")` in applyFilter correctly finds all lis. Yes.

Let me also reconsider: the `find` in applyFilter uses `todos.find(t => t.id === li.dataset.id)`. Since I store id on todo, this works. Good.

Let me now also think about a subtle issue: when I do `todos = todos.filter(...)` in delete and clear-completed, I reassign the todos array. The createLi function references `todo` closure, which still points to the old object. That's fine because I use todo.id for matching and li.remove() removes the DOM. Good.

Let me also double-check the `update` function order: save() first, then updateCount(), then applyFilter(). Actually order doesn't matter much, but save should reflect the current todos. Let me do save, updateCount, applyFilter.

Now let me write clean final code.

Let me reconsider the CSS for `.text` when completed — line-through and muted color. Good.

Also, I want to make sure the checkbox is large enough and clickable. width/height 1.2rem. Good.

Let me also add `:focus-visible` maybe, but `:focus` is fine and more permissive. Actually `:focus` shows focus for all focusable including mouse clicks, which some consider less ideal, but it's accessible. Let me use `:focus` for simplicity and guaranteed visibility.

Hmm, actually, using `:focus-visible` is better practice (only show focus ring when keyboard focused). But `:focus` is simpler and guarantees visibility for all. For WCAG 2.4.7 (Focus Visible), either is acceptable as long as focus indicator is visible. Let me use `:focus-visible` to be modern, but ensure there's a fallback. Actually, let me just use `:focus` to be safe and simple. It's fine.

Wait, there might be an issue: I set `outline: 3px solid var(--accent)` on focus for buttons and input. The accent is #005a9c. On white background, that's fine. Good.

Let me reconsider the body background vs card. Body bg #f5f5f5, card #fff. Text #1a1a1a. Good contrast.

Now, let me reconsider one thing about the filter buttons and contrast. Default filter button: white background, #4a4a4a text, #767676 border. Text #4a4a4a on white = 8.86:1. Good. Active filter button: #005a9c bg, white text = 7.13:1. Good.

Alright, let me also think about whether the `<h1>` text "TODO" needs contrast. It's #1a1a1a on white card. Good.

Let me write the final files.

Actually, let me reconsider the label visibility. I'll make the label sr-only. Let me define a `.visually-hidden` class or inline it. I'll put it in CSS.

Let me reconsider: Is it okay to visually hide the label? Yes, as long as it's programmatically associated via `for`. Screen readers will announce it. Good.

Let me write everything now.

For app.js, let me make sure I handle the case where localStorage has items — render them.

Let me also think: should the input keep focus after adding? Nice UX. I'll call input.focus().

Let me also consider: the form submit default action is prevented. Good.

Let me also add `autocomplete="off"` to the input — nice but optional.

Let me write final code.

Actually, one more: the requirement says "a submit button 'Add'". So the button type="submit" with text "Add". Good.

Let me also double check requirement 2: "Submitting the form adds the trimmed text as a new item at the end of `<ul id="todo-list">` and clears the input." — done. "Empty or whitespace-only text adds nothing." — handled with trim check.

Let me finalize.

Let me reconsider the structure of todos and id. I'll add id generation.

Final app.js:

```javascript
(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filters = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = loadFromStorage();
  var currentFilter = "all";
  var idCounter = 0;

  function makeId() {
    if (typeof crypto !== "undefined" && crypto.randomUUID) {
      return crypto.randomUUID();
    }
    idCounter += 1;
    return "todo-" + Date.now().toString(36) + "-" + idCounter;
  }

  function loadFromStorage() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(
          function (t) {
            return t && typeof t === "object" && typeof t.text === "string";
          }
        )
        .map(function (t) {
          return { id: makeId(), text: t.text, done: Boolean(t.done) };
        });
    } catch (e) {
      return [];
    }
  }

  function saveToStorage() {
    try {
      localStorage.setItem(
        STORAGE_KEY,
        JSON.stringify(todos.map(function (t) {
          return { text: t.text, done: t.done };
        }))
      );
    } catch (e) {
      /* ignore */
    }
  }

  function createItem(todo) {
    var li = document.createElement("li");
    li.dataset.id = todo.id;

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = todo.done;
    checkbox.setAttribute("aria-label", todo.text);

    checkbox.addEventListener("change", function () {
      todo.done = checkbox.checked;
      li.classList.toggle("completed", checkbox.checked);
      refresh();
    });

    var text = document.createElement("span");
    text.className = "text";
    text.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);

    deleteBtn.addEventListener("click", function () {
      todos = todos.filter(function (t) {
        return t.id !== todo.id;
      });
      li.remove();
      refresh();
    });

    li.appendChild(checkbox);
    li.appendChild(text);
    li.appendChild(deleteBtn);

    if (todo.done) {
      li.classList.add("completed");
    }

    return li;
  }

  function refresh() {
    saveToStorage();
    updateCount();
    applyFilter();
  }

  function updateCount() {
    var left = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function applyFilter() {
    var items = list.querySelectorAll("li");
    Array.prototype.forEach.call(items, function (li) {
      var todo = todos.find(function (t) {
        return t.id === li.dataset.id;
      });
      if (!todo) {
        li.hidden = true;
        return;
      }
      if (currentFilter === "active") {
        li.hidden = todo.done;
      } else if (currentFilter === "completed") {
        li.hidden = !todo.done;
      } else {
        li.hidden = false;
      }
    });
  }

  function addItem(text) {
    text = text.trim();
    if (!text) return;
    var todo = { id: makeId(), text: text, done: false };
    todos.push(todo);
    list.appendChild(createItem(todo));
    input.value = "";
    refresh();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    addItem(input.value);
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    var btn = e.target.closest
      ? e.target.closest("button[data-filter]")
      : null;
    if (!btn) return;
    currentFilter = btn.dataset.filter;
    var buttons = filters.querySelectorAll("button");
    Array.prototype.forEach.call(buttons, function (b) {
      b.setAttribute(
        "aria-pressed",
        b === btn ? "true" : "false"
      );
    });
    applyFilter();
  });

  clearCompletedBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    var completed = list.querySelectorAll("li.completed");
    Array.prototype.forEach.call(completed, function (li) {
      li.remove();
    });
    refresh();
  });

  function render() {
    list.textContent = "";
    todos.forEach(function (todo) {
      list.appendChild(createItem(todo));
    });
    refresh();
  }

  render();
})();
```

Wait, there's an issue with `e.target.closest`. If someone clicks directly on a button, e.target is the button. closest works. If they click on a button's child (none here), closest still works. Good. But `e.target.closest` — closest is supported in all modern browsers. Fine. But to be safe, let me guard. Actually I already guard with ternary. But `closest` is universally supported now. Let me simplify to just use closest. Actually the guard is fine.

Hmm, `e.target.closest ? ... : null` — if e.target is not an element (e.g., text node), closest might not exist. The guard handles it. Good.

Now, `list.textContent = ""` clears the list. Good. Actually I should use `list.innerHTML = ""` or `list.textContent = ""`. textContent is safer (no HTML injection). Good.

Let me double check the count element update. Initially todos empty, left=0, "0 items left". Good.

Now let me reconsider: in render(), I call refresh() which calls applyFilter(). At that point currentFilter is "all", so all

Time is up. Stop thinking and write the final answer now.