## Diagnosis

The filter test failed because items that should be hidden under a filter were still visible. The root cause is a **CSS specificity bug**:

- `#todo-list li { display: flex; }` has specificity **(1,0,1)**
- `.hidden { display: none; }` has specificity **(0,1,0)**

Since `#todo-list li` is more specific, its `display: flex` **overrides** `.hidden`'s `display: none`. So the hidden items stayed visible. This is why the "active" filter showed all 3 items instead of just the active ones.

The fix is to make the `.hidden` rule more specific than `#todo-list li`.

style.css
```css
:root {
  --bg: #f4f5f7;
  --card: #ffffff;
  --text: #1b1b1b;        /* ~16:1 on white */
  --muted: #4a4a4a;       /* ~5.4:1 on white */
  --border: #c9ccd1;
  --accent: #1b1b1b;
  --accent-text: #ffffff;
  --danger: #8a1c1c;      /* ~9.3:1 on white */
  --focus: #0b57d0;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 24px 16px;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 0 auto;
  background: var(--card);
  padding: 24px;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 16px;
  font-size: 1.75rem;
  text-align: center;
  font-weight: 700;
}

#todo-form {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 16px;
}

#todo-form label {
  font-weight: 600;
}

#new-todo {
  padding: 10px 12px;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#todo-form button[type="submit"] {
  padding: 10px 16px;
  font-size: 1rem;
  font-family: inherit;
  font-weight: 600;
  cursor: pointer;
  color: var(--accent-text);
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 6px;
}

#todo-form button[type="submit"]:hover {
  background: #000;
  border-color: #000;
}

#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border: 1px solid var(--border);
  border-radius: 6px;
}

/* More specific than `#todo-list li` (1,0,1) so `display:none` wins. */
#todo-list li.hidden {
  display: none;
}

.toggle {
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  cursor: pointer;
}

.text {
  flex: 1;
  min-width: 0;
  word-break: break-word;
}

li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

.delete {
  padding: 6px 10px;
  font-size: 0.9rem;
  font-family: inherit;
  font-weight: 600;
  cursor: pointer;
  color: var(--danger);
  background: transparent;
  border: 1px solid var(--danger);
  border-radius: 6px;
}

.delete:hover {
  color: #fff;
  background: var(--danger);
}

#count {
  margin: 0 0 16px;
  color: var(--muted);
  font-size: 0.95rem;
}

#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

#filters button {
  flex: 1;
  padding: 8px 12px;
  font-size: 0.95rem;
  font-family: inherit;
  font-weight: 600;
  cursor: pointer;
  color: var(--muted);
  background: transparent;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#filters button:hover {
  background: #eef0f2;
}

#filters button[aria-pressed="true"] {
  color: var(--accent-text);
  background: var(--accent);
  border-color: var(--accent);
}

#filters button[aria-pressed="true"]:hover {
  background: #000;
  border-color: #000;
}

#clear-completed {
  display: block;
  width: 100%;
  padding: 10px 16px;
  font-size: 0.95rem;
  font-family: inherit;
  font-weight: 600;
  cursor: pointer;
  color: var(--muted);
  background: transparent;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#clear-completed:hover {
  background: #eef0f2;
}

/* Visible focus for keyboard users */
a:focus-visible,
input:focus-visible,
button:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}
```

The `app.js` and `index.html` were already correct — the only failing behavior was caused by the CSS specificity conflict, which the change above resolves.