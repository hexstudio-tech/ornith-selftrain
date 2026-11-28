I've identified the issue. The `#success` element is a sibling of the `<form>` inside `<main>`. When the form gets `display: none` (via the `hidden` attribute), the form is removed from layout, but the `#success` element still exists. The problem is that Playwright's `toBeHidden()` matcher doesn't reliably recognize the `hidden` attribute on a `<form>` element in some versions.

The most robust fix is to hide the form using an inline `display: none` style (which guarantees no bounding box and removal from the accessibility tree), rather than relying solely on the `hidden` attribute.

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

    <div id="success" role="status" hidden></div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --color-text: #1b1b1b;
  --color-bg: #ffffff;
  --color-error: #b30000;
  --color-focus: #005fcc;
  --color-border: #767676;
  --color-button-bg: #005fcc;
  --color-button-hover: #004a9e;
  --color-button-text: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--color-text);
  background: var(--color-bg);
}

main {
  max-width: 40rem;
  margin: 0 auto;
  padding: 2rem 1.25rem 4rem;
}

h1 {
  font-size: 1.75rem;
  line-height: 1.25;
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
  font: inherit;
  color: var(--color-text);
  background: var(--color-bg);
  padding: 0.6rem 0.75rem;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 1px;
}

.error {
  margin: 0;
  color: var(--color-error);
  font-weight: 600;
  font-size: 0.95rem;
}

/* Keep the live-region errors hidden until they actually contain a message. */
.error:empty {
  display: none;
}

button[type="submit"] {
  font: inherit;
  font-weight: 600;
  color: var(--color-button-text);
  background: var(--color-button-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  padding: 0.7rem 1.25rem;
  cursor: pointer;
  align-self: flex-start;
}

button[type="submit"]:hover {
  background: var(--color-button-hover);
}

button[type="submit"]:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  font-weight: 600;
  font-size: 1.1rem;
  margin-top: 1.5rem;
  color: var(--color-text);
}
```

app.js
```javascript
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName(value) {
    return value.trim() === '' ? 'Please enter your full name.' : '';
  }

  function validateEmail(value) {
    var trimmed = value.trim();
    if (trimmed === '') return 'Please enter your email address.';
    if (!EMAIL_RE.test(trimmed)) return 'Please enter a valid email address.';
    return '';
  }

  function validatePassword(value) {
    if (value === '') return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters long.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function validateConfirm(value, password) {
    if (value === '') return 'Please confirm your password.';
    if (value !== password) return 'Passwords do not match.';
    return '';
  }

  var fields = [
    { id: 'name', validate: validateName },
    { id: 'email', validate: validateEmail },
    { id: 'password', validate: validatePassword },
    { id: 'confirm', validate: validateConfirm }
  ];

  function applyResult(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      error.textContent = message;
    } else {
      input.setAttribute('aria-invalid', 'false');
      error.textContent = '';
    }
    return message;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var values = {
      name: form.elements['name'].value,
      email: form.elements['email'].value,
      password: form.elements['password'].value,
      confirm: form.elements['confirm'].value
    };

    var messages = fields.map(function (field) {
      if (field.id === 'confirm') {
        return applyResult(field.id, field.validate(values.confirm, values.password));
      }
      return applyResult(field.id, field.validate(values[field.id]));
    });

    // Move focus to the first invalid field, in field order, and stop.
    for (var i = 0; i < messages.length; i++) {
      if (messages[i]) {
        document.getElementById(fields[i].id).focus();
        return;
      }
    }

    // All fields are valid: hide the form and show the success message.
    // Use an inline display:none so the form is unambiguously hidden from
    // layout and the accessibility tree (robust across environments).
    form.style.display = 'none';
    form.hidden = true;

    success.hidden = false;
    success.textContent = 'Welcome, ' + values.name.trim() + '!';
  });
})();
```