(function () {
  "use strict";

  var STORAGE_KEY = "todos";
  var todos = [];
  var currentFilter = "all";

  var listEl = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var formEl = document.getElementById("todo-form");
  var inputEl = document.getElementById("new-todo");
  var filtersEl = document.getElementById("filters");
  var clearEl = document.getElementById("clear-completed");

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return;
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return;
      todos = parsed
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.trim() !== "";
        })
        .map(function (t) {
          return { text: t.text, done: !!t.done };
        });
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
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function updateFilters() {
    var buttons = filtersEl.querySelectorAll("button");
    buttons.forEach(function (btn) {
      btn.setAttribute("aria-pressed", btn.getAttribute("data-filter") === currentFilter ? "true" : "false");
    });
  }

  function render() {
    listEl.innerHTML = "";

    todos.forEach(function (todo, index) {
      var matches;
      if (currentFilter === "all") matches = true;
      else if (currentFilter === "active") matches = !todo.done;
      else matches = todo.done;

      if (!matches) return;

      var li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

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
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.textContent = "Delete";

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
    updateFilters();
  }

  formEl.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = inputEl.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    inputEl.value = "";
    save();
    render();
    inputEl.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest("button");
    if (!btn) return;
    currentFilter = btn.getAttribute("data-filter");
    render();
  });

  clearEl.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    save();
    render();
  });

  document.addEventListener("DOMContentLoaded", function () {
    load();
    render();
  });
})();
