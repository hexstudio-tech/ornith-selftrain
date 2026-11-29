I'll build a complete todo-list app. Let me carefully implement each requirement, including accessibility (explicit accessible names via `aria-label`, high-contrast colors, visible focus states, proper label/input association).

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
  --bg: #eef0f3;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #8a8f96;
  --accent: #111111;
  --accent-text: #ffffff;
  --hover: #2e2e2e;
  --focus: #1a4971;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 24px 16px;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 0 auto;
  background: var(--card);
  padding: 24px;
  border-radius: 10px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.15), 0 1px 2px rgba(0, 0, 0, 0.25);
}

h1 {
  margin: 0 0 16px;
  font-size: 1.75rem;
  text-align: center;
}

#todo-form {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 16px;
}

#todo-form label {
  font-weight: 600;
  padding-right: 4px;
}

#new-todo {
  flex: 1;
  padding: 10px 12px;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#todo-form button {
  padding: 10px 20px;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: var(--hover);
  border-color: var(--hover);
}

#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
  border-top: 2px solid var(--border);
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 4px;
  border-bottom: 1px solid #e0e2e5;
}

#todo-list .text {
  flex: 1;
  color: var(--text);
  word-break: break-word;
}

#todo-list li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

#todo-list .toggle {
  width: 20px;
  height: 20px;
  flex: 0 0 auto;
  cursor: pointer;
}

#todo-list .delete {
  flex: 0 0 auto;
  padding: 6px 10px;
  font-size: 0.9rem;
  color: var(--accent);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#todo-list .delete:hover {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}

#count {
  margin: 16px 0;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

#filters button,
#clear-completed {
  padding: 8px 14px;
  font-size: 0.95rem;
  color: var(--accent);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button:hover,
#clear-completed:hover {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
  font-weight: 600;
}

.hidden {
  display: none !important;
}

:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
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
  var filtersEl = document.getElementById('filters');
  var clearCompletedBtn = document.getElementById('clear-completed');

  var todos = load();
  var currentFilter = 'all';

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (item) {
          return item && typeof item.text === 'string' && item.text.length > 0;
        })
        .map(function (item) {
          return { text: item.text, done: !!item.done };
        });
    } catch (err) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (err) {
      /* storage unavailable; ignore */
    }
  }

  function render() {
    list.textContent = '';

    todos.forEach(function (todo, index) {
      var li = document.createElement('li');
      li.dataset.index = String(index);

      if (currentFilter === 'active' && todo.done) {
        li.classList.add('hidden');
      } else if (currentFilter === 'completed' && !todo.done) {
        li.classList.add('hidden');
      }

      var checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.className = 'toggle';
      checkbox.checked = todo.done;
      checkbox.setAttribute('aria-label', todo.text);

      var textSpan = document.createElement('span');
      textSpan.className = 'text';
      textSpan.textContent = todo.text;

      var deleteBtn = document.createElement('button');
      deleteBtn.type = 'button';
      deleteBtn.className = 'delete';
      deleteBtn.textContent = 'Delete ' + todo.text;
      deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);

      checkbox.addEventListener('change', function () {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      deleteBtn.addEventListener('click', function () {
        todos.splice(index, 1);
        save();
        render();
      });

      li.appendChild(checkbox);
      li.appendChild(textSpan);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    });

    var activeCount = 0;
    todos.forEach(function (todo) {
      if (!todo.done) activeCount++;
    });
    countEl.textContent = activeCount === 1 ? '1 item left' : activeCount + ' items left';

    var buttons = filtersEl.querySelectorAll('button[data-filter]');
    buttons.forEach(function (btn) {
      btn.setAttribute('aria-pressed', btn.dataset.filter === currentFilter ? 'true' : 'false');
    });
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();
    var text = input.value.trim();
    input.value = '';
    if (text.length === 0) return;
    todos.push({ text: text, done: false });
    save();
    render();
    input.focus();
  });

  filtersEl.addEventListener('click', function (event) {
    var btn = event.target.closest ? event.target.closest('button[data-filter]') : null;
    if (!btn) return;
    currentFilter = btn.dataset.filter;
    render();
  });

  clearCompletedBtn.addEventListener('click', function () {
    todos = todos.filter(function (todo) {
      return !todo.done;
    });
    save();
    render();
  });

  render();
})();
```