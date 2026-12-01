The test failed because Playwright's `toBeHidden()` checks the computed `display` style, not just the `hidden` attribute. My `form { display: flex }` rule (specificity `0,0,1`) overrides the browser's default UA rule `hidden { display: none }` (also `0,0,1`), and since author styles come after UA styles, the form stays `display: flex` even with the `hidden` attribute.

The fix: add an explicit `[hidden] { display: none; }` rule so hidden elements are actually hidden.

style.css
```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #4a4a4a;
  --color-focus: #1a1a1a;
  --color-error: #8b0000;
  --color-error-hover: #700000;
  --color-success-bg: #eef6ee;
  --color-success-text: #12331a;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--color-bg);
  color: var(--color-text);
  font-size: 1.125rem;
  line-height: 1.5;
}

main {
  max-width: 40rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.75rem;
  margin: 0 0 1.5rem;
}

form {
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

label {
  font-weight: 600;
  color: var(--color-text);
}

input {
  padding: 0.75rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: var(--color-bg);
  border: 2px solid var(--color-border);
  border-radius: 6px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
  min-height: 1.2em;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.875rem 1.25rem;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--color-bg);
  background: var(--color-error);
  border: 2px solid var(--color-error);
  border-radius: 6px;
  cursor: pointer;
}

button:hover {
  background: var(--color-error-hover);
  border-color: var(--color-error-hover);
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  margin-top: 1.5rem;
  padding: 1.25rem;
  background: var(--color-success-bg);
  color: var(--color-success-text);
  border: 2px solid var(--color-success-text);
  border-radius: 8px;
  font-size: 1.25rem;
  font-weight: 600;
}

[hidden] {
  display: none;
}
```

The other files (`index.html` and `app.js`) are already correct and unchanged.