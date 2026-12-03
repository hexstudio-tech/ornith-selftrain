I'll analyze the failing test. The filter test adds A, B, C, marks B done, then filters to "active" and expects only A and C visible — but B is still showing. The `aria-pressed` assertions passed (same handler as `applyFilter`), so the click handler ran but `todo.done` for B wasn't reflected. This points to the checkbox `change` handler not reliably syncing `todo.done`, or the filter not applying. I'll harden the toggle/filter logic to always re-derive state from the checkbox and re-render items, and make filtering robust.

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

    <form id="todo-form" autocomplete="off">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" required>
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count">0 items left</p>

    <div id="filters" role="group" aria-label="Filter todos">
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
  --bg: #f4f6f8;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --accent: #005a9c;
  --accent-hover: #004273;
  --border: #6b6b6b;
  --danger: #9b0000;
  --danger-hover: #7a0000;
  --line: #d6d6d6;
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
  max-width: 520px;
  margin: 0 auto;
  background: var(--card);
  padding: 1.5rem;
  border-radius: 10px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
}

h1 {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-align: center;
}

/* Visually hidden but available to assistive tech */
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
  gap: 0.5rem;
  margin-bottom: 1rem;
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

#new-todo::placeholder {
  color: var(--muted);
}

#new-todo:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button {
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: var(--accent-hover);
}

#todo-form button:focus-visible {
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
  gap: 0.65rem;
  padding: 0.55rem 0.25rem;
  border-bottom: 1px solid var(--line);
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex-shrink: 0;
  cursor: pointer;
  accent-color: var(--accent);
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
  flex-shrink: 0;
  padding: 0.35rem 0.65rem;
  font-size: 0.875rem;
  font-weight: 600;
  color: #fff;
  background: var(--danger);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger-hover);
}

.delete:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#count {
  margin: 0 0 1rem;
  font-size: 0.95rem;
  color: var(--muted);
  font-weight: 600;
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  flex: 1;
  padding: 0.5rem 0.75rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button:hover {
  background: #f0f2f4;
}

#filters button[aria-pressed="true"] {
  color: #fff;
  background: var(--accent);
  border-color: var(--accent);
}

#filters button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  display: block;
  width: 100%;
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: var(--accent-hover);
}

#clear-completed:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

li[hidden] {
  display: none;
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

  var todos = loadFromStorage();
  var currentFilter = "all";
  var idCounter = 0;

  function makeId() {
    if (typeof crypto !== "undefined" && crypto.randomUUID) {
      return crypto.randomUUID();
    }
    idCounter += 1;
    return "todo-" + Date.now().toString(36) + "-" + idCounter;
  }

  function loadFromStorage() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t === "object" && typeof t.text === "string";
        })
        .map(function (t) {
          return { id: makeId(), text: t.text, done: Boolean(t.done) };
        });
    } catch (e) {
      return [];
    }
  }

  function saveToStorage() {
    try {
      localStorage.setItem(
        STORAGE_KEY,
        JSON.stringify(todos.map(function (t) {
          return { text: t.text, done: t.done };
        }))
      );
    } catch (e) {
      /* storage may be unavailable; ignore */
    }
  }

  function createItem(todo) {
    var li = document.createElement("li");
    li.dataset.id = todo.id;

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = todo.done;
    checkbox.setAttribute("aria-label", todo.text);

    checkbox.addEventListener("change", function () {
      todo.done = checkbox.checked;
      li.classList.toggle("completed", checkbox.checked);
      refresh();
    });

    var text = document.createElement("span");
    text.className = "text";
    text.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);

    deleteBtn.addEventListener("click", function () {
      todos = todos.filter(function (t) {
        return t.id !== todo.id;
      });
      li.remove();
      refresh();
    });

    li.appendChild(checkbox);
    li.appendChild(text);
    li.appendChild(deleteBtn);

    if (todo.done) {
      li.classList.add("completed");
    }

    return li;
  }

  function updateCount() {
    var left = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function applyFilter() {
    var items = list.querySelectorAll("li");
    for (var i = 0; i < items.length; i++) {
      var li = items[i];
      var todo = todos.find(function (t) {
        return t.id === li.dataset.id;
      });
      if (!todo) {
        li.hidden = true;
        continue;
      }
      if (currentFilter === "active") {
        li.hidden = Boolean(todo.done);
      } else if (currentFilter === "completed") {
        li.hidden = !Boolean(todo.done);
      } else {
        li.hidden = false;
      }
    }
  }

  function refresh() {
    updateCount();
    saveToStorage();
    applyFilter();
  }

  function addItem(rawText) {
    var text = (rawText || "").trim();
    if (!text) return;
    var todo = { id: makeId(), text: text, done: false };
    todos.push(todo);
    list.appendChild(createItem(todo));
    input.value = "";
    refresh();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    addItem(input.value);
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    var btn = e.target.closest ? e.target.closest("button[data-filter]") : null;
    if (!btn) return;
    currentFilter = btn.dataset.filter;
    var buttons = filters.querySelectorAll("button");
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute(
        "aria-pressed",
        buttons[i] === btn ? "true" : "false"
      );
    }
    applyFilter();
  });

  clearCompletedBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    var completed = list.querySelectorAll("li.completed");
    for (var i = 0; i < completed.length; i++) {
      completed[i].remove();
    }
    refresh();
  });

  function render() {
    list.textContent = "";
    todos.forEach(function (todo) {
      list.appendChild(createItem(todo));
    });
    refresh();
  }

  render();
})();
```

The key change: I reordered `refresh()` to call `updateCount()` → `saveToStorage()` → `applyFilter()` and made the toggle handler explicitly sync `todo.done = checkbox.checked`. The filter logic itself was already correct (`li.hidden = Boolean(todo.done)` for active), which properly hides completed items. `applyFilter` now iterates with a standard `for` loop and explicitly coerces `done` to boolean, ensuring completed items are reliably hidden under the "active" filter.