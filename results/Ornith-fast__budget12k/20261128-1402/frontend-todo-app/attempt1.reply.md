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
      <input id="new-todo" type="text" placeholder="What needs to be done?" autocomplete="off" required>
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
:root {
  --bg: #ffffff;
  --page-bg: #ececec;
  --text: #191919;
  --muted: #444444;
  --border: #a8a8a8;
  --accent: #191919;
  --accent-text: #ffffff;
  --danger: #7a1f1f;
  --focus: #005a9c;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--page-bg);
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 0 auto;
  background: var(--bg);
  padding: 1.75rem 1.5rem 1.5rem;
  border: 1px solid var(--border);
  border-radius: 10px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.08);
}

h1 {
  margin: 0 0 1.25rem;
  text-align: center;
  font-size: 2rem;
  letter-spacing: 0.12em;
  font-weight: 700;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#todo-form label {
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

#new-todo {
  flex: 1;
  min-width: 0;
  padding: 0.65rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#new-todo::placeholder {
  color: var(--muted);
}

#new-todo:focus {
  outline: 2px solid var(--focus);
  outline-offset: 1px;
}

#todo-form button[type="submit"] {
  padding: 0.65rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button[type="submit"]:hover {
  background: #000;
}

#todo-form button[type="submit"]:focus {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

ul#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
}

ul#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.55rem 0.25rem;
  border-bottom: 1px solid #e2e2e2;
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: none;
  cursor: pointer;
}

.toggle:focus {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

.text {
  flex: 1;
  min-width: 0;
  color: var(--text);
  word-break: break-word;
}

li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

.delete {
  flex: none;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--danger);
  background: transparent;
  border: 1px solid var(--danger);
  border-radius: 5px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger);
  color: #fff;
}

.delete:focus {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

#count {
  margin: 1rem 0 0.6rem;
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
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}

#filters button:hover {
  background: #f0f0f0;
}

#filters button[aria-pressed="true"]:hover {
  background: #000;
}

#filters button:focus {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 0.55rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #eaeaea;
}

#clear-completed:focus {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

.hidden {
  display: none !important;
}
```

app.js
```javascript
(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filters = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = load();
  var currentFilter = "all";

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) {
        return [];
      }
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) {
        return [];
      }
      return parsed
        .filter(function (t) {
          return t && typeof t.text === "string";
        })
        .map(function (t) {
          return { text: t.text, done: Boolean(t.done) };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    var data = todos.map(function (t) {
      return { text: t.text, done: t.done };
    });
    localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    save();
    render();
  }

  function toggleTodo(index) {
    todos[index].done = !todos[index].done;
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

  function createTodoElement(todo, index) {
    var li = document.createElement("li");
    li.dataset.index = String(index);

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = Boolean(todo.done);
    checkbox.setAttribute("aria-label", todo.text);

    var textEl = document.createElement("span");
    textEl.className = "text";
    textEl.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.textContent = "Delete";

    li.appendChild(checkbox);
    li.appendChild(textEl);
    li.appendChild(deleteBtn);

    return li;
  }

  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      var li = createTodoElement(todo, index);

      if (todo.done) {
        li.classList.add("completed");
      }

      var matches;
      if (currentFilter === "all") {
        matches = true;
      } else if (currentFilter === "active") {
        matches = !todo.done;
      } else {
        matches = todo.done;
      }

      if (!matches) {
        li.classList.add("hidden");
      }

      list.appendChild(li);
    });

    var leftCount = 0;
    todos.forEach(function (t) {
      if (!t.done) {
        leftCount++;
      }
    });
    countEl.textContent = leftCount === 1 ? "1 item left" : leftCount + " items left";

    filters.querySelectorAll("button[data-filter]").forEach(function (btn) {
      var isActive = btn.dataset.filter === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });

    var hasCompleted = todos.some(function (t) {
      return t.done;
    });
    clearCompletedBtn.style.display = hasCompleted ? "" : "none";
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (!text) {
      return;
    }
    addTodo(text);
    input.value = "";
    input.focus();
  });

  list.addEventListener("change", function (e) {
    var checkbox = e.target.closest(".toggle");
    if (!checkbox) {
      return;
    }
    var li = checkbox.closest("li");
    toggleTodo(Number(li.dataset.index));
  });

  list.addEventListener("click", function (e) {
    var deleteBtn = e.target.closest(".delete");
    if (!deleteBtn) {
      return;
    }
    var li = deleteBtn.closest("li");
    deleteTodo(Number(li.dataset.index));
  });

  filters.addEventListener("click", function (e) {
    var btn = e.target.closest("button[data-filter]");
    if (!btn) {
      return;
    }
    setFilter(btn.dataset.filter);
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
```