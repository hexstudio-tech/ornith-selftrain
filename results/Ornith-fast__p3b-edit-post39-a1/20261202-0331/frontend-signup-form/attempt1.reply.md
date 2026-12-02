I'll build the form with proper semantic structure, accessible error handling, focus management, and WCAG-compliant contrast.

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
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error">
        <p id="name-error" class="error"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error">
        <p id="email-error" class="error"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error">
        <p id="password-error" class="error"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error">
        <p id="confirm-error" class="error"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" tabindex="-1"></div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #333333;
  --color-error: #b00020;
  --color-accent: #1d4ed8;
  --color-accent-hover: #1841b8;
  --color-success-bg: #f0f4ff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--color-text);
  background: var(--color-bg);
  line-height: 1.5;
}

main {
  max-width: 40rem;
  margin: 0 auto;
  padding: 2rem 1.25rem 3rem;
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
}

input {
  width: 100%;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: #fff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0.35rem 0 0;
  min-height: 1.25em;
  color: var(--color-error);
  font-size: 0.9rem;
  font-weight: 600;
}

button {
  padding: 0.7rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--color-accent);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: var(--color-accent-hover);
}

:focus {
  outline: 3px solid var(--color-accent);
  outline-offset: 2px;
}

#success {
  display: none;
  padding: 1.25rem;
  border: 2px solid var(--color-accent);
  border-radius: 6px;
  background: var(--color-success-bg);
  color: var(--color-text);
  font-size: 1.1rem;
  font-weight: 600;
}

#success.visible {
  display: block;
}
```

app.js
```javascript
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName(value) {
    return value.trim() !== '' ? '' : 'Please enter your full name.';
  }

  function validateEmail(value) {
    return emailPattern.test(value.trim()) ? '' : 'Please enter a valid email address.';
  }

  function validatePassword(value) {
    if (value.length < 8) return 'Password must be at least 8 characters.';
    if (!/\d/.test(value)) return 'Password must include at least one digit.';
    return '';
  }

  function validateConfirm(value, data) {
    if (value === '' || value !== data.password) {
      return 'Please enter the same password again.';
    }
    return '';
  }

  // Order matters: this defines the "first invalid field" priority.
  var fields = [
    { id: 'name', validate: validateName },
    { id: 'email', validate: validateEmail },
    { id: 'password', validate: validatePassword },
    { id: 'confirm', validate: validateConfirm }
  ];

  function validate() {
    var data = { password: passwordInput.value };
    var firstInvalid = null;

    fields.forEach(function (field) {
      var input = document.getElementById(field.id);
      var errorEl = document.getElementById(field.id + '-error');
      var message = field.validate(input.value, data);

      if (message) {
        errorEl.textContent = message;
        input.setAttribute('aria-invalid', 'true');
        if (!firstInvalid) {
          firstInvalid = input;
        }
      } else {
        errorEl.textContent = '';
        input.removeAttribute('aria-invalid');
      }
    });

    return firstInvalid;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var firstInvalid = validate();

    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    form.style.display = 'none';
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('visible');
    success.focus();
  });
})();
```