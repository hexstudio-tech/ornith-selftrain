The failure is a CSS specificity issue: my `ul#todo-list li { display: flex }` rule overrides the browser's default `[hidden] { display: none }`, so `li.hidden = true` doesn't actually shrink the element to a zero bounding box (which is what Playwright's `:visible` checks). I'll switch to an explicit `data-hidden` attribute with a dedicated CSS rule to guarantee `display: none`.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Todo List</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>Todo List</h1>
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
:root {
  --bg: #f4f5f7;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #595959;
  --border: #b5b5b5;
  --accent: #1d4ed8;
  --accent-text: #ffffff;
  --danger: #b91c1c;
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
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 1rem;
  text-align: center;
  font-size: 1.75rem;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

/* Visually hidden but available to assistive technology */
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
  border: 1px solid var(--border);
  border-radius: 6px;
}

button {
  font: inherit;
  cursor: pointer;
  padding: 0.6rem 1rem;
  border-radius: 6px;
  border: 1px solid transparent;
  background: var(--accent);
  color: var(--accent-text);
}

#todo-form button {
  flex: 0 0 auto;
}

ul#todo-list {
  list-style: none;
  margin: 0 0 0.5rem;
  padding: 0;
}

ul#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid var(--border);
}

/* Items filtered out are fully removed from layout and the accessibility tree */
ul#todo-list li[data-hidden="true"] {
  display: none !important;
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: 0 0 auto;
}

.text {
  flex: 1;
  word-break: break-word;
}

li.completed .text {
  color: var(--muted);
  text-decoration: line-through;
}

.delete {
  flex: 0 0 auto;
  background: var(--danger);
  color: #fff;
  padding: 0.4rem 0.75rem;
  font-size: 0.9rem;
}

#count {
  margin: 0.5rem 0 1rem;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  background: #fff;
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
  background: #fff;
  color: var(--text);
  border-color: var(--border);
}

:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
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
  const filtersEl = document.getElementById("filters");
  const clearCompletedEl = document.getElementById("clear-completed");

  let todos = loadFromStorage();
  let currentFilter = "all";

  function loadFromStorage() {
    let raw = "";
    try {
      raw = localStorage.getItem(STORAGE_KEY) || "";
    } catch (e) {
      return [];
    }
    if (!raw) return [];
    let parsed;
    try {
      parsed = JSON.parse(raw);
    } catch (e) {
      return [];
    }
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter(function (item) {
        return item && typeof item.text === "string";
      })
      .map(function (item) {
        return {
          text: item.text,
          done: typeof item.done === "boolean" ? item.done : false
        };
      });
  }

  function saveToStorage() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage unavailable; ignore */
    }
  }

  function createItemElement(todo) {
    const li = document.createElement("li");
    if (todo.done) {
      li.classList.add("completed");
    }

    const toggle = document.createElement("input");
    toggle.type = "checkbox";
    toggle.className = "toggle";
    toggle.checked = !!todo.done;
    toggle.setAttribute("aria-label", todo.text);

    const text = document.createElement("span");
    text.className = "text";
    text.textContent = todo.text;

    const del = document.createElement("button");
    del.type = "button";
    del.className = "delete";
    del.textContent = "Delete " + todo.text;

    li.append(toggle, text, del);
    return li;
  }

  function render() {
    list.replaceChildren();
    todos.forEach(function (todo) {
      list.append(createItemElement(todo));
    });
    updateCount();
    updateVisibility();
    saveToStorage();
  }

  function updateCount() {
    const left = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function updateVisibility() {
    const items = list.querySelectorAll("li");
    items.forEach(function (li) {
      const done = li.classList.contains("completed");
      if (currentFilter === "active") {
        li.setAttribute("data-hidden", String(done));
      } else if (currentFilter === "completed") {
        li.setAttribute("data-hidden", String(!done));
      } else {
        li.removeAttribute("data-hidden");
      }
    });
  }

  function setFilter(name) {
    currentFilter = name;
    const buttons = filtersEl.querySelectorAll("button");
    buttons.forEach(function (btn) {
      btn.setAttribute(
        "aria-pressed",
        btn.getAttribute("data-filter") === name ? "true" : "false"
      );
    });
    updateVisibility();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    input.value = "";
    render();
  });

  list.addEventListener("change", function (e) {
    if (!e.target.classList.contains("toggle")) return;
    const li = e.target.closest("li");
    const index = Array.prototype.indexOf.call(list.children, li);
    todos[index].done = e.target.checked;
    li.classList.toggle("completed", e.target.checked);
    updateCount();
    updateVisibility();
    saveToStorage();
  });

  list.addEventListener("click", function (e) {
    const del = e.target.closest("button.delete");
    if (!del) return;
    const li = del.closest("li");
    const index = Array.prototype.indexOf.call(list.children, li);
    todos.splice(index, 1);
    render();
  });

  filtersEl.addEventListener("click", function (e) {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedEl.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    render();
  });

  render();
})();
```