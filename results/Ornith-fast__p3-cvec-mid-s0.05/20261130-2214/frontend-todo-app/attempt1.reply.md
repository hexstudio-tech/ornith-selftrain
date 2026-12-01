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
    <h1>todos</h1>

    <form id="todo-form">
      <label for="new-todo">What needs to be done?</label>
      <input id="new-todo" type="text" required placeholder="e.g. Buy milk" autocomplete="off">
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <div id="filters">
      <button type="button" data-filter="all" aria-pressed="true">All</button>
      <button type="button" data-filter="active" aria-pressed="false">Active</button>
      <button type="button" data-filter="completed" aria-pressed="false">Completed</button>
    </div>

    <button id="clear-completed" type="button">Clear completed</button>

    <p id="count">0 items left</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #eef1f5;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #3a3a3a;
  --border: #cfd6de;
  --accent: #2563eb;
  --accent-hover: #1d4ed8;
  --danger: #b91c1c;
  --danger-hover: #991b1b;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  min-height: 100vh;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
  display: flex;
  justify-content: center;
  padding: 40px 16px;
}

main {
  width: 100%;
  max-width: 480px;
  background: var(--card);
  border-radius: 12px;
  box-shadow: 0 8px 30px rgba(0, 0, 0, 0.12);
  padding: 28px;
}

h1 {
  text-align: center;
  font-size: 2.4rem;
  margin: 0 0 20px;
  letter-spacing: -0.5px;
}

#todo-form {
  display: flex;
  gap: 8px;
  margin-bottom: 20px;
}

/* Visually hidden label (still announced by assistive tech) */
#todo-form label {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
}

#new-todo {
  flex: 1;
  padding: 12px 14px;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

#new-todo:focus {
  outline: none;
  border-color: var(--accent);
  box-shadow: 0 0 0 3px rgba(37, 99, 235, 0.25);
}

#todo-form button {
  padding: 12px 20px;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: none;
  border-radius: 8px;
  cursor: pointer;
}

#todo-form button:hover { background: var(--accent-hover); }

#todo-list {
  list-style: none;
  margin: 0 0 20px;
  padding: 0;
}

.todo-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 4px;
  border-bottom: 1px solid var(--border);
}

.todo-item:last-child { border-bottom: none; }

.toggle {
  width: 20px;
  height: 20px;
  flex: none;
  accent-color: var(--accent);
  cursor: pointer;
}

.text {
  flex: 1;
  font-size: 1.05rem;
  color: var(--text);
  word-break: break-word;
}

li.completed .text {
  text-decoration: line-through;
  color: #6b7280;
}

.delete {
  flex: none;
  padding: 8px 12px;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--danger);
  background: transparent;
  border: 2px solid var(--danger);
  border-radius: 8px;
  cursor: pointer;
}

.delete:hover { background: var(--danger); color: #fff; }

#filters {
  display: flex;
  gap: 8px;
  justify-content: center;
  margin-bottom: 16px;
}

#filters button {
  padding: 8px 16px;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--muted);
  background: transparent;
  border: 2px solid var(--border);
  border-radius: 8px;
  cursor: pointer;
}

#filters button:hover { border-color: var(--accent); color: var(--accent); }

#filters button[aria-pressed="true"] {
  background: var(--accent);
  border-color: var(--accent);
  color: #fff;
}

#clear-completed {
  display: block;
  width: 100%;
  padding: 12px;
  font-size: 1rem;
  font-weight: 600;
  color: var(--muted);
  background: transparent;
  border: 2px solid var(--border);
  border-radius: 8px;
  cursor: pointer;
  margin-bottom: 16px;
}

#clear-completed:hover { border-color: var(--danger); color: var(--danger); }

#count {
  text-align: center;
  font-size: 0.95rem;
  color: var(--muted);
  margin: 0;
}
```

app.js
```js
const STORAGE_KEY = 'todos';

const listEl = document.getElementById('todo-list');
const form = document.getElementById('todo-form');
const input = document.getElementById('new-todo');
const countEl = document.getElementById('count');
const filtersEl = document.getElementById('filters');
const clearCompletedBtn = document.getElementById('clear-completed');

let todos = load();
let currentFilter = 'all';

function load() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const data = JSON.parse(raw);
    if (!Array.isArray(data)) return [];
    return data
      .filter((t) => t && typeof t.text === 'string')
      .map((t) => ({ text: t.text, done: Boolean(t.done) }));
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

function addItem(text) {
  todos.push({ text, done: false });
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
  todos = todos.filter((t) => !t.done);
  save();
  render();
}

function setFilter(filter) {
  currentFilter = filter;
  render();
}

function render() {
  listEl.innerHTML = '';

  todos.forEach((todo, i) => {
    const li = document.createElement('li');
    if (todo.done) li.classList.add('completed');

    const matches =
      currentFilter === 'all' ||
      (currentFilter === 'active' && !todo.done) ||
      (currentFilter === 'completed' && todo.done);
    li.hidden = !matches;

    const label = document.createElement('label');
    label.className = 'todo-item';

    const checkbox = document.createElement('input');
    checkbox.type = 'checkbox';
    checkbox.className = 'toggle';
    checkbox.checked = todo.done;
    checkbox.id = 'toggle-' + i;
    checkbox.setAttribute('aria-labelledby', 'text-' + i);
    checkbox.addEventListener('change', () => toggleTodo(i, checkbox.checked));

    const text = document.createElement('span');
    text.className = 'text';
    text.id = 'text-' + i;
    text.textContent = todo.text;

    const deleteBtn = document.createElement('button');
    deleteBtn.type = 'button';
    deleteBtn.className = 'delete';
    deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);
    deleteBtn.addEventListener('click', () => deleteTodo(i));

    label.append(checkbox, text, deleteBtn);
    li.append(label);
    listEl.appendChild(li);
  });

  const remaining = todos.filter((t) => !t.done).length;
  countEl.textContent =
    remaining === 1 ? '1 item left' : remaining + ' items left';

  ['all', 'active', 'completed'].forEach((f) => {
    const btn = filtersEl.querySelector('[data-filter="' + f + '"]');
    btn.setAttribute('aria-pressed', f === currentFilter ? 'true' : 'false');
  });
}

form.addEventListener('submit', (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  addItem(text);
  input.value = '';
  input.focus();
});

clearCompletedBtn.addEventListener('click', clearCompleted);

filtersEl.addEventListener('click', (e) => {
  const btn = e.target.closest('[data-filter]');
  if (!btn) return;
  setFilter(btn.dataset.filter);
});

render();
```