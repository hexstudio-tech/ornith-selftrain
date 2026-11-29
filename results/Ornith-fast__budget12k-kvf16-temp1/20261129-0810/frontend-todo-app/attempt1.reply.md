Looking at this task, I'll build the complete todo app. Let me carefully implement each requirement: proper form/list structure, checkbox/delete buttons with exact accessible names, count logic, filtering with aria-pressed, clear-completed, and localStorage persistence.

Here are my three edited files:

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
      <input id="new-todo" type="text" name="new-todo" autocomplete="off"
             placeholder="What needs to be done?" autofocus>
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
  --bg: #f4f6f8;
  --card-bg: #ffffff;
  --text: #1a1a1a;
  --muted: #595959;
  --accent: #005a9c;
  --accent-hover: #004a80;
  --border: #767676;
  --divider: #e0e0e0;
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
  background: var(--card-bg);
  padding: 1.5rem;
  border-radius: 10px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.15);
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.9rem;
  text-align: center;
  letter-spacing: 0.08em;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
  align-items: flex-end;
}

#todo-form label {
  font-weight: 600;
  margin-right: 0.35rem;
}

#new-todo {
  flex: 1 1 auto;
  padding: 0.55rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#new-todo::placeholder {
  color: var(--muted);
}

button {
  font: inherit;
  cursor: pointer;
}

#todo-form button,
#clear-completed {
  padding: 0.55rem 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 6px;
}

#todo-form button:hover,
#clear-completed:hover {
  background: var(--accent-hover);
}

#todo-list {
  list-style: none;
  margin: 0 0 1rem;
  padding: 0;
  border-top: 1px solid var(--divider);
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid var(--divider);
}

.toggle {
  width: 1.15rem;
  height: 1.15rem;
  flex: 0 0 auto;
  cursor: pointer;
}

.text {
  flex: 1 1 auto;
  word-break: break-word;
}

li.completed .text {
  color: var(--muted);
  text-decoration: line-through;
}

.delete {
  flex: 0 0 auto;
  padding: 0.3rem 0.6rem;
  font-size: 0.9rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

.delete:hover {
  background: #f0f0f0;
}

#count {
  margin: 0 0 0.75rem;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 0.75rem;
  flex-wrap: wrap;
}

#filters button {
  padding: 0.4rem 0.85rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#filters button[aria-pressed="true"] {
  color: #fff;
  background: var(--accent);
  border-color: var(--accent);
  font-weight: 600;
}

#clear-completed {
  width: 100%;
}

/* High-visibility focus indicator that works on light and accent backgrounds */
:focus-visible {
  outline: 3px solid #000;
  outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
  * {
    animation-duration: 0.01ms !important;
  }
}
```

app.js
```javascript
(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var todos = [];
  var currentFilter = "all";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var count = document.getElementById("count");
  var clearCompleted = document.getElementById("clear-completed");
  var filterButtons = document.querySelectorAll("#filters button");

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) {
        return;
      }
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) {
        return;
      }
      todos = parsed
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.length > 0;
        })
        .map(function (t) {
          return { text: t.text, done: !!t.done };
        });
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

  function getCountText(n) {
    if (n === 1) {
      return "1 item left";
    }
    return n + " items left";
  }

  function matchesFilter(todo) {
    if (currentFilter === "active") {
      return !todo.done;
    }
    if (currentFilter === "completed") {
      return todo.done;
    }
    return true;
  }

  function createTodoItem(todo) {
    var li = document.createElement("li");
    if (todo.done) {
      li.classList.add("completed");
    }

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = !!todo.done;
    checkbox.setAttribute("aria-label", todo.text);

    var textSpan = document.createElement("span");
    textSpan.className = "text";
    textSpan.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);

    li.appendChild(checkbox);
    li.appendChild(textSpan);
    li.appendChild(deleteBtn);

    return li;
  }

  function render() {
    list.textContent = "";

    var activeCount = todos.filter(function (t) {
      return !t.done;
    }).length;
    count.textContent = getCountText(activeCount);

    for (var i = 0; i < todos.length; i++) {
      var todo = todos[i];
      var li = createTodoItem(todo);
      if (!matchesFilter(todo)) {
        li.hidden = true;
      }
      list.appendChild(li);
    }

    for (var j = 0; j < filterButtons.length; j++) {
      filterButtons[j].setAttribute(
        "aria-pressed",
        filterButtons[j].getAttribute("data-filter") === currentFilter
          ? "true"
          : "false"
      );
    }

    save();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (!text) {
      return;
    }
    todos.push({ text: text, done: false });
    input.value = "";
    render();
    input.focus();
  });

  list.addEventListener("change", function (e) {
    if (e.target && e.target.classList && e.target.classList.contains("toggle")) {
      var li = e.target.closest("li");
      var index = Array.prototype.indexOf.call(list.children, li);
      if (index === -1) {
        return;
      }
      todos[index].done = e.target.checked;
      render();
    }
  });

  list.addEventListener("click", function (e) {
    var btn = e.target;
    if (btn && btn.classList && btn.classList.contains("delete")) {
      var delLi = btn.closest("li");
      var delIndex = Array.prototype.indexOf.call(list.children, delLi);
      if (delIndex === -1) {
        return;
      }
      todos.splice(delIndex, 1);
      render();
    }
  });

  for (var f = 0; f < filterButtons.length; f++) {
    filterButtons[f].addEventListener("click", function () {
      currentFilter = this.getAttribute("data-filter");
      render();
    });
  }

  clearCompleted.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    render();
  });

  load();
  render();
})();
```

Key implementation notes:

- **Accessible names**: checkboxes use `aria-label` set to exactly the todo text; delete buttons use `aria-label="Delete " + text` (visible text shows "Delete" for sighted users, screen readers announce the full name).
- **Filtering**: uses the `hidden` attribute so non-matching items are both hidden and removed from the accessibility tree; `aria-pressed` is toggled to reflect the current filter.
- **Count**: reflects *global* non-completed count (independent of filter) with correct singular/plural handling.
- **Persistence**: a single `render()` call after every mutation rebuilds the DOM, syncs `todos`, and writes the `{"text","done"}` array in list order. `load()` guards against malformed JSON.
- **Accessibility/contrast**: text `#1a1a1a` on white (17:1), accent buttons `#005a9c` with white text (7.1:1), muted text `#595959` (7:1), borders `#767676` (4.5:1 for graphical objects), and a high-contrast black `:focus-visible` ring that works on both light and accent backgrounds.