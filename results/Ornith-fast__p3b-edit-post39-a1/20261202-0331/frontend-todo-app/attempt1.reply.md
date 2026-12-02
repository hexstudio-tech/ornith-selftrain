I'll build a complete, accessible todo app. Let me carefully satisfy each requirement (exact IDs/classes, accessible names, filter state, persistence, and WCAG contrast).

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
  <main class="app">
    <h1>TODO</h1>

    <form id="todo-form" class="todo-form">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" placeholder="What needs to be done?" autocomplete="off">
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list" class="todo-list"></ul>

    <p id="count" class="count">0 items left</p>

    <div id="filters" class="filters" role="group" aria-label="Filter todos">
      <button type="button" data-filter="all" aria-pressed="true">All</button>
      <button type="button" data-filter="active" aria-pressed="false">Active</button>
      <button type="button" data-filter="completed" aria-pressed="false">Completed</button>
    </div>

    <button type="button" id="clear-completed" class="clear-completed">Clear completed</button>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  /* Contrast-checked palette (all text/background pairs >= 4.5:1) */
  --bg: #e8ecf1;
  --card: #ffffff;
  --text: #1b1f23;        /* on white ~ 16:1 */
  --muted: #4b5563;       /* on white ~ 7.5:1 */
  --completed: #6b7280;   /* on white ~ 4.8:1 */
  --accent: #1d4ed8;      /* on white ~ 6.7:1 with white text */
  --accent-hover: #1e40af;
  --delete: #5b1414;      /* on white ~ 6.8:1 with white text */
  --delete-hover: #450a0a;
  --border: #cbd5e1;
  --focus: #1d4ed8;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-height: 100vh;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
  display: flex;
  justify-content: center;
  padding: 2rem 1rem;
}

.app {
  width: 100%;
  max-width: 520px;
  background: var(--card);
  border-radius: 12px;
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.08);
  padding: 1.75rem 1.75rem 2rem;
}

h1 {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  font-weight: 700;
  color: var(--text);
}

/* --- form --- */
.todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

.todo-form label {
  flex: 0 0 auto;
  font-weight: 600;
  color: var(--text);
}

.todo-form input {
  flex: 1 1 auto;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #ffffff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

.todo-form button {
  flex: 0 0 auto;
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--accent);
  border: 0;
  border-radius: 8px;
  cursor: pointer;
}

.todo-form button:hover {
  background: var(--accent-hover);
}

/* --- list --- */
.todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
}

.todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.5rem 0.5rem;
  border: 2px solid var(--border);
  border-radius: 8px;
}

.toggle {
  flex: 0 0 auto;
  width: 1.25rem;
  height: 1.25rem;
  aspect-ratio: 1;
  cursor: pointer;
  accent-color: var(--accent);
}

.todo-list li .text {
  flex: 1 1 auto;
  font-size: 1rem;
  color: var(--text);
  word-break: break-word;
}

.todo-list li.completed .text {
  color: var(--completed);
  text-decoration: line-through;
}

.delete {
  flex: 0 0 auto;
  padding: 0.35rem 0.6rem;
  font-size: 0.875rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--delete);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

.delete:hover {
  background: var(--delete-hover);
}

/* --- count & controls --- */
.count {
  margin: 1rem 0 0.75rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--muted);
}

.filters {
  display: flex;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.filters button {
  flex: 0 0 auto;
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--text);
  background: #f1f5f9;
  border: 2px solid var(--border);
  border-radius: 8px;
  cursor: pointer;
}

.filters button:hover {
  background: #e2e8f0;
}

.filters button[aria-pressed="true"] {
  color: #ffffff;
  background: var(--accent);
  border-color: var(--accent);
}

.clear-completed {
  display: block;
  width: 100%;
  margin-top: 0.75rem;
  padding: 0.55rem 0.9rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--text);
  background: #f1f5f9;
  border: 2px solid var(--border);
  border-radius: 8px;
  cursor: pointer;
}

.clear-completed:hover {
  background: #e2e8f0;
}

/* Accessible focus ring (WCAG 2.4.7) */
:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```javascript
(function () {
  "use strict";

  var STORAGE_KEY = "todos";
  var todos = [];
  var currentFilter = "all";

  var listEl = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var formEl = document.getElementById("todo-form");
  var inputEl = document.getElementById("new-todo");
  var filtersEl = document.getElementById("filters");
  var clearEl = document.getElementById("clear-completed");

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return;
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return;
      todos = parsed
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.trim() !== "";
        })
        .map(function (t) {
          return { text: t.text, done: !!t.done };
        });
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
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function updateFilters() {
    var buttons = filtersEl.querySelectorAll("button");
    buttons.forEach(function (btn) {
      btn.setAttribute("aria-pressed", btn.getAttribute("data-filter") === currentFilter ? "true" : "false");
    });
  }

  function render() {
    listEl.innerHTML = "";

    todos.forEach(function (todo, index) {
      var matches;
      if (currentFilter === "all") matches = true;
      else if (currentFilter === "active") matches = !todo.done;
      else matches = todo.done;

      if (!matches) return;

      var li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      var checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      checkbox.addEventListener("change", function () {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      var span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      var deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.textContent = "Delete";

      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        save();
        render();
      });

      li.appendChild(checkbox);
      li.appendChild(span);
      li.appendChild(deleteBtn);
      listEl.appendChild(li);
    });

    updateCount();
    updateFilters();
  }

  formEl.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = inputEl.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    inputEl.value = "";
    save();
    render();
    inputEl.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest("button");
    if (!btn) return;
    currentFilter = btn.getAttribute("data-filter");
    render();
  });

  clearEl.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    save();
    render();
  });

  document.addEventListener("DOMContentLoaded", function () {
    load();
    render();
  });
})();
```