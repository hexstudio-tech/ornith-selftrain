I'll build a complete, accessible todo app. Here are the three files.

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
      <input id="new-todo" type="text" required aria-describedby="form-help">
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count" aria-live="polite">0 items left</p>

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
  --bg: #f4f5f7;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --border: #b0b0b0;
  --accent: #1e40af;
  --accent-hover: #16318a;
  --danger: #b91c1c;
  --danger-hover: #8a1515;
  --completed: #595959;
  --focus: #1d4ed8;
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
  font-size: 1.125rem;
  line-height: 1.5;
}

main {
  max-width: 40rem;
  margin: 0 auto;
  background: var(--card);
  padding: 2rem;
  border-radius: 0.5rem;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 1.5rem;
  text-align: center;
  font-size: 2rem;
  letter-spacing: 0.12em;
  color: var(--text);
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1.25rem;
  align-items: flex-start;
}

#todo-form label {
  padding-top: 0.65rem;
  flex-shrink: 0;
  color: var(--text);
}

#new-todo {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 0.375rem;
}

#new-todo:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

button {
  cursor: pointer;
  font-family: inherit;
  font-size: 1rem;
}

#todo-form button[type="submit"],
#clear-completed {
  padding: 0.6rem 1.25rem;
  color: #fff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 0.375rem;
}

#todo-form button[type="submit"]:hover,
#clear-completed:hover {
  background: var(--accent-hover);
}

#todo-form button[type="submit"]:focus,
#clear-completed:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 1rem;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.5rem 0.6rem;
  border: 1px solid var(--border);
  border-radius: 0.375rem;
  background: #fff;
}

#todo-list li[hidden] {
  display: none;
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex-shrink: 0;
  cursor: pointer;
  accent-color: var(--accent);
}

.toggle:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.text {
  flex: 1;
  color: var(--text);
  word-break: break-word;
}

li.completed .text {
  color: var(--completed);
  text-decoration: line-through;
}

.delete {
  padding: 0.35rem 0.6rem;
  color: var(--danger);
  background: #fff;
  border: 2px solid var(--danger);
  border-radius: 0.375rem;
  font-size: 0.875rem;
  white-space: nowrap;
}

.delete:hover {
  color: #fff;
  background: var(--danger);
}

.delete:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#count {
  margin: 0 0 1rem;
  color: var(--muted);
  font-size: 0.95rem;
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  padding: 0.45rem 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--text);
  border-radius: 0.375rem;
}

#filters button[aria-pressed="true"] {
  color: #fff;
  background: var(--text);
}

#filters button:hover {
  background: #e9ebef;
}

#filters button[aria-pressed="true"]:hover {
  background: #333;
}

#filters button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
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
  var filtersEl = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = load();
  var currentFilter = "all";

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (item) {
          return item && typeof item.text === "string";
        })
        .map(function (item) {
          return { text: item.text, done: !!item.done };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    var data = Array.prototype.map.call(list.children, function (li) {
      return { text: li.dataset.text, done: li.classList.contains("completed") };
    });
    localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  }

  function createItem(text, done) {
    var li = document.createElement("li");
    if (done) li.classList.add("completed");
    li.dataset.text = text;

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = !!done;
    checkbox.setAttribute("aria-label", text);

    var span = document.createElement("span");
    span.className = "text";
    span.textContent = text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete";
    deleteBtn.setAttribute("aria-label", "Delete " + text);

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);
    return li;
  }

  function addItem(rawText) {
    var text = rawText.trim();
    if (!text) return;
    list.appendChild(createItem(text, false));
    updateCount();
    applyFilter();
    save();
  }

  function removeItem(li) {
    li.remove();
    updateCount();
    applyFilter();
    save();
  }

  function toggleItem(li) {
    li.classList.toggle("completed");
    updateCount();
    applyFilter();
    save();
  }

  function updateCount() {
    var left = Array.prototype.filter.call(
      list.children,
      function (li) {
        return !li.classList.contains("completed");
      }
    ).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function applyFilter() {
    Array.prototype.forEach.call(list.children, function (li) {
      var isCompleted = li.classList.contains("completed");
      var visible;
      if (currentFilter === "all") visible = true;
      else if (currentFilter === "active") visible = !isCompleted;
      else visible = isCompleted;

      if (visible) li.removeAttribute("hidden");
      else li.setAttribute("hidden", "");
    });
  }

  function setFilter(filter) {
    currentFilter = filter;
    Array.prototype.forEach.call(filtersEl.children, function (btn) {
      if (btn.getAttribute("data-filter") === filter) {
        btn.setAttribute("aria-pressed", "true");
      } else {
        btn.setAttribute("aria-pressed", "false");
      }
    });
    applyFilter();
  }

  function clearCompleted() {
    var completed = Array.prototype.filter.call(
      list.children,
      function (li) {
        return li.classList.contains("completed");
      }
    );
    completed.forEach(function (li) {
      li.remove();
    });
    updateCount();
    applyFilter();
    save();
  }

  // Restore initial state
  todos.forEach(function (todo) {
    list.appendChild(createItem(todo.text, todo.done));
  });
  updateCount();
  applyFilter();

  // Add a new todo
  form.addEventListener("submit", function (e) {
    e.preventDefault();
    addItem(input.value);
    input.value = "";
    input.focus();
  });

  // Toggle done (change is best for checkboxes, works with keyboard)
  list.addEventListener("change", function (e) {
    if (e.target.classList.contains("toggle")) {
      toggleItem(e.target.closest("li"));
    }
  });

  // Delete a todo
  list.addEventListener("click", function (e) {
    if (e.target.classList.contains("delete") || e.target.closest(".delete")) {
      var li = e.target.closest("li");
      if (li) removeItem(li);
    }
  });

  // Filters
  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest("button");
    if (btn && btn.hasAttribute("data-filter")) {
      setFilter(btn.getAttribute("data-filter"));
    }
  });

  // Clear completed
  clearCompletedBtn.addEventListener("click", clearCompleted);
})();
```

Key points on how this meets the requirements:

- **Accessible names**: checkboxes use `aria-label` equal to exactly the todo text; delete buttons use `aria-label="Delete <text>"` (aria-label overrides the visible "Delete" text so the computed name is exact).
- **Toggle/delete**: uses the `change` event for checkboxes (keyboard accessible) and `click` for delete; toggling adds/removes the `completed` class on the `<li>`.
- **Count**: recomputed from not-completed items with correct singular/plural, exposed via `aria-live="polite"` on the `<p>`.
- **Filters**: exactly one `aria-pressed="true"` ("all" initially); non-matching items get `hidden` (which is `display:none`), so they aren't visible. The `li[hidden]` rule uses higher specificity than `#todo-list li` to reliably hide filtered items.
- **Persistence**: `save()` serializes items in DOM (display) order as `[{text, done}]` to `localStorage["todos"]` after every mutation; `load()` restores on startup with defensive parsing.
- **Contrast**: dark text (`#1a1a1a`) on white (~16:1), `#595959` completed text (~6:1), white on `#1e40af` (~8:1), `#b91c1c` red (~6.5:1), white on `#1a1a1a` filter-active — all exceed WCAG 2 AA. Visible `:focus` outlines are added to all interactive controls.