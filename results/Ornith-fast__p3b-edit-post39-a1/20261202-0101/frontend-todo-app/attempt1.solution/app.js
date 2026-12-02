(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filtersEl = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = load();
  var currentFilter = "all";

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (item) {
          return item && typeof item.text === "string";
        })
        .map(function (item) {
          return { text: item.text, done: !!item.done };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    var data = Array.prototype.map.call(list.children, function (li) {
      return { text: li.dataset.text, done: li.classList.contains("completed") };
    });
    localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  }

  function createItem(text, done) {
    var li = document.createElement("li");
    if (done) li.classList.add("completed");
    li.dataset.text = text;

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = !!done;
    checkbox.setAttribute("aria-label", text);

    var span = document.createElement("span");
    span.className = "text";
    span.textContent = text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete";
    deleteBtn.setAttribute("aria-label", "Delete " + text);

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);
    return li;
  }

  function addItem(rawText) {
    var text = rawText.trim();
    if (!text) return;
    list.appendChild(createItem(text, false));
    updateCount();
    applyFilter();
    save();
  }

  function removeItem(li) {
    li.remove();
    updateCount();
    applyFilter();
    save();
  }

  function toggleItem(li) {
    li.classList.toggle("completed");
    updateCount();
    applyFilter();
    save();
  }

  function updateCount() {
    var left = Array.prototype.filter.call(
      list.children,
      function (li) {
        return !li.classList.contains("completed");
      }
    ).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function applyFilter() {
    Array.prototype.forEach.call(list.children, function (li) {
      var isCompleted = li.classList.contains("completed");
      var visible;
      if (currentFilter === "all") visible = true;
      else if (currentFilter === "active") visible = !isCompleted;
      else visible = isCompleted;

      if (visible) li.removeAttribute("hidden");
      else li.setAttribute("hidden", "");
    });
  }

  function setFilter(filter) {
    currentFilter = filter;
    Array.prototype.forEach.call(filtersEl.children, function (btn) {
      if (btn.getAttribute("data-filter") === filter) {
        btn.setAttribute("aria-pressed", "true");
      } else {
        btn.setAttribute("aria-pressed", "false");
      }
    });
    applyFilter();
  }

  function clearCompleted() {
    var completed = Array.prototype.filter.call(
      list.children,
      function (li) {
        return li.classList.contains("completed");
      }
    );
    completed.forEach(function (li) {
      li.remove();
    });
    updateCount();
    applyFilter();
    save();
  }

  // Restore initial state
  todos.forEach(function (todo) {
    list.appendChild(createItem(todo.text, todo.done));
  });
  updateCount();
  applyFilter();

  // Add a new todo
  form.addEventListener("submit", function (e) {
    e.preventDefault();
    addItem(input.value);
    input.value = "";
    input.focus();
  });

  // Toggle done (change is best for checkboxes, works with keyboard)
  list.addEventListener("change", function (e) {
    if (e.target.classList.contains("toggle")) {
      toggleItem(e.target.closest("li"));
    }
  });

  // Delete a todo
  list.addEventListener("click", function (e) {
    if (e.target.classList.contains("delete") || e.target.closest(".delete")) {
      var li = e.target.closest("li");
      if (li) removeItem(li);
    }
  });

  // Filters
  filtersEl.addEventListener("click", function (e) {
    var btn = e.target.closest("button");
    if (btn && btn.hasAttribute("data-filter")) {
      setFilter(btn.getAttribute("data-filter"));
    }
  });

  // Clear completed
  clearCompletedBtn.addEventListener("click", clearCompleted);
})();
