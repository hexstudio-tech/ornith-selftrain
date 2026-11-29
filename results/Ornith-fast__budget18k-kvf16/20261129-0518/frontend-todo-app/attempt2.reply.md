The failure is a CSS specificity bug. My stylesheet has `#todo-list li { display: flex; }` (specificity `0,1,1`), which overrides the browser's default UA rule `[hidden] { display: none; }` (specificity `0,0,1`). So setting `li.hidden = true` does **not** actually hide the item — it stays `display: flex` with a bounding box, and Playwright's `:visible` selector still matches it. That's why 3 items show instead of 2.

The fix is to set the display explicitly via inline style (inline styles beat any selector-based rule).

app.js
```javascript
(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var clearCompletedBtn = document.getElementById("clear-completed");
  var filterButtons = document.querySelectorAll("#filters button");

  var currentFilter = "all";
  var todos = [];

  // --- Persistence ---
  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        var parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          todos = parsed
            .filter(function (t) {
              return t && typeof t.text === "string" && t.text.trim() !== "";
            })
            .map(function (t) {
              return { text: t.text, done: !!t.done };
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
      /* storage may be unavailable; ignore */
    }
  }

  // --- Rendering ---
  function matchesFilter(todo) {
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true;
  }

  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      var li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      // Hide items that don't match the current filter.
      // (Inline style is used so it always wins over #todo-list li { display: flex }.)
      li.style.display = matchesFilter(todo) ? "" : "none";

      var checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = !!todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
        todos[index].done = checkbox.checked;
        li.classList.toggle("completed", checkbox.checked);
        li.style.display = matchesFilter(todo) ? "" : "none";
        updateCount();
        save();
      });

      var textSpan = document.createElement("span");
      textSpan.className = "text";
      textSpan.textContent = todo.text;

      var deleteBtn = document.createElement("button");
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete " + todo.text;
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        render();
        save();
      });

      li.appendChild(checkbox);
      li.appendChild(textSpan);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    });

    updateCount();
    updateFilters();
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function updateFilters() {
    filterButtons.forEach(function (btn) {
      var active = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });
  }

  // --- Events ---
  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (text === "") return;
    todos.push({ text: text, done: false });
    input.value = "";
    render();
    save();
    input.focus();
  });

  clearCompletedBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    render();
    save();
  });

  filterButtons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      currentFilter = btn.getAttribute("data-filter");
      render();
    });
  });

  // --- Init ---
  load();
  render();
})();
```