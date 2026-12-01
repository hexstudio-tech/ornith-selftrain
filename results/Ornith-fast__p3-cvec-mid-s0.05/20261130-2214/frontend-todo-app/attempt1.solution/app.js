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
