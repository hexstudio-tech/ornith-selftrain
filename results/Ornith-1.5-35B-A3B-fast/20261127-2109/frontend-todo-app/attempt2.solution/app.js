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
