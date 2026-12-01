const STORAGE_KEY = "todos";

const form = document.getElementById("todo-form");
const input = document.getElementById("new-todo");
const list = document.getElementById("todo-list");
const countEl = document.getElementById("count");
const filtersEl = document.getElementById("filters");
const clearBtn = document.getElementById("clear-completed");

let todos = load();
let filter = "all";

function load() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const data = JSON.parse(raw);
    if (!Array.isArray(data)) return [];
    return data
      .filter((t) => t && typeof t.text === "string" && t.text.trim() !== "")
      .map((t) => ({ text: t.text, done: Boolean(t.done) }));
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

function update() {
  save();
  updateCount();
  clearBtn.disabled = !todos.some((t) => t.done);
}

function updateCount() {
  const left = todos.filter((t) => !t.done).length;
  if (left === 0) countEl.textContent = "0 items left";
  else if (left === 1) countEl.textContent = "1 item left";
  else countEl.textContent = left + " items left";
}

function render() {
  list.innerHTML = "";

  todos.forEach((todo, index) => {
    const li = document.createElement("li");
    if (todo.done) li.classList.add("completed");

    const toggle = document.createElement("input");
    toggle.type = "checkbox";
    toggle.className = "toggle";
    toggle.checked = todo.done;
    toggle.setAttribute("aria-label", todo.text);
    toggle.addEventListener("change", () => {
      todos[index].done = toggle.checked;
      li.classList.toggle("completed", toggle.checked);
      update();
    });

    const span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    const del = document.createElement("button");
    del.className = "delete";
    del.textContent = "Delete " + todo.text;
    del.setAttribute("aria-label", "Delete " + todo.text);
    del.addEventListener("click", () => {
      todos.splice(index, 1);
      render();
      update();
    });

    li.append(toggle, span, del);
    list.appendChild(li);
  });

  applyFilter();
  update();
}

function applyFilter() {
  list.querySelectorAll("li").forEach((li) => {
    const done = li.classList.contains("completed");
    let show;
    if (filter === "all") show = true;
    else if (filter === "active") show = !done;
    else show = done;
    li.classList.toggle("hidden", !show);
  });
}

filtersEl.addEventListener("click", (e) => {
  const btn = e.target.closest("button");
  if (!btn || !btn.dataset.filter) return;
  filter = btn.dataset.filter;
  filtersEl.querySelectorAll("button").forEach((b) => {
    b.setAttribute("aria-pressed", b === btn ? "true" : "false");
  });
  applyFilter();
});

clearBtn.addEventListener("click", () => {
  todos = todos.filter((t) => !t.done);
  render();
});

form.addEventListener("submit", (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  todos.push({ text, done: false });
  input.value = "";
  render();
});

render();
