The root cause is a classic JavaScript closure bug: I used `var i` in the `render()` loop, so every event handler closed over the *same* `i`, which ends up equal to `todos.length` after the loop finishes. When a checkbox change or delete click fired, `todos[i]` was `undefined`, throwing inside the handler before `save()` ran — leaving localStorage unchanged (`done: false`).

The fix is to iterate with `forEach`, which gives each handler its own correct index.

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

    todos.forEach(function (todo, i) {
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
    });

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