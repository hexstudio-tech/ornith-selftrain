I'll build the complete todo app. Let me carefully address each requirement: proper accessible names via `aria-label`, correct count pluralization, filter state with `aria-pressed`, persistence, and WCAG-compliant contrast/focus.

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
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #444444;
  --border: #595959;
  --accent: #004a80;
  --accent-text: #ffffff;
  --danger: #8f001c;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 0 auto;
}

h1 {
  text-align: center;
  margin-top: 0;
  margin-bottom: 1.5rem;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#todo-form label {
  font-weight: 600;
  display: flex;
  align-items: center;
}

#todo-form input {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#todo-form input:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button {
  padding: 0.6rem 1.2rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: #003a66;
}

#todo-form button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  padding: 0;
  margin: 0 0 1rem 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.5rem 0.25rem;
  border-bottom: 1px solid #cccccc;
}

#todo-list li[hidden] {
  display: none;
}

#todo-list .toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex-shrink: 0;
  cursor: pointer;
}

#todo-list .toggle:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#todo-list .text {
  flex: 1;
  color: var(--text);
}

#todo-list li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

#todo-list .delete {
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  color: var(--danger);
  background: #fff;
  border: 2px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
}

#todo-list .delete:hover {
  background: var(--danger);
  color: #fff;
}

#todo-list .delete:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#count {
  font-size: 0.95rem;
  color: var(--muted);
  margin: 0.5rem 0 1rem;
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin: 0 0 1rem;
  flex-wrap: wrap;
}

#filters button {
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button:hover {
  background: #f0f0f0;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  padding: 0.5rem 1rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #f0f0f0;
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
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
  var filters = document.getElementById('filters');
  var clearCompletedBtn = document.getElementById('clear-completed');

  var todos = [];
  var currentFilter = 'all';

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        var parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          todos = parsed
            .filter(function (t) {
              return t && typeof t.text === 'string' && t.text.length > 0;
            })
            .map(function (t) {
              return { text: t.text, done: Boolean(t.done) };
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
      /* ignore storage errors */
    }
  }

  function updateCount() {
    var left = 0;
    for (var i = 0; i < todos.length; i++) {
      if (!todos[i].done) left++;
    }
    countEl.textContent = left === 1 ? '1 item left' : left + ' items left';
  }

  function updateFilters() {
    var buttons = filters.querySelectorAll('button[data-filter]');
    for (var i = 0; i < buttons.length; i++) {
      var isActive = buttons[i].getAttribute('data-filter') === currentFilter;
      buttons[i].setAttribute('aria-pressed', isActive ? 'true' : 'false');
    }
  }

  function render() {
    list.innerHTML = '';

    for (var i = 0; i < todos.length; i++) {
      var todo = todos[i];

      var li = document.createElement('li');
      if (todo.done) {
        li.classList.add('completed');
      }

      var visible = true;
      if (currentFilter === 'active') {
        visible = !todo.done;
      } else if (currentFilter === 'completed') {
        visible = todo.done;
      }
      li.hidden = !visible;

      var checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.className = 'toggle';
      checkbox.checked = todo.done;
      checkbox.setAttribute('aria-label', todo.text);
      checkbox.addEventListener('change', function () {
        todos[i].done = checkbox.checked;
        save();
        render();
      });

      var span = document.createElement('span');
      span.className = 'text';
      span.textContent = todo.text;

      var deleteBtn = document.createElement('button');
      deleteBtn.className = 'delete';
      deleteBtn.setAttribute('type', 'button');
      deleteBtn.textContent = 'Delete ' + todo.text;
      deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);
      deleteBtn.addEventListener('click', function () {
        todos.splice(i, 1);
        save();
        render();
      });

      li.appendChild(checkbox);
      li.appendChild(span);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    }

    updateCount();
    updateFilters();
  }

  form.addEventListener('submit', function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (text === '') return;
    todos.push({ text: text, done: false });
    input.value = '';
    save();
    render();
    input.focus();
  });

  filters.addEventListener('click', function (e) {
    var btn = e.target.closest('button[data-filter]');
    if (!btn) return;
    currentFilter = btn.getAttribute('data-filter');
    render();
  });

  clearCompletedBtn.addEventListener('click', function () {
    todos = todos.filter(function (t) { return !t.done; });
    save();
    render();
  });

  load();
  render();
})();
```