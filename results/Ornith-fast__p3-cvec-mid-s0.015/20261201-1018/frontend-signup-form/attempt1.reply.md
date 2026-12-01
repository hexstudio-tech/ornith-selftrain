Here are the complete files.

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
               aria-describedby="name-error" required>
        <p id="name-error" class="error" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" required>
        <p id="email-error" class="error" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" required>
        <ul class="requirements" aria-label="Password requirements">
          <li>At least 8 characters.</li>
          <li>At least one digit.</li>
        </ul>
        <p id="password-error" class="error" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" required>
        <p id="confirm-error" class="error" aria-live="polite"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" class="success hidden"></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #444444;
  --border: #595959;
  --error: #b71c1c;
  --focus: #0b57d0;
  --focus-dark: #0947a8;
}

*, *::before, *::after { box-sizing: border-box; }

body {
  margin: 0 auto;
  padding: 2rem 1rem;
  max-width: 44rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

h1 {
  margin: 0 0 1.5rem;
  font-size: 1.75rem;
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
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--bg);
  border: 2px solid var(--border);
  border-radius: 6px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

input:focus,
button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

.requirements {
  margin: 0;
  padding-left: 1.25rem;
  color: var(--muted);
  font-size: 0.9rem;
}

.error {
  margin: 0;
  color: var(--error);
  font-size: 0.95rem;
  min-height: 1.2em;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.75rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--focus);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
  align-self: flex-start;
}

button:hover {
  background: var(--focus-dark);
}

.success {
  padding: 1rem 1.25rem;
  background: #e8f0fe;
  color: var(--text);
  border: 1px solid var(--focus);
  border-radius: 6px;
}

.success.hidden {
  display: none;
}
```

app.js
```js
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
    if (!value) return 'Please enter your full name.';
    return '';
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!value) return 'Please enter your email address.';
    if (!EMAIL_RE.test(value)) return 'Please enter a valid email address.';
    return '';
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (!value) return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (!value) return 'Please confirm your password.';
    if (value !== passwordInput.value) return 'Passwords do not match.';
    return '';
  }

  function setFieldState(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    error.textContent = message;
    if (message) {
      input.setAttribute('aria-invalid', 'true');
    } else {
      input.removeAttribute('aria-invalid');
    }
  }

  function validateAll() {
    var fields = [
      ['name', validateName()],
      ['email', validateEmail()],
      ['password', validatePassword()],
      ['confirm', validateConfirm()]
    ];

    var firstInvalid = null;
    for (var i = 0; i < fields.length; i++) {
      var id = fields[i][0];
      var message = fields[i][1];
      setFieldState(id, message);
      if (message && !firstInvalid) {
        firstInvalid = document.getElementById(id);
      }
    }
    return firstInvalid;
  }

  function clearField(id) {
    var message;
    if (id === 'name') message = validateName();
    else if (id === 'email') message = validateEmail();
    else if (id === 'confirm') message = validateConfirm();
    else message = validatePassword();
    setFieldState(id, message);
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var firstInvalid = validateAll();

    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.remove('hidden');
  });

  // Clear each field's error as soon as it becomes valid.
  nameInput.addEventListener('input', function () { clearField('name'); });
  emailInput.addEventListener('input', function () { clearField('email'); });
  passwordInput.addEventListener('input', function () {
    clearField('password');
    clearField('confirm');
  });
  confirmInput.addEventListener('input', function () { clearField('confirm'); });
})();
```