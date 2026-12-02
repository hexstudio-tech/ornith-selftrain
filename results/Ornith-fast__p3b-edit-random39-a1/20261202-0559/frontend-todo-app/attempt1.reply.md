I'll build the complete todo app across the three files. Here's my approach: a clean semantic HTML structure, CSS with verified WCAG AA color contrasts and visible focus states, and vanilla JS handling add/toggle/delete/filter/clear with localStorage persistence.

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
      <input id="new-todo" type="text" autocomplete="off" placeholder="What needs to be done?">
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count" role="status" aria-live="polite">0 items left</p>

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
  --bg: #f4f5f7;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --border: #c7c7c7;
  --accent: #1e40af;
  --accent-text: #ffffff;
  --danger: #b91c1c;
  --danger-text: #ffffff;
  --completed: #595959;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 2rem auto;
  padding: 1.5rem 1.5rem 2rem;
  background: var(--card);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  text-align: center;
  font-weight: 700;
}

#todo-form {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#todo-form label[for="new-todo"] {
  font-weight: 600;
  width: 100%;
}

#new-todo {
  flex: 1;
  min-width: 0;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button[type="submit"] {
  padding: 0.6rem 1.1rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button[type="submit"]:hover {
  background: #173188;
}

#todo-form button[type="submit"]:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

ul#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
  border-top: 1px solid var(--border);
}

ul#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.5rem 0.25rem;
  border-bottom: 1px solid var(--border);
}

.toggle {
  width: 1.4rem;
  height: 1.4rem;
  flex: none;
  cursor: pointer;
  border: 2px solid var(--muted);
  border-radius: 4px;
  background: #fff;
  accent-color: var(--accent);
}

.toggle:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

.text {
  flex: 1;
  min-width: 0;
  color: var(--text);
  word-break: break-word;
}

li.completed .text {
  color: var(--completed);
  text-decoration: line-through;
}

.delete {
  flex: none;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--danger-text);
  background: var(--danger);
  border: 0;
  border-radius: 5px;
  cursor: pointer;
}

.delete:hover {
  background: #991b1b;
}

.delete:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#count {
  margin: 0.75rem 0;
  font-size: 0.95rem;
  color: var(--text);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 0.75rem;
}

#filters button {
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 5px;
  cursor: pointer;
}

#filters button:hover {
  background: #eef0f3;
}

#filters button[aria-pressed="true"] {
  color: var(--accent-text);
  background: var(--accent);
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  display: block;
  width: 100%;
  padding: 0.55rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--danger-text);
  background: var(--danger);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #991b1b;
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}
```

app.js
```javascript
(function () {
  "use strict";

  var STORE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filtersEl = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = loadTodos();
  var currentFilter = "all";

  function loadTodos() {
    var stored = [];
    try {
      var raw = localStorage.getItem(STORE_KEY);
      if (raw) {
        var parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          stored = parsed.filter(function (item) {
            return item && typeof item.text === "string" && item.text.length > 0;
          }).map(function (item) {
            return { text: item.text, done: !!item.done };
          });
        }
      }
    } catch (err) {
      stored = [];
    }
    return stored;
  }

  function save() {
    try {
      localStorage.setItem(STORE_KEY, JSON.stringify(todos));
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
    todos = todos.filter(function (t) {
      return !t.done;
    });
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
    renderFilters();
  }

  function isVisible(todo) {
    if (currentFilter === "all") return true;
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true;
  }

  function createTodoElement(todo, index) {
    var li = document.createElement("li");

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = !!todo.done;
    checkbox.setAttribute("aria-labelledby", "text-" + index);

    var span = document.createElement("span");
    span.className = "text";
    span.id = "text-" + index;
    span.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.textContent = "Delete " + todo.text;

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);

    checkbox.addEventListener("change", function () {
      toggleTodo(index, checkbox.checked);
    });

    deleteBtn.addEventListener("click", function () {
      deleteTodo(index);
    });

    if (todo.done) {
      li.classList.add("completed");
    }

    return li;
  }

  function renderFilters() {
    var buttons = filtersEl.querySelectorAll("button");
    for (var i = 0; i < buttons.length; i++) {
      var btn = buttons[i];
      var isCurrent = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", isCurrent ? "true" : "false");
    }
  }

  function renderCount() {
    var left = 0;
    for (var i = 0; i < todos.length; i++) {
      if (!todos[i].done) {
        left++;
      }
    }
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function render() {
    list.textContent = "";
    var frag = document.createDocumentFragment();
    for (var i = 0; i < todos.length; i++) {
      if (isVisible(todos[i])) {
        frag.appendChild(createTodoElement(todos[i], i));
      }
    }
    list.appendChild(frag);
    renderCount();
    renderFilters();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (text === "") {
      return;
    }
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest ? e.target.closest("button[data-filter]") : null;
    if (!btn) {
      return;
    }
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
```