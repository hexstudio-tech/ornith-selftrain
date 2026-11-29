The bug is in `render()`: I never add the `completed` class to the `<li>` based on `todo.done`. The checkbox `checked` state is restored, but the visual `completed` class is not applied, so the toggled/restored items never get the class. Let me fix this.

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

      if (todo.done) {
        li.classList.add('completed');
      }

      if ((currentFilter === 'active' && todo.done) ||
          (currentFilter === 'completed' && !todo.done)) {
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

The fix: in `render()`, I now add `li.classList.add('completed')` whenever `todo.done` is true. Previously the checkbox's checked state was restored, but the `<li>`'s `completed` class was never applied on re-render, so both the toggle test and the persistence-on-reload test failed their `toHaveClass` assertions.