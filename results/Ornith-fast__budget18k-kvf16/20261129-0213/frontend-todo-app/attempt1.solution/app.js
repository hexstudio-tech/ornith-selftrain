(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  let todos = [];
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          todos = parsed
            .filter(function (t) {
              return t && typeof t.text === "string" && t.text.length > 0;
            })
            .map(function (t) {
              return { text: t.text, done: Boolean(t.done) };
            });
        }
      }
    } catch (e) {
      todos = [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage unavailable; ignore */
    }
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    save();
    render();
  }

  function toggleTodo(index, done) {
    todos[index].done = Boolean(done);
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
    const buttons = filtersEl.querySelectorAll("button");
    for (let i = 0; i < buttons.length; i++) {
      const btn = buttons[i];
      const active = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    }
    render();
  }

  function isItemVisible(todo) {
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true; // "all"
  }

  function render() {
    list.innerHTML = "";

    todos.forEach(function (todo, index) {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      if (!isItemVisible(todo)) li.classList.add("hidden");

      const toggle = document.createElement("input");
      toggle.type = "checkbox";
      toggle.className = "toggle";
      toggle.checked = Boolean(todo.done);
      toggle.setAttribute("aria-label", todo.text);
      toggle.addEventListener("change", function () {
        toggleTodo(index, toggle.checked);
      });

      const text = document.createElement("span");
      text.className = "text";
      text.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.textContent = "Delete";
      deleteBtn.addEventListener("click", function () {
        deleteTodo(index);
      });

      li.appendChild(toggle);
      li.appendChild(text);
      li.appendChild(deleteBtn);

      list.appendChild(li);
    });

    updateCount();
  }

  function updateCount() {
    const activeCount = todos.filter(function (t) {
      return !t.done;
    }).length;
    const word = activeCount === 1 ? "item" : "items";
    countEl.textContent = activeCount + " " + word + " left";
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();
    const text = input.value.trim();
    if (text.length === 0) return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (event) {
    const btn = event.target.closest("button");
    if (!btn) return;
    const filter = btn.getAttribute("data-filter");
    if (filter) setFilter(filter);
  });

  clearBtn.addEventListener("click", clearCompleted);

  load();
  setFilter(currentFilter);
})();
