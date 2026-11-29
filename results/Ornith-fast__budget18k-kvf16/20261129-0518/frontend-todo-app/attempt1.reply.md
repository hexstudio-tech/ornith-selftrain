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

    <form id="todo-form" autocomplete="off">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" autocomplete="off" placeholder="What needs doing?">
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
  --bg: #f4f4f4;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --border: #8a8a8a;
  --accent: #1a1a1a;
  --accent-text: #ffffff;
  --danger: #7a1f1f;
  --focus: #005cc5;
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
  background: var(--card);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  text-align: center;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

/* Visually hidden but available to assistive tech */
label[for="new-todo"] {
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

#new-todo {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

#new-todo:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

button {
  font: inherit;
  cursor: pointer;
  padding: 0.6rem 1rem;
  border-radius: 4px;
  border: 2px solid var(--accent);
  background: var(--accent);
  color: var(--accent-text);
}

button:hover {
  background: #333333;
  border-color: #333333;
}

button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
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
  padding: 0.5rem 0;
  border-bottom: 1px solid #dddddd;
}

.toggle {
  width: 1.2rem;
  height: 1.2rem;
  flex: none;
  accent-color: var(--accent);
}

.toggle:focus-visible {
  outline: 3px solid var(--focus);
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
  flex: none;
  background: transparent;
  color: var(--danger);
  border-color: var(--danger);
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
}

.delete:hover {
  background: var(--danger);
  color: #ffffff;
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
  background: transparent;
  color: var(--text);
  border-color: var(--border);
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}

#clear-completed {
  width: 100%;
}

@media (prefers-reduced-motion: reduce) {
  * {
    transition: none !important;
  }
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
  var clearCompletedBtn = document.getElementById("clear-completed");
  var filterButtons = document.querySelectorAll("#filters button");

  var currentFilter = "all";
  var todos = [];

  // --- Persistence ---
  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        var parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          todos = parsed
            .filter(function (t) {
              return t && typeof t.text === "string" && t.text.trim() !== "";
            })
            .map(function (t) {
              return { text: t.text, done: !!t.done };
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
      /* storage may be unavailable; ignore */
    }
  }

  // --- Rendering ---
  function matchesFilter(todo) {
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true;
  }

  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      var li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      li.hidden = !matchesFilter(todo);

      var checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = !!todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
        todos[index].done = checkbox.checked;
        li.classList.toggle("completed", checkbox.checked);
        updateCount();
        save();
      });

      var textSpan = document.createElement("span");
      textSpan.className = "text";
      textSpan.textContent = todo.text;

      var deleteBtn = document.createElement("button");
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete " + todo.text;
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        render();
        save();
      });

      li.appendChild(checkbox);
      li.appendChild(textSpan);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    });

    updateCount();
    updateFilters();
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function updateFilters() {
    filterButtons.forEach(function (btn) {
      var active = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });
  }

  // --- Events ---
  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (text === "") return;
    todos.push({ text: text, done: false });
    input.value = "";
    render();
    save();
    input.focus();
  });

  clearCompletedBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    render();
    save();
  });

  filterButtons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      currentFilter = btn.getAttribute("data-filter");
      render();
    });
  });

  // --- Init ---
  load();
  render();
})();
```