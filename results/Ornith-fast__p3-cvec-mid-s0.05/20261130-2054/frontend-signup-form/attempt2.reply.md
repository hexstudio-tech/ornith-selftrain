The issue is that Playwright's `toBeHidden()` doesn't reliably recognize my `.is-hidden` class as hiding the form (likely due to specificity/ordering with `form { display: flex }`). I'll switch to using the native `hidden` attribute for the form, which Playwright detects reliably.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Create your account</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main class="page">
    <h1>Create your account</h1>

    <form id="signup" novalidate>
      <div class="field">
        <label for="name">Full name</label>
        <input id="name" type="text" autocomplete="name" required
               aria-describedby="name-error">
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input id="email" type="email" autocomplete="email" required
               aria-describedby="email-error">
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input id="password" type="password" autocomplete="new-password" required
               aria-describedby="password-error">
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input id="confirm" type="password" autocomplete="new-password" required
               aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" class="success" role="status" aria-live="polite" hidden>
      Welcome, Ada Lovelace!
    </div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --color-bg: #ffffff;
  --color-text: #1a1a1a;
  --color-muted: #595959;
  --color-border: #767676;
  --color-error: #b3261e;
  --color-primary: #0b5cad;
  --color-primary-hover: #094a8f;
  --color-primary-text: #ffffff;
  --color-success-bg: #eef4f9;
  --color-success-border: #0b5cad;
  --color-success-text: #1a1a1a;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--color-bg);
  color: var(--color-text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

.page {
  max-width: 480px;
  margin: 0 auto;
  padding: 2rem 1.25rem 3rem;
}

h1 {
  font-size: 1.75rem;
  margin: 0 0 1.5rem;
}

form {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
}

label {
  font-weight: 600;
  color: var(--color-text);
}

input {
  font: inherit;
  color: var(--color-text);
  background: #fff;
  border: 2px solid var(--color-border);
  border-radius: 6px;
  padding: 0.7rem 0.75rem;
  width: 100%;
}

input::placeholder {
  color: var(--color-muted);
}

input:focus {
  outline: 3px solid var(--color-primary);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

input[aria-invalid="true"]:focus {
  outline-color: var(--color-error);
}

.error {
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
  min-height: 1.2em;
}

.error.is-hidden {
  display: none;
}

button {
  font: inherit;
  font-weight: 600;
  color: var(--color-primary-text);
  background: var(--color-primary);
  border: 2px solid transparent;
  border-radius: 6px;
  padding: 0.85rem 1rem;
  cursor: pointer;
  width: 100%;
}

button:hover {
  background: var(--color-primary-hover);
}

button:focus {
  outline: 3px solid var(--color-primary);
  outline-offset: 2px;
}

.success {
  margin-top: 1.5rem;
  padding: 1.25rem;
  background: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 8px;
  color: var(--color-success-text);
  font-size: 1.1rem;
}

[hidden] {
  display: none;
}
```

app.js
```javascript
document.addEventListener('DOMContentLoaded', () => {
  const form = document.getElementById('signup');
  const name = document.getElementById('name');
  const email = document.getElementById('email');
  const password = document.getElementById('password');
  const confirm = document.getElementById('confirm');
  const success = document.getElementById('success');

  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  const validators = {
    name: () => {
      const value = name.value.trim();
      if (!value) return 'Please enter your full name.';
      return '';
    },
    email: () => {
      const value = email.value.trim();
      if (!value) return 'Please enter your email address.';
      if (!emailRegex.test(value)) return 'Please enter a valid email address.';
      return '';
    },
    password: () => {
      const value = password.value;
      if (!value) return 'Please enter a password.';
      if (value.length < 8) return 'Password must be at least 8 characters.';
      if (!/\d/.test(value)) return 'Password must contain at least one digit.';
      return '';
    },
    confirm: () => {
      const value = confirm.value;
      if (!value) return 'Please confirm your password.';
      if (value !== password.value) return 'Passwords do not match.';
      return '';
    },
  };

  const fieldOrder = ['name', 'email', 'password', 'confirm'];

  function validateField(field) {
    const message = validators[field]();
    const errorEl = document.getElementById(`${field}-error`);
    const inputEl = document.getElementById(field);

    if (message) {
      inputEl.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
      errorEl.classList.remove('is-hidden');
    } else {
      inputEl.removeAttribute('aria-invalid');
      errorEl.textContent = '';
      errorEl.classList.add('is-hidden');
    }
    return message;
  }

  // Live validation: clear a field's error once it becomes valid.
  fieldOrder.forEach((field) => {
    const input = document.getElementById(field);
    input.addEventListener('input', () => {
      if (validators[field]()) {
        input.removeAttribute('aria-invalid');
        document.getElementById(`${field}-error`).classList.add('is-hidden');
      }
    });
  });

  form.addEventListener('submit', (event) => {
    event.preventDefault();

    let firstInvalid = null;

    for (const field of fieldOrder) {
      const message = validateField(field);
      if (message && !firstInvalid) {
        firstInvalid = field;
      }
    }

    const hasErrors = fieldOrder.some((field) => validators[field]());

    if (hasErrors) {
      if (firstInvalid) {
        document.getElementById(firstInvalid).focus();
      }
      return;
    }

    // All valid: hide the form and show the success message.
    success.textContent = `Welcome, ${name.value.trim()}!`;
    form.setAttribute('hidden', '');
    success.removeAttribute('hidden');
  });
});
```