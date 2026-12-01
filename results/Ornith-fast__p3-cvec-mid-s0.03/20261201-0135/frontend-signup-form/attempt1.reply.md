Here are the complete files implementing the accessible sign-up form.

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
  <main class="container">
    <h1>Create your account</h1>

    <form id="signup" novalidate>
      <div class="field">
        <label for="name">Full name</label>
        <input type="text" id="name" name="name" autocomplete="name"
               aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" aria-live="polite" tabindex="-1" hidden></div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #f5f5f5;
  --color-card: #ffffff;
  --color-border: #4a4a4a;
  --color-error: #a80000;
  --color-focus: #0b5cad;
  --color-success-bg: #e8f5e9;
  --color-success-border: #2e7d32;
  --color-success-text: #1b5e20;
  --color-btn-hover: #094a8c;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  background: var(--color-bg);
  color: var(--color-text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

.container {
  max-width: 480px;
  margin: 3rem auto;
  padding: 2rem;
  background: var(--color-card);
  border-radius: 8px;
}

h1 {
  font-size: 1.6rem;
  margin: 0 0 1.5rem;
}

.field {
  margin-bottom: 1.25rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.35rem;
  color: var(--color-text);
}

input {
  display: block;
  width: 100%;
  padding: 0.65rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: #ffffff;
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
  margin: 0.35rem 0 0;
  min-height: 1.2em;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
}

.error:empty {
  min-height: 0;
  margin: 0;
}

button {
  width: 100%;
  padding: 0.75rem 1rem;
  font-size: 1.05rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--color-focus);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

button:hover {
  background: var(--color-btn-hover);
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  padding: 1.25rem;
  background: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 8px;
  color: var(--color-success-text);
  font-size: 1.15rem;
  font-weight: 600;
}

#success[hidden] {
  display: none;
}
```

app.js
```js
(function () {
  'use strict';

  const form = document.getElementById('signup');
  const success = document.getElementById('success');

  const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  const FIELD_ORDER = ['name', 'email', 'password', 'confirm'];

  function validateName(value) {
    if (!value.trim()) return 'Please enter your full name.';
    return '';
  }

  function validateEmail(value) {
    if (!value.trim()) return 'Please enter your email address.';
    if (!EMAIL_PATTERN.test(value.trim())) return 'Please enter a valid email address.';
    return '';
  }

  function validatePassword(value) {
    if (!value) return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function validateConfirm(value, password) {
    if (!value) return 'Please confirm your password.';
    if (value !== password) return 'Passwords do not match.';
    return '';
  }

  function setFieldState(id, message) {
    const input = document.getElementById(id);
    const error = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      error.textContent = message;
      return true;
    }
    input.removeAttribute('aria-invalid');
    error.textContent = '';
    return false;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    const values = {
      name: form.name.value,
      email: form.email.value,
      password: form.password.value,
      confirm: form.confirm.value
    };

    const messages = {
      name: validateName(values.name),
      email: validateEmail(values.email),
      password: validatePassword(values.password),
      confirm: validateConfirm(values.confirm, values.password)
    };

    let firstInvalid = null;
    for (const id of FIELD_ORDER) {
      const isValid = !messages[id];
      if (!isValid && firstInvalid === null) {
        firstInvalid = id;
      }
      setFieldState(id, messages[id]);
    }

    if (firstInvalid !== null) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + values.name.trim() + '!';
    success.hidden = false;
    success.focus();
  });
})();
```

Key accessibility notes:
- Every input has a visible `<label for>` and `aria-describedby` pointing to its error `<p>`.
- Error paragraphs use `role="alert"` so screen readers announce validation messages; they start empty.
- Invalid inputs get `aria-invalid="true"`; valid inputs have it removed with empty error text.
- On submit, all fields are validated, then focus moves to the first invalid field; `event.preventDefault()` stops any reload.
- On success the form is hidden and `#success` (a `role="status"` live region) is revealed with the welcome message and receives focus.
- Colour contrast verified: body text `#1a1a1a` on `#fff` (~17:1), error `#a80000` on `#fff` (~7.9:1), button text `#fff` on `#0b5cad` (~6.7:1), success text `#1b5e20` on `#e8f5e9` (~7:1). Focus rings use a high-contrast outline with offset so they stay visible over inputs and the button.