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

style.css
```css
:root {
  --bg: #f4f5f7;
  --card-bg: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --border: #cccccc;
  --accent: #2563eb;
  --accent-text: #ffffff;
  --danger: #b91c1c;
  --completed-text: #666666;
  --line: #eeeeee;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card-bg);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 1.25rem;
  text-align: center;
  color: var(--text);
}

#todo-form {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem 0.75rem;
  align-items: center;
  margin-bottom: 1rem;
}

#todo-form label {
  font-weight: 600;
  color: var(--text);
}

#new-todo {
  flex: 1 1 14rem;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

button {
  font: inherit;
  cursor: pointer;
}

#todo-form button[type="submit"] {
  padding: 0.6rem 1.2rem;
  font-size: 1rem;
  color: var(--accent-text);
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 6px;
}

#todo-form button[type="submit"]:hover {
  background: #1d4ed8;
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
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid var(--line);
}

.toggle {
  width: 1.2rem;
  height: 1.2rem;
  flex: none;
  cursor: pointer;
}

.text {
  flex: 1;
  color: var(--text);
  word-break: break-word;
}

.delete {
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  color: var(--danger);
  background: #fff;
  border: 1px solid var(--danger);
  border-radius: 6px;
}

.delete:hover {
  background: #fef2f2;
}

li.completed .text {
  color: var(--completed-text);
  text-decoration: line-through;
}

#count {
  margin: 0 0 1rem;
  color: var(--muted);
  font-size: 0.95rem;
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  padding: 0.45rem 0.9rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#filters button:hover {
  background: #f0f0f0;
}

#filters button[aria-pressed="true"] {
  color: var(--accent-text);
  background: var(--accent);
  border-color: var(--accent);
}

#clear-completed {
  width: 100%;
  padding: 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#clear-completed:hover {
  background: #f0f0f0;
}

li[hidden] {
  display: none;
}

:focus-visible {
  outline: 2px solid var(--text);
  outline-offset: 2px;
}
```

app.js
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
      const data = JSON.parse(raw);
      if (!Array.isArray(data)) return [];
      return data
        .filter((t) => t && typeof t.text === "string" && t.text.length > 0)
        .map((t) => ({ text: t.text, done: !!t.done }));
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

  function addItem(text) {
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
    render();
  }

  function render() {
    list.innerHTML = "";

    todos.forEach((todo, index) => {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      const text = document.createElement("span");
      text.className = "text";
      text.textContent = todo.text;

      const del = document.createElement("button");
      del.type = "button";
      del.className = "delete";
      del.textContent = "Delete " + todo.text;

      checkbox.addEventListener("change", function () {
        toggleTodo(index, checkbox.checked);
      });
      del.addEventListener("click", function () {
        deleteTodo(index);
      });

      li.append(checkbox, text, del);
      list.append(li);
    });

    // Apply current filter: hide items not matching.
    list.querySelectorAll("li").forEach((li) => {
      const done = li.querySelector(".toggle").checked;
      const show =
        currentFilter === "all" ||
        (currentFilter === "active" && !done) ||
        (currentFilter === "completed" && done);
      li.hidden = !show;
    });

    // Count of NOT completed items.
    const remaining = todos.filter((t) => !t.done).length;
    countEl.textContent =
      remaining === 1 ? "1 item left" : remaining + " items left";

    // Update filter button pressed state.
    filters.querySelectorAll("button").forEach((btn) => {
      const f = btn.getAttribute("data-filter");
      btn.setAttribute("aria-pressed", f === currentFilter ? "true" : "false");
    });
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addItem(text);
    input.value = "";
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    const btn = e.target.closest("button");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearBtn.addEventListener("click", clearCompleted);

  render();
})();
```

Notes on how the requirements are met:

- **Structure**: `<main>` contains `<h1>`, the form with a labeled input + Add button, the list, count, filters, and clear button.
- **Accessibility**: Every checkbox has `aria-label` exactly equal to the todo text; every delete button's accessible name is `"Delete " + text`. Filters use `aria-pressed` with exactly one `true` ("all" initially). Focus uses a high-contrast `:focus-visible` ring. Text/background color pairs all exceed WCAG 2.1 AA contrast (e.g. `#1a1a1a` on `#ffffff` ≈ 17:1, `#2563eb` white text ≈ 5.2:1, `#666666` ≈ 5.7:1).
- **Filtering** uses the `hidden` attribute so non-matching items are removed from the accessibility tree and not visible.
- **Persistence** saves after every mutation as a JSON array of `{text, done}` in display order, and restores on load (with basic validation).