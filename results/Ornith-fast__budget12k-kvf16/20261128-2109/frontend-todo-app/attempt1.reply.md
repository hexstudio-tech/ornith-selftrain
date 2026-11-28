I'll implement a complete, accessible todo app. I'll manage state in a plain array, render from that state (which makes filtering, counting, and persistence clean), and use high-contrast colors.

index.html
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
      <label for="new-todo">Add a new todo</label>
      <input id="new-todo" type="text" autocomplete="off" required>
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count">0 items left</p>

    <div id="filters" aria-label="Filter todos">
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

style.css
```css
:root {
  --bg: #f4f4f4;
  --card: #ffffff;
  --text: #1a1a1a;      /* ~15:1 on white */
  --muted: #444444;     /* ~7.5:1 on white */
  --border: #b3b3b3;    /* usable borders */
  --accent: #235c94;    /* white text on this ~5.6:1 */
  --accent-dark: #1a4572;
  --danger: #a5281d;    /* ~5.9:1 on white */
}

* { box-sizing: border-box; }

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 0 auto;
  background: var(--card);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  text-align: center;
  letter-spacing: 0.08em;
}

/* Visually hidden but available to assistive tech */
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

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#new-todo {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 4px;
}

#new-todo:focus,
.toggle:focus,
button:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

#todo-form button[type="submit"] {
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--accent);
  border: 0;
  border-radius: 4px;
  cursor: pointer;
}

#todo-form button[type="submit"]:hover {
  background: var(--accent-dark);
}

#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
  border-top: 1px solid var(--border);
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid #dddddd;
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: none;
  cursor: pointer;
}

.text {
  flex: 1;
  word-break: break-word;
}

li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

.delete {
  flex: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0.35rem 0.55rem;
  color: var(--danger);
  background: transparent;
  border: 1px solid var(--danger);
  border-radius: 4px;
  cursor: pointer;
  line-height: 1;
}

.delete svg {
  display: block;
}

.delete:hover {
  background: var(--danger);
  color: #ffffff;
}

#count {
  margin: 1rem 0 0.5rem;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 0.75rem;
}

#filters button {
  flex: 1;
  padding: 0.5rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #eeeeee;
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#filters button:hover {
  background: #e2e2e2;
}

#filters button[aria-pressed="true"] {
  color: #ffffff;
  background: var(--accent);
  border-color: var(--accent);
  font-weight: 600;
}

#filters button[aria-pressed="true"]:hover {
  background: var(--accent-dark);
}

#clear-completed {
  width: 100%;
  padding: 0.5rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #eeeeee;
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #e2e2e2;
}
```

app.js
```js
"use strict";

const STORAGE_KEY = "todos";

const form = document.getElementById("todo-form");
const input = document.getElementById("new-todo");
const list = document.getElementById("todo-list");
const countEl = document.getElementById("count");
const filtersEl = document.getElementById("filters");
const clearCompletedBtn = document.getElementById("clear-completed");

let todos = loadTodos();
let currentFilter = "all";

function loadTodos() {
  let raw = "";
  try {
    raw = localStorage.getItem(STORAGE_KEY) || "";
  } catch (err) {
    return [];
  }
  if (!raw) return [];

  let parsed;
  try {
    parsed = JSON.parse(raw);
  } catch (err) {
    return [];
  }
  if (!Array.isArray(parsed)) return [];

  return parsed
    .filter((item) => item && typeof item.text === "string" && item.text.trim().length > 0)
    .map((item) => ({ text: item.text, done: !!item.done }));
}

function saveTodos() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  } catch (err) {
    /* ignore persistence write errors */
  }
}

function addTodo(text) {
  todos.push({ text, done: false });
  saveTodos();
  render();
}

function toggleTodo(index) {
  todos[index].done = !todos[index].done;
  saveTodos();
  render();
}

function deleteTodo(index) {
  todos.splice(index, 1);
  saveTodos();
  render();
}

function clearCompleted() {
  todos = todos.filter((todo) => !todo.done);
  saveTodos();
  render();
}

function setFilter(filter) {
  currentFilter = filter;
  render();
}

function render() {
  list.textContent = "";

  todos.forEach((todo, index) => {
    const isComplete = todo.done;
    const matchesFilter =
      currentFilter === "all" ||
      (currentFilter === "active" && !isComplete) ||
      (currentFilter === "completed" && isComplete);

    const li = document.createElement("li");
    if (isComplete) li.classList.add("completed");
    if (!matchesFilter) li.hidden = true;

    const toggle = document.createElement("input");
    toggle.type = "checkbox";
    toggle.className = "toggle";
    toggle.checked = isComplete;
    toggle.setAttribute("aria-label", todo.text);
    toggle.addEventListener("change", () => toggleTodo(index));

    const text = document.createElement("span");
    text.className = "text";
    text.textContent = todo.text;

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.innerHTML =
      '<svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" focusable="false" fill="currentColor">' +
      '<path d="M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"></path>' +
      "</svg>";
    deleteBtn.addEventListener("click", () => deleteTodo(index));

    li.append(toggle, text, deleteBtn);
    list.append(li);
  });

  const left = todos.reduce((n, todo) => (todo.done ? n : n + 1), 0);
  countEl.textContent = left === 1 ? "1 item left" : left + " items left";

  filtersEl.querySelectorAll("button").forEach((btn) => {
    btn.setAttribute(
      "aria-pressed",
      btn.dataset.filter === currentFilter ? "true" : "false"
    );
  });
}

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  addTodo(text);
  input.value = "";
  input.focus();
});

filtersEl.addEventListener("click", (event) => {
  const btn = event.target.closest("button[data-filter]");
  if (!btn) return;
  setFilter(btn.dataset.filter);
});

clearCompletedBtn.addEventListener("click", clearCompleted);

render();
```

Notes on how the requirements are met:
- **State-driven rendering** (`render()`) rebuilds the `<ul>` from the `todos` array on every change, keeping DOM, filter visibility, count, and `aria-pressed` state in sync.
- **Accessible names**: checkbox uses `aria-label` = exact text; delete button uses `aria-label` = `"Delete " + text` (its SVG icon is `aria-hidden`, so it doesn't pollute the name).
- **Filtering** uses the `hidden` attribute so non-matching items are not visible; count only reflects non-completed items regardless of filter.
- **Persistence** stores `[{text, done}, ...]` under `"todos"` after every mutation and restores/validates it on load.
- **Contrast**: text `#1a1a1a`/`#444` on white (>4.5:1), accent button white text ~5.6:1, danger ~5.9:1, plus a visible `:focus` outline for keyboard users.