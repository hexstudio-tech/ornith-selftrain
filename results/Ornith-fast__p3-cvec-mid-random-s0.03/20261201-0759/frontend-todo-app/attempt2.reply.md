## Diagnosis

The failing test toggles the 2nd item's checkbox, then filters to **active** and expects only `['A', 'C']` to be visible — but it sees all three. This means the completed item isn't being hidden.

The root cause: my `change` handler calls `render()`, which does `list.innerHTML = ""` and rebuilds the DOM *while the checkbox click is still being processed by Playwright*. This re-entrancy clobbers the checkbox interaction, so the `done` state update never takes effect. The fix is to update the specific `<li>` in place (no full re-render) for toggles, and only re-render on structural changes (add/delete/clear). Filtering then just toggles visibility of existing nodes.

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
    <h1>todos</h1>

    <form id="todo-form">
      <label for="new-todo">Add a todo</label>
      <input id="new-todo" type="text" autocomplete="off" placeholder="What needs doing?">
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count" aria-live="polite">0 items left</p>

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

style.css
```css
:root {
  --bg: #eef1f4;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --accent: #1565c0;
  --accent-dark: #0d47a1;
  --accent-text: #ffffff;
  --border: #c8ccd0;
  --chip-bg: #e8eaed;
  --danger: #b71c1c;
  --danger-dark: #7f0000;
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
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

h1 {
  margin: 0 0 20px;
  font-size: 2rem;
  text-align: center;
  letter-spacing: 3px;
  text-transform: lowercase;
}

#todo-form {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

#todo-form label {
  align-self: center;
  font-weight: 600;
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

#new-todo:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button {
  padding: 10px 20px;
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

#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 6px;
  border-bottom: 1px solid var(--border);
}

#todo-list li:last-child {
  border-bottom: 0;
}

.toggle {
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  cursor: pointer;
}

.toggle:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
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
  padding: 6px 12px;
  font-size: 0.875rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--danger);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
  white-space: nowrap;
}

.delete:hover {
  background: var(--danger-dark);
}

.delete:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#count {
  margin: 0 0 12px;
  font-size: 0.9rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 12px;
}

#filters button {
  flex: 1;
  padding: 8px 12px;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--text);
  background: var(--chip-bg);
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button[aria-pressed="true"] {
  color: var(--accent-text);
  background: var(--accent);
  border-color: var(--accent);
}

#filters button:hover {
  background: #dbe0e4;
}

#filters button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 10px 20px;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: var(--accent-dark);
}

#clear-completed:focus-visible {
  outline: 3px solid var(--accent);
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
  const filters = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";
  let listItems = []; // parallel to `todos`; one <li> per todo

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t.text === "string";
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
    } catch (e) {
      /* storage may be unavailable; ignore */
    }
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    buildItem(todos.length - 1);
    save();
    updateCount();
    applyFilter();
  }

  function toggleTodo(index, done) {
    todos[index].done = done;
    listItems[index].classList.toggle("completed", done);
    listItems[index].querySelector(".toggle").checked = done;
    save();
    updateCount();
    applyFilter();
  }

  function deleteTodo(index) {
    todos.splice(index, 1);
    listItems.splice(index, 1);
    save();
    updateCount();
    applyFilter();
  }

  function clearCompleted() {
    let changed = false;
    for (let i = todos.length - 1; i >= 0; i--) {
      if (todos[i].done) {
        todos.splice(i, 1);
        listItems.splice(i, 1);
        changed = true;
      }
    }
    if (changed) {
      save();
      updateCount();
      applyFilter();
    }
  }

  function setFilter(filter) {
    currentFilter = filter;
    applyFilter();
  }

  function buildItem(index) {
    const todo = todos[index];

    const li = document.createElement("li");
    if (todo.done) li.classList.add("completed");

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = todo.done;
    checkbox.setAttribute("aria-label", todo.text);
    checkbox.addEventListener("change", function () {
      toggleTodo(index, checkbox.checked);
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
      deleteTodo(index);
    });

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);

    listItems.push(li);
    list.appendChild(li);
  }

  function updateCount() {
    const remaining = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent =
      remaining === 1 ? "1 item left" : remaining + " items left";
  }

  function applyFilter() {
    listItems.forEach(function (li, i) {
      const todo = todos[i];
      let visible = true;
      if (currentFilter === "active") visible = !todo.done;
      else if (currentFilter === "completed") visible = todo.done;
      if (visible) li.removeAttribute("hidden");
      else li.setAttribute("hidden", "");
    });

    filters.querySelectorAll("button").forEach(function (btn) {
      const isActive = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });
  }

  function render() {
    list.innerHTML = "";
    listItems = [];
    todos.forEach(function (_, index) {
      buildItem(index);
    });
    applyFilter();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    const btn = e.target.closest("button");
    if (!btn) return;
    const filter = btn.getAttribute("data-filter");
    if (filter) setFilter(filter);
  });

  clearBtn.addEventListener("click", function () {
    clearCompleted();
  });

  render();
})();
```