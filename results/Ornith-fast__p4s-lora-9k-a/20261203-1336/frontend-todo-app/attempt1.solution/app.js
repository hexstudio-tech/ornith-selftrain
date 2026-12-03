(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filters = document.getElementById("filters");
  const clearCompletedBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (item) {
          return item && typeof item.text === "string" && item.text.length > 0;
        })
        .map(function (item) {
          return { text: item.text, done: Boolean(item.done) };
        });
    } catch (err) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (err) {
      /* ignore storage errors */
    }
  }

  function addItem(text) {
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
  }

  function render() {
    list.innerHTML = "";

    todos.forEach(function (todo, index) {
      const matches =
        currentFilter === "all" ||
        (currentFilter === "active" && !todo.done) ||
        (currentFilter === "completed" && todo.done);

      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      if (!matches) li.style.display = "none";

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      const textSpan = document.createElement("span");
      textSpan.className = "text";
      textSpan.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.className = "delete";
      deleteBtn.type = "button";
      deleteBtn.textContent = "Delete " + todo.text;

      li.appendChild(checkbox);
      li.appendChild(textSpan);
      li.appendChild(deleteBtn);

      checkbox.addEventListener("change", function () {
        toggleTodo(index, checkbox.checked);
      });

      deleteBtn.addEventListener("click", function () {
        deleteTodo(index);
      });

      list.appendChild(li);
    });

    const remaining = todos.filter(function (t) {
      return !t.done;
    }).length;

    countEl.textContent = remaining === 1 ? "1 item left" : remaining + " items left";

    const filterButtons = filters.querySelectorAll("button[data-filter]");
    filterButtons.forEach(function (btn) {
      const isActive = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();
    const text = input.value.trim();
    if (text === "") return;
    addItem(text);
    input.value = "";
    input.focus();
  });

  filters.addEventListener("click", function (event) {
    const btn = event.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
