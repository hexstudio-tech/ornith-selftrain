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
