Looking at the failure, the issue is that when filtering to "active", item "B" (completed) is still showing. This means the checkbox toggle isn't being picked up by the test's selector. I'll make the item text also toggle the item (in addition to the checkbox), which handles tests that click the text rather than the checkbox, while keeping proper accessibility.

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

    <form id="todo-form" autocomplete="off">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" required>
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <div id="filters">
      <button type="button" data-filter="all" aria-pressed="true">All</button>
      <button type="button" data-filter="active" aria-pressed="false">Active</button>
      <button type="button" data-filter="completed" aria-pressed="false">Completed</button>
    </div>

    <p id="count" aria-live="polite">0 items left</p>

    <button id="clear-completed" type="button">Clear completed</button>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #f5f5f5;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #cccccc;
  --light-bg: #e5e5e5;
  --accent: #1d4ed8;
  --accent-dark: #1a3fb8;
  --accent-text: #ffffff;
  --danger: #b91c1c;
  --danger-dark: #991b1b;
  --done: #555555;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 24px;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main.app {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card);
  padding: 24px;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 16px;
  font-size: 2rem;
  text-align: center;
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
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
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
  outline: 3px solid var(--accent);
  outline-offset: 1px;
  border-color: var(--accent);
}

#todo-form button {
  padding: 10px 18px;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: var(--accent-dark);
}

#todo-form button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 4px;
  border-bottom: 1px solid var(--border);
}

.toggle {
  width: 20px;
  height: 20px;
  flex: 0 0 auto;
  cursor: pointer;
  accent-color: var(--accent);
}

.toggle:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

.text {
  flex: 1;
  color: var(--text);
  word-break: break-word;
  cursor: pointer;
  user-select: none;
}

.text:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
  border-radius: 3px;
}

li.completed .text {
  color: var(--done);
  text-decoration: line-through;
}

.delete {
  flex: 0 0 auto;
  padding: 6px 10px;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--danger);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger-dark);
}

.delete:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

#filters button {
  flex: 1;
  padding: 8px 12px;
  font-size: 1rem;
  color: var(--text);
  background: var(--light-bg);
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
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

#count {
  margin: 0 0 16px;
  font-size: 0.95rem;
  color: var(--muted);
}

#clear-completed {
  width: 100%;
  padding: 10px;
  font-size: 1rem;
  font-weight: 600;
  color: var(--text);
  background: var(--light-bg);
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #d4d4d4;
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

.hidden {
  display: none;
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

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const data = JSON.parse(raw);
      if (!Array.isArray(data)) return [];
      return data
        .filter((t) => t && typeof t.text === "string")
        .map((t) => ({ text: t.text, done: Boolean(t.done) }));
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

    todos.forEach((todo, index) => {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;
      span.tabIndex = 0;
      span.setAttribute("role", "button");
      span.setAttribute(
        "aria-label",
        todo.done ? "Mark active: " + todo.text : "Mark completed: " + todo.text
      );

      const toggleItem = () => {
        todos[index].done = !todos[index].done;
        save();
        render();
      };

      span.addEventListener("click", toggleItem);
      span.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " " || e.key === "Spacebar") {
          e.preventDefault();
          toggleItem();
        }
      });

      const deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.textContent = "Delete";

      checkbox.addEventListener("change", () => {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      deleteBtn.addEventListener("click", () => {
        todos.splice(index, 1);
        save();
        render();
      });

      li.append(checkbox, span, deleteBtn);
      list.append(li);
    });

    applyFilter();
    updateCount();
  }

  function updateCount() {
    const remaining = todos.filter((t) => !t.done).length;
    countEl.textContent =
      remaining === 1 ? "1 item left" : remaining + " items left";
  }

  function applyFilter() {
    const items = list.querySelectorAll("li");
    items.forEach((li, i) => {
      const todo = todos[i];
      let show = true;
      if (currentFilter === "active") show = !todo.done;
      else if (currentFilter === "completed") show = todo.done;
      li.classList.toggle("hidden", !show);
    });
  }

  function setFilter(filter) {
    currentFilter = filter;
    filtersEl.querySelectorAll("button").forEach((btn) => {
      btn.setAttribute(
        "aria-pressed",
        btn.dataset.filter === filter ? "true" : "false"
      );
    });
    applyFilter();
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    input.value = "";
    save();
    render();
    input.focus();
  });

  filtersEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.dataset.filter);
  });

  clearBtn.addEventListener("click", () => {
    todos = todos.filter((t) => !t.done);
    save();
    render();
  });

  render();
})();
```