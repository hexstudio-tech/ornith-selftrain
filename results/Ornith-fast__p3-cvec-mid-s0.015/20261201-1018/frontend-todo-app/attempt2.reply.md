The failure is a CSS specificity bug. My rule `#todo-list li { display: flex; }` (specificity `1,0,1`) overrides `li[hidden] { display: none; }` (specificity `0,1,1`), so filtered-out items kept `display: flex` and Playwright's `:visible` still matched them (3 elements instead of 2).

Fixing the specificity so `display: none` actually applies to hidden items.

style.css
```css
:root {
  --bg: #f4f5f7;
  --card-bg: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --border: #cccccc;
  --accent: #2563eb;
  --accent-text: #ffffff;
  --danger: #b91c1c;
  --completed-text: #666666;
  --line: #eeeeee;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card-bg);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 1.25rem;
  text-align: center;
  color: var(--text);
}

#todo-form {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem 0.75rem;
  align-items: center;
  margin-bottom: 1rem;
}

#todo-form label {
  font-weight: 600;
  color: var(--text);
}

#new-todo {
  flex: 1 1 14rem;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

button {
  font: inherit;
  cursor: pointer;
}

#todo-form button[type="submit"] {
  padding: 0.6rem 1.2rem;
  font-size: 1rem;
  color: var(--accent-text);
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 6px;
}

#todo-form button[type="submit"]:hover {
  background: #1d4ed8;
}

#todo-list {
  list-style: none;
  margin: 0 0 1rem;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid var(--line);
}

/* Higher specificity than `#todo-list li` so filtered-out items hide. */
#todo-list li[hidden] {
  display: none;
}

.toggle {
  width: 1.2rem;
  height: 1.2rem;
  flex: none;
  cursor: pointer;
}

.text {
  flex: 1;
  color: var(--text);
  word-break: break-word;
}

.delete {
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  color: var(--danger);
  background: #fff;
  border: 1px solid var(--danger);
  border-radius: 6px;
}

.delete:hover {
  background: #fef2f2;
}

li.completed .text {
  color: var(--completed-text);
  text-decoration: line-through;
}

#count {
  margin: 0 0 1rem;
  color: var(--muted);
  font-size: 0.95rem;
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  padding: 0.45rem 0.9rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#filters button:hover {
  background: #f0f0f0;
}

#filters button[aria-pressed="true"] {
  color: var(--accent-text);
  background: var(--accent);
  border-color: var(--accent);
}

#clear-completed {
  width: 100%;
  padding: 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#clear-completed:hover {
  background: #f0f0f0;
}

li[hidden] {
  display: none;
}

:focus-visible {
  outline: 2px solid var(--text);
  outline-offset: 2px;
}
```