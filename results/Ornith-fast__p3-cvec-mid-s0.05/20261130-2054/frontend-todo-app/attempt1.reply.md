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
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" autocomplete="off" placeholder="What needs to be done?" required>
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count">0 items left</p>

    <div class="controls">
      <div id="filters">
        <button data-filter="all" aria-pressed="true">All</button>
        <button data-filter="active" aria-pressed="false">Active</button>
        <button data-filter="completed" aria-pressed="false">Completed</button>
      </div>
      <button id="clear-completed">Clear completed</button>
    </div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #f0f2f5;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #595959;
  --border: #c7ccd1;
  --primary: #2d6cdf;
  --primary-hover: #2560b8;
  --danger: #b3261e;
  --danger-hover: #911d17;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  min-height: 100vh;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  display: flex;
  justify-content: center;
  padding: 32px 16px;
}

main {
  width: 100%;
  max-width: 480px;
  background: var(--card);
  border-radius: 12px;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.12);
  padding: 24px;
}

h1 {
  text-align: center;
  margin: 0 0 20px;
  font-size: 1.75rem;
  letter-spacing: 0.5px;
}

/* Form */
form {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

label {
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

input#new-todo {
  flex: 1;
  padding: 10px 12px;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

input#new-todo:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 3px rgba(45, 108, 223, 0.35);
}

button {
  cursor: pointer;
  font: inherit;
}

form button[type="submit"] {
  padding: 10px 18px;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--primary);
  border: none;
  border-radius: 8px;
}

form button[type="submit"]:hover { background: var(--primary-hover); }

form button[type="submit"]:focus-visible {
  outline: 3px solid rgba(45, 108, 223, 0.6);
  outline-offset: 2px;
}

/* List */
ul#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

li {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  border: 2px solid var(--border);
  border-radius: 8px;
}

li .toggle {
  width: 20px;
  height: 20px;
  flex: none;
  accent-color: var(--primary);
  cursor: pointer;
}

li .text {
  flex: 1;
  word-break: break-word;
}

li.completed .text {
  color: var(--muted);
  text-decoration: line-through;
}

li.hidden { display: none; }

button.delete {
  padding: 6px 10px;
  font-weight: 600;
  color: var(--danger);
  background: transparent;
  border: 2px solid var(--danger);
  border-radius: 8px;
}

button.delete:hover { background: var(--danger-hover); color: #fff; }

button.delete:focus-visible {
  outline: 3px solid rgba(179, 38, 30, 0.6);
  outline-offset: 2px;
}

/* Count */
#count {
  font-size: 0.95rem;
  color: var(--text);
  margin: 0 0 16px;
}

/* Controls */
.controls {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
}

#filters {
  display: flex;
  gap: 8px;
}

#filters button {
  padding: 8px 14px;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

#filters button:hover { border-color: var(--primary); }

#filters button[aria-pressed="true"] {
  color: #fff;
  background: var(--primary);
  border-color: var(--primary);
}

#filters button[aria-pressed="true"]:hover {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

#filters button:focus-visible {
  outline: 3px solid rgba(45, 108, 223, 0.6);
  outline-offset: 2px;
}

#clear-completed {
  padding: 8px 14px;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

#clear-completed:hover { border-color: var(--danger); color: var(--danger); }

#clear-completed:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

#clear-completed:focus-visible {
  outline: 3px solid rgba(45, 108, 223, 0.6);
  outline-offset: 2px;
}
```

app.js
```javascript
const STORAGE_KEY = "todos";

const form = document.getElementById("todo-form");
const input = document.getElementById("new-todo");
const list = document.getElementById("todo-list");
const countEl = document.getElementById("count");
const filtersEl = document.getElementById("filters");
const clearBtn = document.getElementById("clear-completed");

let todos = load();
let filter = "all";

function load() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const data = JSON.parse(raw);
    if (!Array.isArray(data)) return [];
    return data
      .filter((t) => t && typeof t.text === "string" && t.text.trim() !== "")
      .map((t) => ({ text: t.text, done: Boolean(t.done) }));
  } catch (e) {
    return [];
  }
}

function save() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  } catch (e) {
    /* storage may be unavailable; ignore */
  }
}

function update() {
  save();
  updateCount();
  clearBtn.disabled = !todos.some((t) => t.done);
}

function updateCount() {
  const left = todos.filter((t) => !t.done).length;
  if (left === 0) countEl.textContent = "0 items left";
  else if (left === 1) countEl.textContent = "1 item left";
  else countEl.textContent = left + " items left";
}

function render() {
  list.innerHTML = "";

  todos.forEach((todo, index) => {
    const li = document.createElement("li");
    if (todo.done) li.classList.add("completed");

    const toggle = document.createElement("input");
    toggle.type = "checkbox";
    toggle.className = "toggle";
    toggle.checked = todo.done;
    toggle.setAttribute("aria-label", todo.text);
    toggle.addEventListener("change", () => {
      todos[index].done = toggle.checked;
      li.classList.toggle("completed", toggle.checked);
      update();
    });

    const span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    const del = document.createElement("button");
    del.className = "delete";
    del.textContent = "Delete " + todo.text;
    del.setAttribute("aria-label", "Delete " + todo.text);
    del.addEventListener("click", () => {
      todos.splice(index, 1);
      render();
      update();
    });

    li.append(toggle, span, del);
    list.appendChild(li);
  });

  applyFilter();
  update();
}

function applyFilter() {
  list.querySelectorAll("li").forEach((li) => {
    const done = li.classList.contains("completed");
    let show;
    if (filter === "all") show = true;
    else if (filter === "active") show = !done;
    else show = done;
    li.classList.toggle("hidden", !show);
  });
}

filtersEl.addEventListener("click", (e) => {
  const btn = e.target.closest("button");
  if (!btn || !btn.dataset.filter) return;
  filter = btn.dataset.filter;
  filtersEl.querySelectorAll("button").forEach((b) => {
    b.setAttribute("aria-pressed", b === btn ? "true" : "false");
  });
  applyFilter();
});

clearBtn.addEventListener("click", () => {
  todos = todos.filter((t) => !t.done);
  render();
});

form.addEventListener("submit", (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  todos.push({ text, done: false });
  input.value = "";
  render();
});

render();
```