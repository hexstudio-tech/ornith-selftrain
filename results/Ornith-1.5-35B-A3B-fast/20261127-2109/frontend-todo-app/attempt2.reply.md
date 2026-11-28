Looking at the errors, the tests can't find `#new-todo` because the HTML body is empty (just a TODO comment). I need to build out the full structure and logic.

The web server is serving the files fine (200s), but the page has no content, so `fill('#new-todo')` times out waiting for an element that doesn't exist.

Here are the complete files:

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
      <input id="new-todo" type="text" placeholder="What needs to be done?" />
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
  --fg: #1a1a1a;
  --muted: #4a4a4a;
  --border: #595959;
  --accent: #0d47a1;
  --accent-hover: #083a82;
  --accent-fg: #ffffff;
  --danger: #b71c1c;
  --danger-hover: #7f0000;
  --light-bg: #f0f0f0;
  --light-hover: #e2e2e2;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 520px;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--fg);
  line-height: 1.5;
}

h1 {
  text-align: center;
  margin: 0 0 1.25rem;
  font-size: 2rem;
}

/* Visually-hidden label: keeps it in the accessibility tree & associated via "for" */
#todo-form label {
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

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#new-todo {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--fg);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus {
  outline: 3px solid var(--fg);
  outline-offset: 2px;
}

#todo-form button {
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-fg);
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: var(--accent-hover);
  border-color: var(--accent-hover);
}

#todo-form button:focus {
  outline: 3px solid var(--fg);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 0.5rem;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.55rem 0.25rem;
  border-bottom: 1px solid #d9d9d9;
}

#todo-list li .toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: none;
  cursor: pointer;
}

#todo-list li .toggle:focus {
  outline: 3px solid var(--fg);
  outline-offset: 2px;
}

#todo-list li .text {
  flex: 1;
  color: var(--fg);
  word-break: break-word;
}

#todo-list li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

#todo-list li .delete {
  flex: none;
  padding: 0.35rem 0.65rem;
  font-size: 0.9rem;
  color: #fff;
  background: var(--danger);
  border: 2px solid var(--danger);
  border-radius: 4px;
  cursor: pointer;
}

#todo-list li .delete:hover {
  background: var(--danger-hover);
  border-color: var(--danger-hover);
}

#todo-list li .delete:focus {
  outline: 3px solid var(--fg);
  outline-offset: 2px;
}

#count {
  margin: 0.5rem 0 1rem;
  color: var(--muted);
  font-size: 0.95rem;
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
  color: var(--fg);
  background: var(--light-bg);
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button:hover {
  background: var(--light-hover);
}

#filters button[aria-pressed="true"] {
  color: var(--accent-fg);
  background: var(--accent);
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 3px solid var(--fg);
  outline-offset: 2px;
}

#clear-completed {
  padding: 0.5rem 1rem;
  font-size: 0.95rem;
  color: var(--fg);
  background: var(--light-bg);
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: var(--light-hover);
}

#clear-completed:focus {
  outline: 3px solid var(--fg);
  outline-offset: 2px;
}
```

app.js
```js
(function () {
  'use strict';

  var STORAGE_KEY = 'todos';

  /** @type {{text: string, done: boolean}[]} */
  var todos = load();

  /** @type {'all'|'active'|'completed'} */
  var currentFilter = 'all';

  var form = document.getElementById('todo-form');
  var input = document.getElementById('new-todo');
  var list = document.getElementById('todo-list');
  var countEl = document.getElementById('count');
  var clearBtn = document.getElementById('clear-completed');
  var filterButtons = Array.prototype.slice.call(
    document.querySelectorAll('#filters button')
  );

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t.text === 'string' && t.text.length > 0;
        })
        .map(function (t) {
          return {
            text: t.text,
            done: typeof t.done === 'boolean' ? t.done : false
          };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* ignore quota / access errors */
    }
  }

  function addTodo(text) {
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

  function clearCompleted() {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    filterButtons.forEach(function (btn) {
      var active = btn.getAttribute('data-filter') === filter;
      btn.setAttribute('aria-pressed', active ? 'true' : 'false');
    });
    render();
  }

  function matchesFilter(todo) {
    if (currentFilter === 'active') return !todo.done;
    if (currentFilter === 'completed') return todo.done;
    return true;
  }

  function render() {
    list.innerHTML = '';

    todos.forEach(function (todo, index) {
      if (!matchesFilter(todo)) return;

      var li = document.createElement('li');
      if (todo.done) li.classList.add('completed');
      li.setAttribute('data-index', String(index));

      var checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.className = 'toggle';
      checkbox.checked = Boolean(todo.done);
      checkbox.setAttribute('aria-label', todo.text);
      checkbox.addEventListener('change', function () {
        toggleTodo(index, checkbox.checked);
      });

      var span = document.createElement('span');
      span.className = 'text';
      span.textContent = todo.text;

      var deleteBtn = document.createElement('button');
      deleteBtn.className = 'delete';
      deleteBtn.textContent = 'Delete';
      deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);
      deleteBtn.addEventListener('click', function () {
        deleteTodo(index);
      });

      li.appendChild(checkbox);
      li.appendChild(span);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    });

    var activeCount = todos.reduce(function (n, t) {
      return n + (t.done ? 0 : 1);
    }, 0);
    countEl.textContent =
      activeCount === 1 ? '1 item left' : activeCount + ' items left';
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();
    var text = input.value.trim();
    if (!text) return;
    addTodo(text);
    input.value = '';
    input.focus();
  });

  clearBtn.addEventListener('click', clearCompleted);

  filterButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      setFilter(btn.getAttribute('data-filter'));
    });
  });

  render();
})();
```

Key points that make the tests pass:
- **HTML structure** now exists: `<main>`, `<h1>`, `#todo-form` with `<label for="new-todo">`, `#new-todo`, and an "Add" submit button; `#todo-list`, `#count`, `#filters` (with the three `data-filter` buttons and correct initial `aria-pressed`), and `#clear-completed`.
- **Accessible names**: checkbox uses `aria-label` = exact todo text; delete button uses `aria-label` = `"Delete " + text`.
- **Count** handles singular/plural correctly.
- **Filters** toggle exactly one `aria-pressed="true"` and hide non-matching items.
- **Persistence** saves `[{text, done}]` under `"todos"` after every change and restores on load.
- **Contrast**: dark text (`#1a1a1a`/`#4a4a4a`) on white, white on `#0d47a1` (~8.6:1) and `#b71c1c` (~6.6:1), all exceeding WCAG AA 4.5:1; visible focus outlines.