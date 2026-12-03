(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var listEl = document.getElementById("todo-list");
  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var countEl = document.getElementById("count");
  var filtersEl = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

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
          return t && typeof t.text === "string";
        })
        .map(function (t) {
          return { text: t.text, done: !!t.done };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  }

  function matchesFilter(todo) {
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true; // "all"
  }

  function updateCount() {
    var left = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function renderFilters() {
    var buttons = filtersEl.querySelectorAll("button[data-filter]");
    Array.prototype.forEach.call(buttons, function (btn) {
      var active = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });
  }

  function render() {
    listEl.innerHTML = "";

    todos.forEach(function (todo, index) {
      var li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      if (!matchesFilter(todo)) li.classList.add("hidden");

      var checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      var span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      var deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete " + todo.text;
      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        save();
        render();
      });

      li.appendChild(checkbox);
      li.appendChild(span);
      li.appendChild(deleteBtn);
      listEl.appendChild(li);
    });

    updateCount();
    renderFilters();
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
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
    render();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (text === "") return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest
      ? e.target.closest("button[data-filter]")
      : null;
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
