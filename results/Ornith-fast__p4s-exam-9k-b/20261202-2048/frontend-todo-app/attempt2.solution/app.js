(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filters = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = loadFromStorage();
  var currentFilter = "all";
  var idCounter = 0;

  function makeId() {
    if (typeof crypto !== "undefined" && crypto.randomUUID) {
      return crypto.randomUUID();
    }
    idCounter += 1;
    return "todo-" + Date.now().toString(36) + "-" + idCounter;
  }

  function loadFromStorage() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t === "object" && typeof t.text === "string";
        })
        .map(function (t) {
          return { id: makeId(), text: t.text, done: Boolean(t.done) };
        });
    } catch (e) {
      return [];
    }
  }

  function saveToStorage() {
    try {
      localStorage.setItem(
        STORAGE_KEY,
        JSON.stringify(todos.map(function (t) {
          return { text: t.text, done: t.done };
        }))
      );
    } catch (e) {
      /* storage may be unavailable; ignore */
    }
  }

  function createItem(todo) {
    var li = document.createElement("li");
    li.dataset.id = todo.id;

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = todo.done;
    checkbox.setAttribute("aria-label", todo.text);

    checkbox.addEventListener("change", function () {
      todo.done = checkbox.checked;
      li.classList.toggle("completed", checkbox.checked);
      refresh();
    });

    var text = document.createElement("span");
    text.className = "text";
    text.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);

    deleteBtn.addEventListener("click", function () {
      todos = todos.filter(function (t) {
        return t.id !== todo.id;
      });
      li.remove();
      refresh();
    });

    li.appendChild(checkbox);
    li.appendChild(text);
    li.appendChild(deleteBtn);

    if (todo.done) {
      li.classList.add("completed");
    }

    return li;
  }

  function updateCount() {
    var left = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function applyFilter() {
    var items = list.querySelectorAll("li");
    for (var i = 0; i < items.length; i++) {
      var li = items[i];
      var todo = todos.find(function (t) {
        return t.id === li.dataset.id;
      });
      if (!todo) {
        li.hidden = true;
        continue;
      }
      if (currentFilter === "active") {
        li.hidden = Boolean(todo.done);
      } else if (currentFilter === "completed") {
        li.hidden = !Boolean(todo.done);
      } else {
        li.hidden = false;
      }
    }
  }

  function refresh() {
    updateCount();
    saveToStorage();
    applyFilter();
  }

  function addItem(rawText) {
    var text = (rawText || "").trim();
    if (!text) return;
    var todo = { id: makeId(), text: text, done: false };
    todos.push(todo);
    list.appendChild(createItem(todo));
    input.value = "";
    refresh();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    addItem(input.value);
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    var btn = e.target.closest ? e.target.closest("button[data-filter]") : null;
    if (!btn) return;
    currentFilter = btn.dataset.filter;
    var buttons = filters.querySelectorAll("button");
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute(
        "aria-pressed",
        buttons[i] === btn ? "true" : "false"
      );
    }
    applyFilter();
  });

  clearCompletedBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    var completed = list.querySelectorAll("li.completed");
    for (var i = 0; i < completed.length; i++) {
      completed[i].remove();
    }
    refresh();
  });

  function render() {
    list.textContent = "";
    todos.forEach(function (todo) {
      list.appendChild(createItem(todo));
    });
    refresh();
  }

  render();
})();
