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
*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 0;
  background: #ffffff;
  color: #1a1a1a;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 40rem;
  margin: 0 auto;
  padding: 2rem 1rem 4rem;
}

h1 {
  font-size: 2rem;
  font-weight: 700;
  margin: 0 0 1.5rem;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
  align-items: center;
}

#todo-form label {
  flex: none;
  font-weight: 600;
}

#todo-form input {
  flex: 1;
  padding: 0.55rem 0.75rem;
  font-size: 1rem;
  font-family: inherit;
  color: #1a1a1a;
  background: #ffffff;
  border: 2px solid #1a1a1a;
  border-radius: 0.25rem;
}

#todo-form input:focus {
  outline: 3px solid #005fcc;
  outline-offset: 2px;
}

button {
  font: inherit;
  font-family: inherit;
  cursor: pointer;
  padding: 0.55rem 1rem;
  color: #ffffff;
  background: #1a1a1a;
  border: 2px solid #1a1a1a;
  border-radius: 0.25rem;
}

button:hover {
  background: #000000;
}

button:focus-visible {
  outline: 3px solid #005fcc;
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
  gap: 0.75rem;
  padding: 0.5rem 0.25rem;
  border-bottom: 2px solid #cccccc;
}

#todo-list .toggle {
  flex: none;
  width: 1.25rem;
  height: 1.25rem;
  cursor: pointer;
}

#todo-list .toggle:focus-visible {
  outline: 3px solid #005fcc;
  outline-offset: 2px;
}

#todo-list .text {
  flex: 1;
  word-break: break-word;
}

#todo-list li.completed .text {
  text-decoration: line-through;
  color: #4a4a4a;
}

#todo-list .delete {
  flex: none;
  padding: 0.35rem 0.75rem;
  background: #ffffff;
  color: #1a1a1a;
}

#todo-list .delete:hover {
  background: #1a1a1a;
  color: #ffffff;
}

#count {
  font-size: 0.95rem;
  font-weight: 600;
  margin: 0.5rem 0 1rem;
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
  flex-wrap: wrap;
}

#filters button {
  background: #ffffff;
  color: #1a1a1a;
}

#filters button[aria-pressed="true"] {
  background: #1a1a1a;
  color: #ffffff;
}

#clear-completed {
  background: #ffffff;
  color: #1a1a1a;
}

#clear-completed:hover {
  background: #1a1a1a;
  color: #ffffff;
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
  const clearCompletedBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (item) {
          return item && typeof item.text === "string" && item.text.length > 0;
        })
        .map(function (item) {
          return { text: item.text, done: Boolean(item.done) };
        });
    } catch (err) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (err) {
      /* ignore storage errors */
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
    todos = todos.filter(function (t) {
      return !t.done;
    });
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
  }

  function render() {
    list.innerHTML = "";

    todos.forEach(function (todo, index) {
      const matches =
        currentFilter === "all" ||
        (currentFilter === "active" && !todo.done) ||
        (currentFilter === "completed" && todo.done);

      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      if (!matches) li.style.display = "none";

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      const textSpan = document.createElement("span");
      textSpan.className = "text";
      textSpan.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.className = "delete";
      deleteBtn.type = "button";
      deleteBtn.textContent = "Delete " + todo.text;

      li.appendChild(checkbox);
      li.appendChild(textSpan);
      li.appendChild(deleteBtn);

      checkbox.addEventListener("change", function () {
        toggleTodo(index, checkbox.checked);
      });

      deleteBtn.addEventListener("click", function () {
        deleteTodo(index);
      });

      list.appendChild(li);
    });

    const remaining = todos.filter(function (t) {
      return !t.done;
    }).length;

    countEl.textContent = remaining === 1 ? "1 item left" : remaining + " items left";

    const filterButtons = filters.querySelectorAll("button[data-filter]");
    filterButtons.forEach(function (btn) {
      const isActive = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();
    const text = input.value.trim();
    if (text === "") return;
    addItem(text);
    input.value = "";
    input.focus();
  });

  filters.addEventListener("click", function (event) {
    const btn = event.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
```