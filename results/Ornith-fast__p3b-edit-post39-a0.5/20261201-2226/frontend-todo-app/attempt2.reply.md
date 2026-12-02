The failures point to two bugs in `app.js`:

1. **Filters**: My `setFilter` guard `if (!["all","active","completed"].indexOf(filter) !== -1) return;` is nonsensical — `indexOf` returns `0` for "all", so `!0` is `true`, and `true !== -1` is `true`, causing the function to **always return early** and never update `aria-pressed`.
2. **Clear completed**: `setAttribute("disabled", null)` coerces `null` to the string `"null"`, so the button was **always disabled** (the attribute's presence disables it), making the click a no-op → timeout.

I'll fix both (and drop the broken disabled logic since the spec doesn't require it).

app.js
```js
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const listEl = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  let todos = loadTodos();
  let currentFilter = "all";

  function loadTodos() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.length > 0;
        })
        .map(function (t) {
          return { text: t.text, done: Boolean(t.done) };
        });
    } catch (err) {
      return [];
    }
  }

  function saveTodos() {
    const data = todos.map(function (t) {
      return { text: t.text, done: t.done };
    });
    localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  }

  function currentFilterMatches(todo) {
    if (currentFilter === "all") return true;
    if (currentFilter === "active") return !todo.done;
    return todo.done; // completed
  }

  function render() {
    listEl.textContent = "";

    todos.forEach(function (todo, i) {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");
      if (!currentFilterMatches(todo)) li.classList.add("hidden");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      const text = document.createElement("span");
      text.className = "text";
      text.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete " + todo.text;
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);

      checkbox.addEventListener("change", function () {
        todos[i].done = checkbox.checked;
        saveTodos();
        render();
      });

      deleteBtn.addEventListener("click", function () {
        todos.splice(i, 1);
        saveTodos();
        render();
      });

      li.append(checkbox, text, deleteBtn);
      listEl.appendChild(li);
    });

    const left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function setFilter(filter) {
    currentFilter = filter;
    filtersEl.querySelectorAll("button").forEach(function (btn) {
      btn.setAttribute("aria-pressed", btn.dataset.filter === currentFilter ? "true" : "false");
    });
    render();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (text) {
      todos.push({ text: text, done: false });
      saveTodos();
      render();
    }
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    const btn = e.target.closest("button");
    if (!btn || !btn.dataset.filter) return;
    setFilter(btn.dataset.filter);
  });

  clearBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    saveTodos();
    render();
  });

  render();
})();
```