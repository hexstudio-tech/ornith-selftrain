(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  const filterButtons = {
    all: filtersEl.querySelector('button[data-filter="all"]'),
    active: filtersEl.querySelector('button[data-filter="active"]'),
    completed: filtersEl.querySelector('button[data-filter="completed"]'),
  };

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.trim() !== "";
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
    } catch (e) {}
  }

  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      let visible = true;
      if (currentFilter === "active" && todo.done) visible = false;
      if (currentFilter === "completed" && !todo.done) visible = false;
      if (!visible) li.classList.add("hidden");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        save();
        render();
      });

      li.append(checkbox, span, deleteBtn);
      list.appendChild(li);
    });

    const remaining = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent = remaining === 1 ? "1 item left" : remaining + " items left";

    const hasCompleted = todos.some(function (t) {
      return t.done;
    });
    clearBtn.style.display = hasCompleted ? "" : "none";
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    save();
    render();
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    const btn = e.target.closest("button");
    if (!btn) return;
    const filter = btn.getAttribute("data-filter");
    if (filter && filterButtons[filter]) {
      currentFilter = filter;
      for (const key of Object.keys(filterButtons)) {
        filterButtons[key].setAttribute("aria-pressed", key === filter ? "true" : "false");
      }
      render();
    }
  });

  clearBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    save();
    render();
  });

  render();
})();
