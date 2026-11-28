The bug is in `createItem`: I only toggle the `completed` class on checkbox `change` events, but never apply it during initial render. So when the page reloads and restores a completed todo from `localStorage`, the `<li>` never gets the `completed` class.

app.js
```js
(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filters = document.getElementById("filters");
  var clearBtn = document.getElementById("clear-completed");

  var todos = load();
  var currentFilter = "all";

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.length > 0;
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
      /* storage may be unavailable; ignore */
    }
  }

  function createItem(todo, index) {
    var li = document.createElement("li");
    li.dataset.index = String(index);
    li.hidden = true;
    li.classList.toggle("completed", Boolean(todo.done));

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = Boolean(todo.done);
    checkbox.setAttribute("aria-label", todo.text);
    checkbox.addEventListener("change", function () {
      todos[index].done = checkbox.checked;
      li.classList.toggle("completed", checkbox.checked);
      updateCount();
      applyFilter();
      save();
    });

    var span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete " + todo.text;
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.addEventListener("click", function () {
      todos.splice(index, 1);
      render();
      save();
    });

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);
    return li;
  }

  function render() {
    list.textContent = "";
    todos.forEach(function (todo, index) {
      list.appendChild(createItem(todo, index));
    });
    applyFilter();
    updateCount();
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function applyFilter() {
    var items = list.querySelectorAll("li");
    items.forEach(function (li) {
      var index = parseInt(li.dataset.index, 10);
      var todo = todos[index];
      var show = true;
      if (todo) {
        if (currentFilter === "active") show = !todo.done;
        else if (currentFilter === "completed") show = todo.done;
      }
      li.hidden = !show;
    });
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (text === "") return;
    todos.push({ text: text, done: false });
    input.value = "";
    render();
    save();
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    var btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    currentFilter = btn.getAttribute("data-filter");
    var buttons = filters.querySelectorAll("button");
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute("aria-pressed", buttons[i] === btn ? "true" : "false");
    }
    applyFilter();
  });

  clearBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    render();
    save();
  });

  render();
})();
```