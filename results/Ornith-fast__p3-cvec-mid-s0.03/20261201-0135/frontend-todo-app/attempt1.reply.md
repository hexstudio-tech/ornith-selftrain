Here are the complete files implementing the todo-list app.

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
      <label for="new-todo">Add a new task</label>
      <div class="input-row">
        <input id="new-todo" type="text" autocomplete="off" required>
        <button type="submit">Add</button>
      </div>
    </form>

    <ul id="todo-list"></ul>

    <p id="count" aria-live="polite">0 items left</p>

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

style.css
```css
:root {
  --bg: #eef1f4;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --accent: #0b3d58;
  --accent-text: #ffffff;
  --danger: #b3261e;
  --danger-hover: #8f1d16;
  --border: #c7ced4;
  --focus: #0b5cad;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-height: 100vh;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  display: flex;
  justify-content: center;
  padding: 2rem 1rem;
}

main {
  width: 100%;
  max-width: 480px;
  background: var(--card);
  border-radius: 12px;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.12);
  padding: 1.75rem;
}

h1 {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  text-align: center;
  letter-spacing: 0.08em;
}

#todo-form {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  margin-bottom: 1.25rem;
}

#todo-form > label {
  font-weight: 600;
  font-size: 0.95rem;
  color: var(--text);
}

.input-row {
  display: flex;
  gap: 0.5rem;
}

#new-todo {
  flex: 1;
  min-width: 0;
  padding: 0.7rem 0.8rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

#new-todo::placeholder {
  color: var(--muted);
}

#new-todo:focus {
  outline: none;
  border-color: var(--focus);
  box-shadow: 0 0 0 3px rgba(11, 92, 172, 0.35);
}

#todo-form button {
  padding: 0.7rem 1.2rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 8px;
  cursor: pointer;
}

#todo-form button:hover {
  background: #083147;
}

#todo-form button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 1rem;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.7rem;
  padding: 0.5rem 0.4rem;
  border-bottom: 1px solid var(--border);
}

#todo-list li.hidden {
  display: none;
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: 0 0 auto;
  cursor: pointer;
  accent-color: var(--accent);
}

.toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.text {
  flex: 1;
  min-width: 0;
  word-break: break-word;
}

li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

.delete {
  flex: 0 0 auto;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--danger);
  background: #fff;
  border: 2px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger);
  color: #fff;
}

.delete:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#count {
  margin: 0 0 1rem;
  font-size: 0.95rem;
  color: var(--text);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  flex: 1;
  padding: 0.6rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--accent);
  border-radius: 8px;
  cursor: pointer;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
}

#filters button:hover {
  background: #e8f0f5;
}

#filters button[aria-pressed="true"]:hover {
  background: #083147;
}

#filters button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 0.65rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent);
  background: #fff;
  border: 2px solid var(--accent);
  border-radius: 8px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #e8f0f5;
}

#clear-completed:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```javascript
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  const filterButtons = {
    all: filtersEl.querySelector('button[data-filter="all"]'),
    active: filtersEl.querySelector('button[data-filter="active"]'),
    completed: filtersEl.querySelector('button[data-filter="completed"]'),
  };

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
          return t && typeof t.text === "string" && t.text.trim() !== "";
        })
        .map(function (t) {
          return { text: t.text, done: !!t.done };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {}
  }

  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      let visible = true;
      if (currentFilter === "active" && todo.done) visible = false;
      if (currentFilter === "completed" && !todo.done) visible = false;
      if (!visible) li.classList.add("hidden");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        save();
        render();
      });

      li.append(checkbox, span, deleteBtn);
      list.appendChild(li);
    });

    const remaining = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent = remaining === 1 ? "1 item left" : remaining + " items left";

    const hasCompleted = todos.some(function (t) {
      return t.done;
    });
    clearBtn.style.display = hasCompleted ? "" : "none";
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    save();
    render();
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    const btn = e.target.closest("button");
    if (!btn) return;
    const filter = btn.getAttribute("data-filter");
    if (filter && filterButtons[filter]) {
      currentFilter = filter;
      for (const key of Object.keys(filterButtons)) {
        filterButtons[key].setAttribute("aria-pressed", key === filter ? "true" : "false");
      }
      render();
    }
  });

  clearBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    save();
    render();
  });

  render();
})();
```