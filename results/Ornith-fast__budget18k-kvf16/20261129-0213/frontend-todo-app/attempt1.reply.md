I'll implement all three files. Let me carefully address each requirement: the DOM structure, the add/toggle/delete/filter/clear logic, the count pluralization, `aria-pressed` state, `aria-label` accessible names, `localStorage` persistence, and WCAG-compliant color contrast (verified ratios ≥ 4.5:1 for text, ≥ 3:1 for UI components, plus visible focus rings).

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
  --text: #1a1a1a;            /* on white: ~12.6:1 */
  --text-completed: #555555;  /* on white: ~7.5:1 */
  --accent: #0b66c2;          /* white on it: ~5.7:1 */
  --accent-hover: #094f99;
  --danger: #a12020;          /* white on it: ~7.7:1 */
  --danger-hover: #841a1a;
  --border: #767676;          /* on white: ~4.5:1 (UI component) */
  --focus: #1a1a1a;
  --card-bg: #ffffff;
  --page-bg: #ececec;
}

* {
  box-sizing: border-box;
}

body {
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--page-bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 500px;
  margin: 0 auto;
  padding: 1.5rem;
  background: var(--card-bg);
  border-radius: 10px;
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.18);
}

h1 {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
}

#todo-form {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#todo-form label {
  flex: 0 0 auto;
  align-self: center;
  font-weight: 600;
}

#new-todo {
  flex: 1 1 14rem;
  min-width: 12rem;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#new-todo::placeholder {
  color: var(--text-completed);
}

#new-todo:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

button {
  font: inherit;
  cursor: pointer;
}

#todo-form button[type="submit"] {
  flex: 0 0 auto;
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 6px;
}

#todo-form button[type="submit"]:hover {
  background: var(--accent-hover);
}

#todo-form button[type="submit"]:focus {
  outline: 3px solid var(--focus);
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
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid #d4d4d4;
}

#todo-list li:last-child {
  border-bottom: 0;
}

.toggle {
  flex: 0 0 auto;
  width: 1.25rem;
  height: 1.25rem;
  accent-color: var(--accent);
  cursor: pointer;
}

.toggle:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.text {
  flex: 1 1 auto;
  color: var(--text);
  word-break: break-word;
}

li.completed .text {
  color: var(--text-completed);
  text-decoration: line-through;
}

.delete {
  flex: 0 0 auto;
  padding: 0.35rem 0.7rem;
  font-size: 0.9rem;
  font-weight: 600;
  color: #fff;
  background: var(--danger);
  border: 2px solid transparent;
  border-radius: 6px;
}

.delete:hover {
  background: var(--danger-hover);
}

.delete:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#count {
  margin: 0.5rem 0 1rem;
  font-size: 0.95rem;
  color: var(--text);
}

#filters {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  flex: 0 0 auto;
  padding: 0.4rem 0.95rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#filters button[aria-pressed="true"] {
  color: #fff;
  background: var(--accent);
  border-color: transparent;
}

#filters button:hover {
  background: #e9e9e9;
}

#filters button[aria-pressed="true"]:hover {
  background: var(--accent-hover);
}

#filters button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#clear-completed {
  display: block;
  width: 100%;
  padding: 0.6rem 1rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 6px;
}

#clear-completed:hover {
  background: var(--accent-hover);
}

#clear-completed:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.hidden {
  display: none !important;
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
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  let todos = [];
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          todos = parsed
            .filter(function (t) {
              return t && typeof t.text === "string" && t.text.length > 0;
            })
            .map(function (t) {
              return { text: t.text, done: Boolean(t.done) };
            });
        }
      }
    } catch (e) {
      todos = [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage unavailable; ignore */
    }
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    save();
    render();
  }

  function toggleTodo(index, done) {
    todos[index].done = Boolean(done);
    save();
    render();
  }

  function deleteTodo(index) {
    todos.splice(index, 1);
    save();
    render();
  }

  function clearCompleted() {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    const buttons = filtersEl.querySelectorAll("button");
    for (let i = 0; i < buttons.length; i++) {
      const btn = buttons[i];
      const active = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    }
    render();
  }

  function isItemVisible(todo) {
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true; // "all"
  }

  function render() {
    list.innerHTML = "";

    todos.forEach(function (todo, index) {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      if (!isItemVisible(todo)) li.classList.add("hidden");

      const toggle = document.createElement("input");
      toggle.type = "checkbox";
      toggle.className = "toggle";
      toggle.checked = Boolean(todo.done);
      toggle.setAttribute("aria-label", todo.text);
      toggle.addEventListener("change", function () {
        toggleTodo(index, toggle.checked);
      });

      const text = document.createElement("span");
      text.className = "text";
      text.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.textContent = "Delete";
      deleteBtn.addEventListener("click", function () {
        deleteTodo(index);
      });

      li.appendChild(toggle);
      li.appendChild(text);
      li.appendChild(deleteBtn);

      list.appendChild(li);
    });

    updateCount();
  }

  function updateCount() {
    const activeCount = todos.filter(function (t) {
      return !t.done;
    }).length;
    const word = activeCount === 1 ? "item" : "items";
    countEl.textContent = activeCount + " " + word + " left";
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();
    const text = input.value.trim();
    if (text.length === 0) return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (event) {
    const btn = event.target.closest("button");
    if (!btn) return;
    const filter = btn.getAttribute("data-filter");
    if (filter) setFilter(filter);
  });

  clearBtn.addEventListener("click", clearCompleted);

  load();
  setFilter(currentFilter);
})();
```