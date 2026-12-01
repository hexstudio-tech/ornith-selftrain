I'll implement a clean, accessible sign-up form with submit-time validation, proper ARIA wiring, and high-contrast colors.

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
  <main>
    <h1>Create your account</h1>

    <form id="signup" novalidate>
      <div class="field">
        <label for="name">Full name</label>
        <input id="name" type="text" autocomplete="name" aria-describedby="name-error">
        <p id="name-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input id="email" type="email" autocomplete="email" aria-describedby="email-error">
        <p id="email-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input id="password" type="password" autocomplete="new-password" aria-describedby="password-error">
        <p id="password-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input id="confirm" type="password" autocomplete="new-password" aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" tabindex="-1" hidden></div>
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
  --color-border: #4a4a4a;
  --color-error: #7a0000;
  --color-focus: #1a56db;
  --color-button-bg: #1a1a1a;
  --color-button-text: #ffffff;
  --color-success-bg: #e8f0fe;
  --color-success-border: #1a56db;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 40rem;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--color-bg);
  color: var(--color-text);
  line-height: 1.5;
}

main {
  display: block;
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
}

input {
  padding: 0.625rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: #ffffff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

/* Error messages: non-color cue via a warning icon shown only when text is present. */
.error {
  margin: 0;
  min-height: 1.2em;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
}

.error:not(:empty)::before {
  content: "\26A0 ";
}

button {
  padding: 0.75rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-button-text);
  background: var(--color-button-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  margin-top: 1.5rem;
  padding: 1rem 1.25rem;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--color-text);
  background: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 4px;
}

#success:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}
```

app.js
```javascript
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var success = document.getElementById('success');

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName() {
    var value = nameInput.value.trim();
    if (value === '') {
      return 'Please enter your full name.';
    }
    return '';
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!EMAIL_RE.test(value)) {
      return 'Please enter a valid email address, e.g. name@example.com.';
    }
    return '';
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8 || !/\d/.test(value)) {
      return 'Password must be at least 8 characters and include at least one digit.';
    }
    return '';
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === '' || value !== passwordInput.value) {
      return 'Passwords must match.';
    }
    return '';
  }

  var fields = [
    { input: nameInput, validate: validateName },
    { input: emailInput, validate: validateEmail },
    { input: passwordInput, validate: validatePassword },
    { input: confirmInput, validate: validateConfirm }
  ];

  function setFieldState(field, message) {
    var errorEl = document.getElementById(field.input.id + '-error');
    if (message) {
      errorEl.textContent = message;
      field.input.setAttribute('aria-invalid', 'true');
    } else {
      errorEl.textContent = '';
      field.input.removeAttribute('aria-invalid');
    }
  }

  form.addEventListener('submit', function (event) {
    // Never reload or navigate.
    event.preventDefault();

    var firstInvalid = null;

    fields.forEach(function (field) {
      var message = field.validate();
      setFieldState(field, message);
      if (message !== '' && firstInvalid === null) {
        firstInvalid = field.input;
      }
    });

    if (firstInvalid !== null) {
      firstInvalid.focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.hidden = false;
    success.focus();
  });
})();
```

Key points:
- **Structure**: `<main>` + `<h1>`, `<form id="signup" novalidate>` with all four labeled inputs and a "Create account" submit button, plus `<div id="success" role="status">` (hidden until success).
- **ARIA**: each input has a visible `<label>` and `aria-describedby` pointing to its `<p id="…-error">`; errors use `role="alert"` so messages are announced; invalid inputs get `aria-invalid="true"`.
- **Validation** runs on submit, in order; the first invalid field receives keyboard focus and nothing else changes.
- **Success**: form is hidden via `hidden`, success message `Welcome, <trimmed name>!` is set, made visible, and focused. `event.preventDefault()` stops any reload/navigation.
- **Accessibility/contrast**: text ~17:1, error red `#7a0000` ~11.5:1, focus ring ~6:1. Errors are not color-only (border color + warning icon + text), and `:focus-visible` provides a clear, consistent focus indicator.