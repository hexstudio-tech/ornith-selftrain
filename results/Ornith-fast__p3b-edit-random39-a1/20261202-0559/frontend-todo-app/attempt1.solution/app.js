(function () {
  "use strict";

  var STORE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filtersEl = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = loadTodos();
  var currentFilter = "all";

  function loadTodos() {
    var stored = [];
    try {
      var raw = localStorage.getItem(STORE_KEY);
      if (raw) {
        var parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          stored = parsed.filter(function (item) {
            return item && typeof item.text === "string" && item.text.length > 0;
          }).map(function (item) {
            return { text: item.text, done: !!item.done };
          });
        }
      }
    } catch (err) {
      stored = [];
    }
    return stored;
  }

  function save() {
    try {
      localStorage.setItem(STORE_KEY, JSON.stringify(todos));
    } catch (err) {
      /* storage may be unavailable; ignore */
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
    render();
    renderFilters();
  }

  function isVisible(todo) {
    if (currentFilter === "all") return true;
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true;
  }

  function createTodoElement(todo, index) {
    var li = document.createElement("li");

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = !!todo.done;
    checkbox.setAttribute("aria-labelledby", "text-" + index);

    var span = document.createElement("span");
    span.className = "text";
    span.id = "text-" + index;
    span.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.textContent = "Delete " + todo.text;

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);

    checkbox.addEventListener("change", function () {
      toggleTodo(index, checkbox.checked);
    });

    deleteBtn.addEventListener("click", function () {
      deleteTodo(index);
    });

    if (todo.done) {
      li.classList.add("completed");
    }

    return li;
  }

  function renderFilters() {
    var buttons = filtersEl.querySelectorAll("button");
    for (var i = 0; i < buttons.length; i++) {
      var btn = buttons[i];
      var isCurrent = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", isCurrent ? "true" : "false");
    }
  }

  function renderCount() {
    var left = 0;
    for (var i = 0; i < todos.length; i++) {
      if (!todos[i].done) {
        left++;
      }
    }
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function render() {
    list.textContent = "";
    var frag = document.createDocumentFragment();
    for (var i = 0; i < todos.length; i++) {
      if (isVisible(todos[i])) {
        frag.appendChild(createTodoElement(todos[i], i));
      }
    }
    list.appendChild(frag);
    renderCount();
    renderFilters();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (text === "") {
      return;
    }
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest ? e.target.closest("button[data-filter]") : null;
    if (!btn) {
      return;
    }
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
