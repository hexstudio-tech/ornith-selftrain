# Todo List App

I'll build a complete, accessible todo-list app. Let me create all three files with careful attention to the requirements (accessible names, contrast, persistence, filter state).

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

    <form id="todo-form" novalidate>
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" autocomplete="off" required>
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
  /* High-contrast palette (all text >= 4.5:1 against its background) */
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #424242;
  --border: #595959;
  --accent: #0b0b0b;
  --danger: #7a1f1f;
  --danger-bg: #f2f2f2;
  --focus: #0056d6;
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
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 42rem;
  margin: 0 auto;
  padding: 1.5rem 1rem 3rem;
}

h1 {
  font-size: 2rem;
  margin: 0 0 1rem;
  text-align: center;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
  align-items: flex-start;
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
  padding: 0.55rem 0.65rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--bg);
  border: 2px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

#todo-form button,
#clear-completed,
#filters button {
  padding: 0.55rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--bg);
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover,
#clear-completed:hover,
#filters button:hover {
  background: #2a2a2a;
  border-color: #2a2a2a;
}

#todo-form button:focus-visible,
#clear-completed:focus-visible,
#filters button:focus-visible,
.toggle:focus-visible,
.delete:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 0.75rem;
  padding: 0;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.5rem 0.65rem;
  border-top: 1px solid var(--border);
}

#todo-list li:first-child {
  border-top: 0;
}

#todo-list li[style*="display: none"] {
  display: none !important;
}

.toggle {
  flex: 0 0 auto;
  width: 1.25rem;
  height: 1.25rem;
  accent-color: var(--accent);
  cursor: pointer;
}

.text {
  flex: 1 1 auto;
  min-width: 0;
  word-break: break-word;
  color: var(--text);
}

li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

.delete {
  flex: 0 0 auto;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--danger);
  background: var(--danger-bg);
  border: 2px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
  white-space: nowrap;
}

.delete:hover {
  background: var(--danger);
  color: var(--bg);
}

#count {
  margin: 0.5rem 0 1rem;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  flex-wrap: wrap;
  margin-bottom: 1rem;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--bg);
}

#clear-completed {
  margin-top: 0.25rem;
}

#clear-completed:disabled {
  opacity: 0.55;
  cursor: default;
}
```

app.js
```js
(function () {
  'use strict';

  var STORAGE_KEY = 'todos';

  var form = document.getElementById('todo-form');
  var input = document.getElementById('new-todo');
  var list = document.getElementById('todo-list');
  var countEl = document.getElementById('count');
  var filters = document.getElementById('filters');
  var clearCompleted = document.getElementById('clear-completed');

  var todos = load();
  var currentFilter = 'all';
  var idCounter = 0;

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t.text === 'string' && t.text.trim() !== '';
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
      /* ignore write errors */
    }
  }

  function escapeHTML(str) {
    var div = document.createElement('div');
    div.textContent = str;
    return div.innerHTML;
  }

  function addTodo(text) {
    text = (text || '').trim();
    if (!text) return;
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

  function clearCompletedTodos() {
    todos = todos.filter(function (t) { return !t.done; });
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
  }

  function matchesFilter(todo) {
    if (currentFilter === 'active') return !todo.done;
    if (currentFilter === 'completed') return todo.done;
    return true; // 'all'
  }

  function render() {
    list.textContent = '';

    todos.forEach(function (todo, index) {
      var li = document.createElement('li');
      li.dataset.index = String(index);
      if (todo.done) li.classList.add('completed');

      if (!matchesFilter(todo)) {
        li.style.display = 'none';
      }

      var textId = 'todo-text-' + (idCounter++);

      var checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.className = 'toggle';
      checkbox.checked = Boolean(todo.done);
      checkbox.setAttribute('aria-labelledby', textId);

      var textSpan = document.createElement('span');
      textSpan.className = 'text';
      textSpan.id = textId;
      textSpan.textContent = todo.text;

      var deleteBtn = document.createElement('button');
      deleteBtn.type = 'button';
      deleteBtn.className = 'delete';
      deleteBtn.textContent = 'Delete ' + todo.text;

      checkbox.addEventListener('change', function () {
        toggleTodo(index, checkbox.checked);
      });

      deleteBtn.addEventListener('click', function () {
        deleteTodo(index);
      });

      li.appendChild(checkbox);
      li.appendChild(textSpan);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    });

    updateCount();
    updateFilters();
    updateClearButton();
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left + (left === 1 ? ' item left' : ' items left');
  }

  function updateFilters() {
    var buttons = filters.querySelectorAll('button[data-filter]');
    buttons.forEach(function (btn) {
      var isActive = btn.dataset.filter === currentFilter;
      btn.setAttribute('aria-pressed', isActive ? 'true' : 'false');
    });
  }

  function updateClearButton() {
    var hasCompleted = todos.some(function (t) { return t.done; });
    clearCompleted.disabled = !hasCompleted;
  }

  form.addEventListener('submit', function (e) {
    e.preventDefault();
    addTodo(input.value);
    input.value = '';
    input.focus();
  });

  filters.addEventListener('click', function (e) {
    var btn = e.target.closest ? e.target.closest('button[data-filter]') : null;
    if (!btn) return;
    setFilter(btn.dataset.filter);
  });

  clearCompleted.addEventListener('click', clearCompletedTodos);

  render();
})();
```

## Key implementation notes

**HTML** — `<main>` wraps everything, the form has a visually-hidden `<label for="new-todo">` (still associated for accessibility), and filters start with `"all"` pressed.

**Accessible names**
- Checkbox: `aria-labelledby` points to its text `<span>`, so the accessible name is exactly the todo text.
- Delete button: `textContent` is `"Delete " + text`, giving the required accessible name.

**Behavior**
- Submit trims text, ignores empty/whitespace, appends to the end, and clears the input.
- Toggle adds/removes the `completed` class on the `<li>`; delete removes the item.
- `#count` uses singular/plural correctly.
- Filters hide non-matching items via `display:none`; exactly one button has `aria-pressed="true"`.
- `clear-completed` removes completed items (disabled when none exist).

**Persistence** — every mutation saves `todos` to `localStorage["todos"]` as `[{text, done}]` in order; `load()` validates and restores on page start.

**WCAG 2 AA** — dark text (`#1a1a1a`, `#424242`) on white gives ≥ 4.5:1 contrast; completed state uses a strikethrough (not colour alone); visible `:focus-visible` outlines; no reliance on colour to convey state.