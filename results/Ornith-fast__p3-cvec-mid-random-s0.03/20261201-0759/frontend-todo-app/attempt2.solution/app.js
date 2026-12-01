(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filters = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";
  let listItems = []; // parallel to `todos`; one <li> per todo

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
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
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage may be unavailable; ignore */
    }
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    buildItem(todos.length - 1);
    save();
    updateCount();
    applyFilter();
  }

  function toggleTodo(index, done) {
    todos[index].done = done;
    listItems[index].classList.toggle("completed", done);
    listItems[index].querySelector(".toggle").checked = done;
    save();
    updateCount();
    applyFilter();
  }

  function deleteTodo(index) {
    todos.splice(index, 1);
    listItems.splice(index, 1);
    save();
    updateCount();
    applyFilter();
  }

  function clearCompleted() {
    let changed = false;
    for (let i = todos.length - 1; i >= 0; i--) {
      if (todos[i].done) {
        todos.splice(i, 1);
        listItems.splice(i, 1);
        changed = true;
      }
    }
    if (changed) {
      save();
      updateCount();
      applyFilter();
    }
  }

  function setFilter(filter) {
    currentFilter = filter;
    applyFilter();
  }

  function buildItem(index) {
    const todo = todos[index];

    const li = document.createElement("li");
    if (todo.done) li.classList.add("completed");

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = todo.done;
    checkbox.setAttribute("aria-label", todo.text);
    checkbox.addEventListener("change", function () {
      toggleTodo(index, checkbox.checked);
    });

    const span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete " + todo.text;
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.addEventListener("click", function () {
      deleteTodo(index);
    });

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);

    listItems.push(li);
    list.appendChild(li);
  }

  function updateCount() {
    const remaining = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent =
      remaining === 1 ? "1 item left" : remaining + " items left";
  }

  function applyFilter() {
    listItems.forEach(function (li, i) {
      const todo = todos[i];
      let visible = true;
      if (currentFilter === "active") visible = !todo.done;
      else if (currentFilter === "completed") visible = todo.done;
      if (visible) li.removeAttribute("hidden");
      else li.setAttribute("hidden", "");
    });

    filters.querySelectorAll("button").forEach(function (btn) {
      const isActive = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });
  }

  function render() {
    list.innerHTML = "";
    listItems = [];
    todos.forEach(function (_, index) {
      buildItem(index);
    });
    applyFilter();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    const btn = e.target.closest("button");
    if (!btn) return;
    const filter = btn.getAttribute("data-filter");
    if (filter) setFilter(filter);
  });

  clearBtn.addEventListener("click", function () {
    clearCompleted();
  });

  render();
})();
