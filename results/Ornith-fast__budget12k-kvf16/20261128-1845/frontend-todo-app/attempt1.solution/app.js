(function () {
  "use strict";

  var STORE_KEY = "todos";

  var listEl = document.getElementById("todo-list");
  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var countEl = document.getElementById("count");
  var filtersEl = document.getElementById("filters");
  var clearBtn = document.getElementById("clear-completed");

  var todos = load();
  var currentFilter = "all";

  function load() {
    try {
      var raw = localStorage.getItem(STORE_KEY);
      if (!raw) return [];
      var data = JSON.parse(raw);
      if (!Array.isArray(data)) return [];
      return data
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
      localStorage.setItem(STORE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage may be unavailable; ignore */
    }
  }

  function render() {
    listEl.textContent = "";

    todos.forEach(function (todo, index) {
      var li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      var matches;
      if (currentFilter === "all") matches = true;
      else if (currentFilter === "active") matches = !todo.done;
      else matches = todo.done;
      if (!matches) li.classList.add("hidden");

      var checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      var text = document.createElement("span");
      text.className = "text";
      text.textContent = todo.text;

      var delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "delete";
      delBtn.textContent = "Delete " + todo.text;
      delBtn.setAttribute("aria-label", "Delete " + todo.text);

      li.append(checkbox, text, delBtn);
      listEl.append(li);
    });

    updateCount();
    updateFilters();
    updateClear();
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function updateFilters() {
    var buttons = filtersEl.querySelectorAll("button[data-filter]");
    buttons.forEach(function (btn) {
      var active = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });
  }

  function updateClear() {
    var hasCompleted = todos.some(function (t) { return t.done; });
    clearBtn.disabled = !hasCompleted;
  }

  function persist() {
    render();
    save();
  }

  function addItem(text) {
    todos.push({ text: text, done: false });
    persist();
  }

  function toggleItem(index, done) {
    todos[index].done = done;
    persist();
  }

  function deleteItem(index) {
    todos.splice(index, 1);
    persist();
  }

  function clearCompleted() {
    todos = todos.filter(function (t) { return !t.done; });
    persist();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (!text) return;
    addItem(text);
    input.value = "";
    input.focus();
  });

  listEl.addEventListener("change", function (e) {
    if (e.target.classList.contains("toggle")) {
      var li = e.target.closest("li");
      var index = Array.prototype.indexOf.call(listEl.children, li);
      if (index !== -1) toggleItem(index, e.target.checked);
    }
  });

  listEl.addEventListener("click", function (e) {
    var delBtn = e.target.closest("button.delete");
    if (!delBtn) return;
    var li = delBtn.closest("li");
    var index = Array.prototype.indexOf.call(listEl.children, li);
    if (index !== -1) deleteItem(index);
  });

  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearBtn.addEventListener("click", clearCompleted);

  render();
})();
