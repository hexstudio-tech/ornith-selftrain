(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const data = JSON.parse(raw);
      if (!Array.isArray(data)) return [];
      return data
        .filter((t) => t && typeof t.text === "string")
        .map((t) => ({ text: t.text, done: Boolean(t.done) }));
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

    todos.forEach((todo, index) => {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;
      span.tabIndex = 0;
      span.setAttribute("role", "button");
      span.setAttribute(
        "aria-label",
        todo.done ? "Mark active: " + todo.text : "Mark completed: " + todo.text
      );

      const toggleItem = () => {
        todos[index].done = !todos[index].done;
        save();
        render();
      };

      span.addEventListener("click", toggleItem);
      span.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " " || e.key === "Spacebar") {
          e.preventDefault();
          toggleItem();
        }
      });

      const deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.textContent = "Delete";

      checkbox.addEventListener("change", () => {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      deleteBtn.addEventListener("click", () => {
        todos.splice(index, 1);
        save();
        render();
      });

      li.append(checkbox, span, deleteBtn);
      list.append(li);
    });

    applyFilter();
    updateCount();
  }

  function updateCount() {
    const remaining = todos.filter((t) => !t.done).length;
    countEl.textContent =
      remaining === 1 ? "1 item left" : remaining + " items left";
  }

  function applyFilter() {
    const items = list.querySelectorAll("li");
    items.forEach((li, i) => {
      const todo = todos[i];
      let show = true;
      if (currentFilter === "active") show = !todo.done;
      else if (currentFilter === "completed") show = todo.done;
      li.classList.toggle("hidden", !show);
    });
  }

  function setFilter(filter) {
    currentFilter = filter;
    filtersEl.querySelectorAll("button").forEach((btn) => {
      btn.setAttribute(
        "aria-pressed",
        btn.dataset.filter === filter ? "true" : "false"
      );
    });
    applyFilter();
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    input.value = "";
    save();
    render();
    input.focus();
  });

  filtersEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.dataset.filter);
  });

  clearBtn.addEventListener("click", () => {
    todos = todos.filter((t) => !t.done);
    save();
    render();
  });

  render();
})();
