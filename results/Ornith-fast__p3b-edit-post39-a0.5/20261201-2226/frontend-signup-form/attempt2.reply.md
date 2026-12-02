The call log reveals the real issue:

```
14 × locator resolved to <form hidden="" id="signup" novalidate="">…</form>
   - unexpected value "visible"
```

The form *does* get the `hidden` attribute, but it's still considered visible. The cause: my CSS has `form { display: flex }`, which has higher specificity than the browser's default UA rule `hidden { display: none }`. So the `hidden` attribute alone doesn't actually hide the form. I need an explicit rule that wins.

Only `style.css` needs changing.

style.css
```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --border: #595959;
  --error: #8b0000;
  --focus: #0056d6;
  --button: #0056d6;
  --button-hover: #0040a8;
  --success-bg: #e6f4ea;
  --success-text: #143d1f;
  --success-border: #1b5e2b;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 40rem;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

h1 {
  font-size: 1.6rem;
  margin: 0 0 1.5rem;
}

form {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

/* The UA stylesheet's `hidden { display: none }` is overridden by the
   `form { display: flex }` rule above (higher specificity), so restore it. */
form[hidden] {
  display: none;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}

label {
  font-weight: 600;
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0;
  min-height: 0;
  color: var(--error);
  font-size: 0.9rem;
  font-weight: 600;
}

.error:not(:empty) {
  min-height: 1.3em;
}

button {
  align-self: flex-start;
  padding: 0.7rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--button);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: var(--button-hover);
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#success {
  padding: 1rem 1.25rem;
  background: var(--success-bg);
  color: var(--success-text);
  border: 2px solid var(--success-border);
  border-radius: 4px;
  font-weight: 600;
}

#success:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```