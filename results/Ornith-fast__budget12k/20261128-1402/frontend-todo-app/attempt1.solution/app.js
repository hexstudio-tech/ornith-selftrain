(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filters = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = load();
  var currentFilter = "all";

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) {
        return [];
      }
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) {
        return [];
      }
      return parsed
        .filter(function (t) {
          return t && typeof t.text === "string";
        })
        .map(function (t) {
          return { text: t.text, done: Boolean(t.done) };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    var data = todos.map(function (t) {
      return { text: t.text, done: t.done };
    });
    localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    save();
    render();
  }

  function toggleTodo(index) {
    todos[index].done = !todos[index].done;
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
  }

  function createTodoElement(todo, index) {
    var li = document.createElement("li");
    li.dataset.index = String(index);

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = Boolean(todo.done);
    checkbox.setAttribute("aria-label", todo.text);

    var textEl = document.createElement("span");
    textEl.className = "text";
    textEl.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.textContent = "Delete";

    li.appendChild(checkbox);
    li.appendChild(textEl);
    li.appendChild(deleteBtn);

    return li;
  }

  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      var li = createTodoElement(todo, index);

      if (todo.done) {
        li.classList.add("completed");
      }

      var matches;
      if (currentFilter === "all") {
        matches = true;
      } else if (currentFilter === "active") {
        matches = !todo.done;
      } else {
        matches = todo.done;
      }

      if (!matches) {
        li.classList.add("hidden");
      }

      list.appendChild(li);
    });

    var leftCount = 0;
    todos.forEach(function (t) {
      if (!t.done) {
        leftCount++;
      }
    });
    countEl.textContent = leftCount === 1 ? "1 item left" : leftCount + " items left";

    filters.querySelectorAll("button[data-filter]").forEach(function (btn) {
      var isActive = btn.dataset.filter === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });

    var hasCompleted = todos.some(function (t) {
      return t.done;
    });
    clearCompletedBtn.style.display = hasCompleted ? "" : "none";
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (!text) {
      return;
    }
    addTodo(text);
    input.value = "";
    input.focus();
  });

  list.addEventListener("change", function (e) {
    var checkbox = e.target.closest(".toggle");
    if (!checkbox) {
      return;
    }
    var li = checkbox.closest("li");
    toggleTodo(Number(li.dataset.index));
  });

  list.addEventListener("click", function (e) {
    var deleteBtn = e.target.closest(".delete");
    if (!deleteBtn) {
      return;
    }
    var li = deleteBtn.closest("li");
    deleteTodo(Number(li.dataset.index));
  });

  filters.addEventListener("click", function (e) {
    var btn = e.target.closest("button[data-filter]");
    if (!btn) {
      return;
    }
    setFilter(btn.dataset.filter);
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
