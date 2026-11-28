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
  --bg: #ffffff;
  --page-bg: #ececec;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #bfbfbf;
  --accent: #232323;
  --danger: #7a1f1f;
  --line: #e2e2e2;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--page-bg);
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 0 auto;
  background: var(--bg);
  padding: 2rem;
  border-radius: 8px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 1.25rem;
  text-align: center;
  font-weight: 700;
  letter-spacing: 0.12em;
  color: var(--text);
}

/* Accessible name for the (visually hidden) label */
label[for="new-todo"] {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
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
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 4px;
}

#new-todo:focus {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button[type="submit"] {
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 4px;
  cursor: pointer;
}

#todo-form button[type="submit"]:hover {
  background: #000000;
}

#todo-form button[type="submit"]:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid var(--line);
}

/* Ensure filtered-out items stay hidden despite the flex rule above */
#todo-list li[hidden] {
  display: none;
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: none;
  cursor: pointer;
}

.toggle:focus {
  outline: 2px solid var(--accent);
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
  color: var(--danger);
  background: transparent;
  border: 1px solid var(--danger);
  border-radius: 4px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger);
  color: #ffffff;
}

.delete:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

#count {
  margin: 1rem 0;
  font-size: 0.9rem;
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
  font-size: 0.9rem;
  color: var(--muted);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#filters button:hover {
  color: var(--text);
  border-color: var(--accent);
}

#filters button[aria-pressed="true"] {
  color: #ffffff;
  background: var(--accent);
  border-color: var(--accent);
}

#filters button:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 0.6rem;
  font-size: 0.9rem;
  color: var(--text);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#clear-completed:hover {
  color: #ffffff;
  background: var(--accent);
  border-color: var(--accent);
}

#clear-completed:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
```

app.js
```js
(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filters = document.getElementById("filters");
  var clearBtn = document.getElementById("clear-completed");

  var todos = load();
  var currentFilter = "all";

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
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
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage may be unavailable; ignore */
    }
  }

  function createItem(todo, index) {
    var li = document.createElement("li");
    li.dataset.index = String(index);
    li.hidden = true;

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = Boolean(todo.done);
    checkbox.setAttribute("aria-label", todo.text);
    checkbox.addEventListener("change", function () {
      todos[index].done = checkbox.checked;
      li.classList.toggle("completed", checkbox.checked);
      updateCount();
      applyFilter();
      save();
    });

    var span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete " + todo.text;
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.addEventListener("click", function () {
      todos.splice(index, 1);
      render();
      save();
    });

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);
    return li;
  }

  function render() {
    list.textContent = "";
    todos.forEach(function (todo, index) {
      list.appendChild(createItem(todo, index));
    });
    applyFilter();
    updateCount();
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function applyFilter() {
    var items = list.querySelectorAll("li");
    items.forEach(function (li) {
      var index = parseInt(li.dataset.index, 10);
      var todo = todos[index];
      var show = true;
      if (todo) {
        if (currentFilter === "active") show = !todo.done;
        else if (currentFilter === "completed") show = todo.done;
      }
      li.hidden = !show;
    });
  }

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

  filters.addEventListener("click", function (e) {
    var btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    currentFilter = btn.getAttribute("data-filter");
    var buttons = filters.querySelectorAll("button");
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute("aria-pressed", buttons[i] === btn ? "true" : "false");
    }
    applyFilter();
  });

  clearBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    render();
    save();
  });

  render();
})();
```