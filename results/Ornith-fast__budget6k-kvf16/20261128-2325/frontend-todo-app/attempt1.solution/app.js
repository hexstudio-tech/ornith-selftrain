(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var listEl = document.getElementById("todo-list");
  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var countEl = document.getElementById("count");
  var filtersEl = document.getElementById("filters");
  var clearBtn = document.getElementById("clear-completed");

  var todos = [];
  var currentFilter = "all";

  function loadTodos() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed.filter(
        function (t) {
          return t && typeof t.text === "string";
        }
      ).map(function (t) {
        return { text: t.text, done: Boolean(t.done) };
      });
    } catch (e) {
      return [];
    }
  }

  function saveTodos() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage may be unavailable; ignore */
    }
  }

  function escapeForAttr(text) {
    return text
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent =
      left === 1 ? "1 item left" : left + " items left";
  }

  function updateFilters() {
    var buttons = filtersEl.querySelectorAll("button[data-filter]");
    Array.prototype.forEach.call(buttons, function (btn) {
      btn.setAttribute(
        "aria-pressed",
        btn.getAttribute("data-filter") === currentFilter ? "true" : "false"
      );
    });
  }

  function matchesFilter(todo) {
    if (currentFilter === "all") return true;
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true;
  }

  function render() {
    listEl.innerHTML = "";

    todos.forEach(function (todo, index) {
      if (!matchesFilter(todo)) return;

      var li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      li.dataset.index = String(index);

      var checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = Boolean(todo.done);
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
        todos[index].done = checkbox.checked;
        saveTodos();
        render();
      });

      var span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      var deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.textContent = "\u00d7";
      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        saveTodos();
        render();
      });

      li.append(checkbox, span, deleteBtn);
      listEl.append(li);
    });

    updateCount();
    updateFilters();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    input.value = "";
    saveTodos();
    render();
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest ? e.target.closest("button[data-filter]") : null;
    if (!btn) return;
    currentFilter = btn.getAttribute("data-filter");
    render();
  });

  clearBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    saveTodos();
    render();
  });

  todos = loadTodos();
  render();
})();
