(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var todos = [];
  var currentFilter = "all";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var count = document.getElementById("count");
  var clearCompleted = document.getElementById("clear-completed");
  var filterButtons = document.querySelectorAll("#filters button");

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) {
        return;
      }
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) {
        return;
      }
      todos = parsed
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.length > 0;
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
      /* storage may be unavailable; ignore */
    }
  }

  function getCountText(n) {
    if (n === 1) {
      return "1 item left";
    }
    return n + " items left";
  }

  function matchesFilter(todo) {
    if (currentFilter === "active") {
      return !todo.done;
    }
    if (currentFilter === "completed") {
      return todo.done;
    }
    return true;
  }

  function createTodoItem(todo) {
    var li = document.createElement("li");
    if (todo.done) {
      li.classList.add("completed");
    }

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = !!todo.done;
    checkbox.setAttribute("aria-label", todo.text);

    var textSpan = document.createElement("span");
    textSpan.className = "text";
    textSpan.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);

    li.appendChild(checkbox);
    li.appendChild(textSpan);
    li.appendChild(deleteBtn);

    return li;
  }

  function render() {
    list.textContent = "";

    var activeCount = todos.filter(function (t) {
      return !t.done;
    }).length;
    count.textContent = getCountText(activeCount);

    for (var i = 0; i < todos.length; i++) {
      var todo = todos[i];
      var li = createTodoItem(todo);
      if (!matchesFilter(todo)) {
        li.hidden = true;
      }
      list.appendChild(li);
    }

    for (var j = 0; j < filterButtons.length; j++) {
      filterButtons[j].setAttribute(
        "aria-pressed",
        filterButtons[j].getAttribute("data-filter") === currentFilter
          ? "true"
          : "false"
      );
    }

    save();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (!text) {
      return;
    }
    todos.push({ text: text, done: false });
    input.value = "";
    render();
    input.focus();
  });

  list.addEventListener("change", function (e) {
    if (e.target && e.target.classList && e.target.classList.contains("toggle")) {
      var li = e.target.closest("li");
      var index = Array.prototype.indexOf.call(list.children, li);
      if (index === -1) {
        return;
      }
      todos[index].done = e.target.checked;
      render();
    }
  });

  list.addEventListener("click", function (e) {
    var btn = e.target;
    if (btn && btn.classList && btn.classList.contains("delete")) {
      var delLi = btn.closest("li");
      var delIndex = Array.prototype.indexOf.call(list.children, delLi);
      if (delIndex === -1) {
        return;
      }
      todos.splice(delIndex, 1);
      render();
    }
  });

  for (var f = 0; f < filterButtons.length; f++) {
    filterButtons[f].addEventListener("click", function () {
      currentFilter = this.getAttribute("data-filter");
      render();
    });
  }

  clearCompleted.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    render();
  });

  load();
  render();
})();
