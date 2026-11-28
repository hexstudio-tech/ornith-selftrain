const KEY = 'todos';
let todos = JSON.parse(localStorage.getItem(KEY) || '[]');
let filter = 'all';
const list = document.getElementById('todo-list');

function save() { localStorage.setItem(KEY, JSON.stringify(todos)); }

function render() {
  list.replaceChildren(...todos.map((t, i) => {
    const li = document.createElement('li');
    li.classList.toggle('completed', t.done);
    li.hidden = (filter === 'active' && t.done) || (filter === 'completed' && !t.done);
    const box = document.createElement('input');
    box.type = 'checkbox';
    box.className = 'toggle';
    box.checked = t.done;
    box.setAttribute('aria-label', t.text);
    box.addEventListener('change', () => { t.done = box.checked; update(); });
    const span = document.createElement('span');
    span.className = 'text';
    span.textContent = t.text;
    const del = document.createElement('button');
    del.type = 'button';
    del.className = 'delete';
    del.textContent = '×';
    del.setAttribute('aria-label', `Delete ${t.text}`);
    del.addEventListener('click', () => { todos.splice(i, 1); update(); });
    li.append(box, span, del);
    return li;
  }));
  const left = todos.filter((t) => !t.done).length;
  document.getElementById('count').textContent = `${left} ${left === 1 ? 'item' : 'items'} left`;
  document.querySelectorAll('#filters button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.filter === filter)));
}

function update() { save(); render(); }

document.getElementById('todo-form').addEventListener('submit', (e) => {
  e.preventDefault();
  const input = document.getElementById('new-todo');
  const text = input.value.trim();
  input.value = '';
  if (text) { todos.push({ text, done: false }); update(); }
});
document.getElementById('filters').addEventListener('click', (e) => {
  if (e.target.dataset.filter) { filter = e.target.dataset.filter; render(); }
});
document.getElementById('clear-completed').addEventListener('click', () => { todos = todos.filter((t) => !t.done); update(); });
render();
