I'll build the todo app. Key accessibility decisions: checkbox accessible name via `aria-label` (exactly the text), delete button `aria-label` = "Delete " + text, `aria-pressed` on filter buttons, visible focus rings, and sufficient color contrast (white on `#2b6cb0` ≈ 5.4:1, dark text on light bg).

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
      <input id="new-todo" type="text" autocomplete="off" required>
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
*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 24px 16px;
  background: #e9eef3;
  color: #1a1a1a;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: #ffffff;
  border: 1px solid #cbd5e0;
  border-radius: 10px;
  padding: 24px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.08);
}

h1 {
  margin: 0 0 16px;
  font-size: 1.9rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: #1a1a1a;
}

/* Visually hidden label; keeps the checkbox/input accessible without a visible label */
.sr-only {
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
  clip: rect(0 0 0 0);
  white-space: nowrap;
  border: 0;
}

#new-todo {
  flex: 1;
  padding: 10px 12px;
  font-size: 1rem;
  color: #1a1a1a;
  background: #fff;
  border: 1px solid #a0aec0;
  border-radius: 6px;
}

#new-todo:focus {
  outline: 2px solid #2b6cb0;
  outline-offset: 1px;
}

button {
  font: inherit;
  cursor: pointer;
}

#todo-form button,
#clear-completed {
  padding: 10px 16px;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: #2b6cb0;
  border: 1px solid #2b6cb0;
  border-radius: 6px;
}

#todo-form button:hover,
#clear-completed:hover {
  background: #2c5282;
  border-color: #2c5282;
}

#todo-form button:focus,
#clear-completed:focus {
  outline: 2px solid #1a202c;
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
  border-top: 1px solid #cbd5e0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 4px;
  border-bottom: 1px solid #edf2f7;
}

.toggle {
  width: 20px;
  height: 20px;
  flex: none;
  cursor: pointer;
}

.toggle:focus {
  outline: 2px solid #1a202c;
  outline-offset: 2px;
}

.text {
  flex: 1;
  color: #1a1a1a;
}

li.completed .text {
  color: #5a5a5a;
  text-decoration: line-through;
}

.delete {
  padding: 6px 10px;
  font-size: 0.9rem;
  font-weight: 600;
  color: #ffffff;
  background: #c53030;
  border: 1px solid #c53030;
  border-radius: 6px;
}

.delete:hover {
  background: #9b2c2c;
  border-color: #9b2c2c;
}

.delete:focus {
  outline: 2px solid #1a202c;
  outline-offset: 2px;
}

#count {
  margin: 0 0 16px;
  font-size: 0.95rem;
  color: #2d3748;
}

#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 12px;
  flex-wrap: wrap;
}

#filters button {
  padding: 8px 14px;
  font-size: 0.95rem;
  font-weight: 600;
  color: #1a202c;
  background: #edf2f7;
  border: 1px solid #cbd5e0;
  border-radius: 6px;
}

#filters button:hover {
  background: #e2e8f0;
}

#filters button:focus {
  outline: 2px solid #1a202c;
  outline-offset: 2px;
}

#filters button[aria-pressed="true"] {
  color: #ffffff;
  background: #2b6cb0;
  border-color: #2b6cb0;
}

#filters button[aria-pressed="true"]:hover {
  background: #2c5282;
  border-color: #2c5282;
}
```

app.js
```js
(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var listEl = document.getElementById("todo-list");
  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var countEl = document.getElementById("count");
  var filtersEl = document.getElementById("filters");
  var clearBtn = document.getElementById("clear-completed");

  var todos = [];
  var currentFilter = "all";

  function loadTodos() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed.filter(
        function (t) {
          return t && typeof t.text === "string";
        }
      ).map(function (t) {
        return { text: t.text, done: Boolean(t.done) };
      });
    } catch (e) {
      return [];
    }
  }

  function saveTodos() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage may be unavailable; ignore */
    }
  }

  function escapeForAttr(text) {
    return text
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent =
      left === 1 ? "1 item left" : left + " items left";
  }

  function updateFilters() {
    var buttons = filtersEl.querySelectorAll("button[data-filter]");
    Array.prototype.forEach.call(buttons, function (btn) {
      btn.setAttribute(
        "aria-pressed",
        btn.getAttribute("data-filter") === currentFilter ? "true" : "false"
      );
    });
  }

  function matchesFilter(todo) {
    if (currentFilter === "all") return true;
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true;
  }

  function render() {
    listEl.innerHTML = "";

    todos.forEach(function (todo, index) {
      if (!matchesFilter(todo)) return;

      var li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      li.dataset.index = String(index);

      var checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = Boolean(todo.done);
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
        todos[index].done = checkbox.checked;
        saveTodos();
        render();
      });

      var span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      var deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.textContent = "\u00d7";
      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        saveTodos();
        render();
      });

      li.append(checkbox, span, deleteBtn);
      listEl.append(li);
    });

    updateCount();
    updateFilters();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    input.value = "";
    saveTodos();
    render();
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest ? e.target.closest("button[data-filter]") : null;
    if (!btn) return;
    currentFilter = btn.getAttribute("data-filter");
    render();
  });

  clearBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    saveTodos();
    render();
  });

  todos = loadTodos();
  render();
})();
```