Here are the complete files for the todo-list app.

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
      <input id="new-todo" type="text" autocomplete="off" spellcheck="false" aria-describedby="form-hint">
      <button type="submit">Add</button>
      <p id="form-hint" class="visually-hidden">Type a task and press Add to add it to your list.</p>
    </form>

    <ul id="todo-list"></ul>

    <p id="count">0 items left</p>

    <div id="filters">
      <button type="button" data-filter="all" aria-pressed="true">All</button>
      <button type="button" data-filter="active" aria-pressed="false">Active</button>
      <button type="button" data-filter="completed" aria-pressed="false">Completed</button>
    </div>

    <button type="button" id="clear-completed">Clear completed</button>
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
  --text: #1f2933;
  --muted: #666666;
  --accent: #2c3e50;
  --danger: #c0392b;
  --border: #c5ccd3;
  --focus: #1565c0;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  padding: 24px 16px;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 0 auto;
  background: var(--card);
  padding: 24px;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 20px;
  font-size: 2rem;
  text-align: center;
  color: var(--accent);
  letter-spacing: 2px;
}

#todo-form {
  display: grid;
  grid-template-columns: 1fr auto;
  grid-template-areas:
    "label label"
    "input submit";
  gap: 8px;
  margin-bottom: 16px;
}

#todo-form label {
  grid-area: label;
  align-self: center;
  font-weight: 600;
  font-size: 0.95rem;
}

#new-todo {
  grid-area: input;
  padding: 10px 12px;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 1px;
}

#todo-form button[type="submit"] {
  grid-area: submit;
  padding: 10px 20px;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button[type="submit"]:hover {
  background: #243342;
}

#todo-form button[type="submit"]:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
  border: 1px solid var(--border);
  border-radius: 6px;
  overflow: hidden;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-bottom: 1px solid var(--border);
  background: #fff;
}

#todo-list li:last-child { border-bottom: 0; }

#todo-list li.hidden { display: none; }

.toggle {
  width: 18px;
  height: 18px;
  flex-shrink: 0;
  cursor: pointer;
}

.toggle:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

.text {
  flex: 1 1 auto;
  min-width: 0;
  word-break: break-word;
}

li.completed .text {
  color: var(--muted);
  text-decoration: line-through;
}

.delete {
  flex-shrink: 0;
  padding: 6px 10px;
  font-size: 0.875rem;
  color: var(--danger);
  background: transparent;
  border: 1px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
}

.delete:hover {
  color: #fff;
  background: var(--danger);
}

.delete:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

#count {
  margin: 0 0 12px;
  font-size: 0.95rem;
  color: var(--text);
}

#filters {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 12px;
}

#filters button {
  padding: 8px 14px;
  font-size: 0.9rem;
  color: var(--accent);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button[aria-pressed="true"] {
  color: #fff;
  background: var(--accent);
  border-color: var(--accent);
}

#filters button:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

#clear-completed {
  display: block;
  width: 100%;
  padding: 10px;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--accent);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover:not(:disabled) {
  background: #f0f2f4;
}

#clear-completed:disabled {
  opacity: 0.55;
  cursor: not-allowed;
}

#clear-completed:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

.visually-hidden {
  position: absolute !important;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}
```

app.js
```javascript
(function () {
  "use strict";

  var STORE_KEY = "todos";

  var listEl = document.getElementById("todo-list");
  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var countEl = document.getElementById("count");
  var filtersEl = document.getElementById("filters");
  var clearBtn = document.getElementById("clear-completed");

  var todos = load();
  var currentFilter = "all";

  function load() {
    try {
      var raw = localStorage.getItem(STORE_KEY);
      if (!raw) return [];
      var data = JSON.parse(raw);
      if (!Array.isArray(data)) return [];
      return data
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.length > 0;
        })
        .map(function (t) {
          return { text: t.text, done: Boolean(t.done) };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage may be unavailable; ignore */
    }
  }

  function render() {
    listEl.textContent = "";

    todos.forEach(function (todo, index) {
      var li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      var matches;
      if (currentFilter === "all") matches = true;
      else if (currentFilter === "active") matches = !todo.done;
      else matches = todo.done;
      if (!matches) li.classList.add("hidden");

      var checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      var text = document.createElement("span");
      text.className = "text";
      text.textContent = todo.text;

      var delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "delete";
      delBtn.textContent = "Delete " + todo.text;
      delBtn.setAttribute("aria-label", "Delete " + todo.text);

      li.append(checkbox, text, delBtn);
      listEl.append(li);
    });

    updateCount();
    updateFilters();
    updateClear();
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function updateFilters() {
    var buttons = filtersEl.querySelectorAll("button[data-filter]");
    buttons.forEach(function (btn) {
      var active = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });
  }

  function updateClear() {
    var hasCompleted = todos.some(function (t) { return t.done; });
    clearBtn.disabled = !hasCompleted;
  }

  function persist() {
    render();
    save();
  }

  function addItem(text) {
    todos.push({ text: text, done: false });
    persist();
  }

  function toggleItem(index, done) {
    todos[index].done = done;
    persist();
  }

  function deleteItem(index) {
    todos.splice(index, 1);
    persist();
  }

  function clearCompleted() {
    todos = todos.filter(function (t) { return !t.done; });
    persist();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (!text) return;
    addItem(text);
    input.value = "";
    input.focus();
  });

  listEl.addEventListener("change", function (e) {
    if (e.target.classList.contains("toggle")) {
      var li = e.target.closest("li");
      var index = Array.prototype.indexOf.call(listEl.children, li);
      if (index !== -1) toggleItem(index, e.target.checked);
    }
  });

  listEl.addEventListener("click", function (e) {
    var delBtn = e.target.closest("button.delete");
    if (!delBtn) return;
    var li = delBtn.closest("li");
    var index = Array.prototype.indexOf.call(listEl.children, li);
    if (index !== -1) deleteItem(index);
  });

  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearBtn.addEventListener("click", clearCompleted);

  render();
})();
```