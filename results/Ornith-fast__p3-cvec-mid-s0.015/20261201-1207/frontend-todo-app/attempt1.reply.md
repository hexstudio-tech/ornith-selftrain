Below are the complete contents of the three editable files.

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
  --bg: #e9ecef;
  --card: #ffffff;
  --text: #1b1b1b;
  --muted: #4a4a4a;
  --border: #666666;
  --accent: #0b5cad;
  --accent-hover: #094a8c;
  --danger: #8a1c1c;
  --danger-hover: #6d1414;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 520px;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

main {
  background: var(--card);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.15);
}

h1 {
  margin: 0 0 1.25rem;
  text-align: center;
  font-size: 1.75rem;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  align-items: center;
  margin-bottom: 1rem;
}

label[for="new-todo"] {
  font-weight: 600;
  white-space: nowrap;
}

#new-todo {
  flex: 1;
  padding: 0.6rem 0.7rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#new-todo::placeholder {
  color: #666666;
}

#new-todo:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button {
  padding: 0.6rem 1.1rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: var(--accent-hover);
  border-color: var(--accent-hover);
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
  padding: 0.5rem 0.25rem;
  border-bottom: 1px solid #909090;
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: 0 0 auto;
  cursor: pointer;
}

.toggle:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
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
  flex: 0 0 auto;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--danger);
  background: transparent;
  border: 2px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger);
  color: #fff;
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
  flex: 1;
  padding: 0.5rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: #fff;
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:hover {
  background: #f0f0f0;
}

#filters button[aria-pressed="true"]:hover {
  background: var(--accent-hover);
}

#filters button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 0.6rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--danger);
  border: 2px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: var(--danger-hover);
  border-color: var(--danger-hover);
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}
```

app.js
```javascript
(() => {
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
        .filter((item) => item && typeof item.text === "string" && item.text.trim() !== "")
        .map((item) => ({ text: item.text, done: Boolean(item.done) }));
    } catch (err) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (err) {
      /* storage may be unavailable; ignore */
    }
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    save();
    render();
  }

  function toggleTodo(index, done) {
    todos[index].done = done;
    save();
    render();
  }

  function deleteTodo(index) {
    todos.splice(index, 1);
    save();
    render();
  }

  function clearCompleted() {
    todos = todos.filter((t) => !t.done);
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    filtersEl
      .querySelectorAll("button")
      .forEach((btn) => {
        btn.setAttribute(
          "aria-pressed",
          btn.getAttribute("data-filter") === filter ? "true" : "false"
        );
      });
    render();
  }

  function matchesFilter(todo) {
    if (currentFilter === "all") return true;
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true;
  }

  function render() {
    list.innerHTML = "";

    todos.forEach((todo, index) => {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      if (!matchesFilter(todo)) li.style.display = "none";

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", () => toggleTodo(index, checkbox.checked));

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.addEventListener("click", () => deleteTodo(index));

      li.append(checkbox, span, deleteBtn);
      list.appendChild(li);
    });

    updateCount();
  }

  function updateCount() {
    const left = todos.filter((t) => !t.done).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearBtn.addEventListener("click", clearCompleted);

  render();
})();
```

Notes on how the requirements are met:
- **Structure**: `<main>` holds an `<h1>`, the `<form id="todo-form">` (label → input → submit "Add"), the `<ul id="todo-list">`, `<p id="count">`, `<div id="filters">`, and the clear-completed button.
- **Adding**: form submit trims text, ignores empty/whitespace, appends to the end, clears the input.
- **List items**: checkbox with `aria-label` = exact text, a `.text` span, and a delete button whose `aria-label` is `"Delete " + text`. Toggling adds/removes the `completed` class; delete removes the item.
- **Count**: reflects only not-completed items with correct singular/plural wording.
- **Filters**: exactly one `aria-pressed="true"` (starts on `all`); non-matching items are hidden via `display:none`.
- **Persistence**: every mutation saves `todos` to `localStorage["todos"]` as `[{text, done}]` in display order; restored on load with defensive parsing.
- **Accessibility**: high-contrast palette (text ~12:1, borders/dividers ≥3:1, focus outlines on every control), proper label association, accessible names, and an `aria-live` region for the count.