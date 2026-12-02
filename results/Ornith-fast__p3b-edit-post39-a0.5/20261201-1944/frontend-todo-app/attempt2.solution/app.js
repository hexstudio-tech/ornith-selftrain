(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearCompletedEl = document.getElementById("clear-completed");

  let todos = loadFromStorage();
  let currentFilter = "all";

  function loadFromStorage() {
    let raw = "";
    try {
      raw = localStorage.getItem(STORAGE_KEY) || "";
    } catch (e) {
      return [];
    }
    if (!raw) return [];
    let parsed;
    try {
      parsed = JSON.parse(raw);
    } catch (e) {
      return [];
    }
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter(function (item) {
        return item && typeof item.text === "string";
      })
      .map(function (item) {
        return {
          text: item.text,
          done: typeof item.done === "boolean" ? item.done : false
        };
      });
  }

  function saveToStorage() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* storage unavailable; ignore */
    }
  }

  function createItemElement(todo) {
    const li = document.createElement("li");
    if (todo.done) {
      li.classList.add("completed");
    }

    const toggle = document.createElement("input");
    toggle.type = "checkbox";
    toggle.className = "toggle";
    toggle.checked = !!todo.done;
    toggle.setAttribute("aria-label", todo.text);

    const text = document.createElement("span");
    text.className = "text";
    text.textContent = todo.text;

    const del = document.createElement("button");
    del.type = "button";
    del.className = "delete";
    del.textContent = "Delete " + todo.text;

    li.append(toggle, text, del);
    return li;
  }

  function render() {
    list.replaceChildren();
    todos.forEach(function (todo) {
      list.append(createItemElement(todo));
    });
    updateCount();
    updateVisibility();
    saveToStorage();
  }

  function updateCount() {
    const left = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function updateVisibility() {
    const items = list.querySelectorAll("li");
    items.forEach(function (li) {
      const done = li.classList.contains("completed");
      if (currentFilter === "active") {
        li.setAttribute("data-hidden", String(done));
      } else if (currentFilter === "completed") {
        li.setAttribute("data-hidden", String(!done));
      } else {
        li.removeAttribute("data-hidden");
      }
    });
  }

  function setFilter(name) {
    currentFilter = name;
    const buttons = filtersEl.querySelectorAll("button");
    buttons.forEach(function (btn) {
      btn.setAttribute(
        "aria-pressed",
        btn.getAttribute("data-filter") === name ? "true" : "false"
      );
    });
    updateVisibility();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    input.value = "";
    render();
  });

  list.addEventListener("change", function (e) {
    if (!e.target.classList.contains("toggle")) return;
    const li = e.target.closest("li");
    const index = Array.prototype.indexOf.call(list.children, li);
    todos[index].done = e.target.checked;
    li.classList.toggle("completed", e.target.checked);
    updateCount();
    updateVisibility();
    saveToStorage();
  });

  list.addEventListener("click", function (e) {
    const del = e.target.closest("button.delete");
    if (!del) return;
    const li = del.closest("li");
    const index = Array.prototype.indexOf.call(list.children, li);
    todos.splice(index, 1);
    render();
  });

  filtersEl.addEventListener("click", function (e) {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedEl.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    render();
  });

  render();
})();
