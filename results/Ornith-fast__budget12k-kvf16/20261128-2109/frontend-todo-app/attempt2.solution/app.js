"use strict";

const STORAGE_KEY = "todos";

const form = document.getElementById("todo-form");
const input = document.getElementById("new-todo");
const list = document.getElementById("todo-list");
const countEl = document.getElementById("count");
const filtersEl = document.getElementById("filters");
const clearCompletedBtn = document.getElementById("clear-completed");

let todos = loadTodos();
let currentFilter = "all";

function loadTodos() {
  let raw = "";
  try {
    raw = localStorage.getItem(STORAGE_KEY) || "";
  } catch (err) {
    return [];
  }
  if (!raw) return [];

  let parsed;
  try {
    parsed = JSON.parse(raw);
  } catch (err) {
    return [];
  }
  if (!Array.isArray(parsed)) return [];

  return parsed
    .filter((item) => item && typeof item.text === "string" && item.text.trim().length > 0)
    .map((item) => ({ text: item.text, done: !!item.done }));
}

function saveTodos() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  } catch (err) {
    /* ignore persistence write errors */
  }
}

function addTodo(text) {
  todos.push({ text, done: false });
  saveTodos();
  render();
}

function toggleTodo(index) {
  todos[index].done = !todos[index].done;
  saveTodos();
  render();
}

function deleteTodo(index) {
  todos.splice(index, 1);
  saveTodos();
  render();
}

function clearCompleted() {
  todos = todos.filter((todo) => !todo.done);
  saveTodos();
  render();
}

function setFilter(filter) {
  currentFilter = filter;
  render();
}

function render() {
  list.textContent = "";

  todos.forEach((todo, index) => {
    const isComplete = todo.done;
    const matchesFilter =
      currentFilter === "all" ||
      (currentFilter === "active" && !isComplete) ||
      (currentFilter === "completed" && isComplete);

    const li = document.createElement("li");
    if (isComplete) li.classList.add("completed");
    if (!matchesFilter) li.hidden = true;

    const toggle = document.createElement("input");
    toggle.type = "checkbox";
    toggle.className = "toggle";
    toggle.checked = isComplete;
    toggle.setAttribute("aria-label", todo.text);
    toggle.addEventListener("change", () => toggleTodo(index));

    const text = document.createElement("span");
    text.className = "text";
    text.textContent = todo.text;

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.innerHTML =
      '<svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" focusable="false" fill="currentColor">' +
      '<path d="M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"></path>' +
      "</svg>";
    deleteBtn.addEventListener("click", () => deleteTodo(index));

    li.append(toggle, text, deleteBtn);
    list.append(li);
  });

  const left = todos.reduce((n, todo) => (todo.done ? n : n + 1), 0);
  countEl.textContent = left === 1 ? "1 item left" : left + " items left";

  filtersEl.querySelectorAll("button").forEach((btn) => {
    btn.setAttribute(
      "aria-pressed",
      btn.dataset.filter === currentFilter ? "true" : "false"
    );
  });
}

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  addTodo(text);
  input.value = "";
  input.focus();
});

filtersEl.addEventListener("click", (event) => {
  const btn = event.target.closest("button[data-filter]");
  if (!btn) return;
  setFilter(btn.dataset.filter);
});

clearCompletedBtn.addEventListener("click", clearCompleted);

render();
