Here are the complete contents of the three files.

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
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-surface: #f7f7f7;
  --color-input-bg: #ffffff;
  --color-border: #333333;
  --color-error: #7a0000;
  --color-focus: #005fcc;
  --color-success-bg: #e8f5e9;
  --color-success-border: #2e7d32;
}

* {
  box-sizing: border-box;
}

body {
  padding: 24px;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--color-text);
  background-color: var(--color-bg);
}

main {
  max-width: 480px;
  margin: 0 auto;
  padding: 32px;
  background-color: var(--color-surface);
  border: 2px solid var(--color-border);
  border-radius: 8px;
}

h1 {
  margin: 0 0 24px;
  font-size: 1.625rem;
}

.field {
  margin-bottom: 20px;
}

label {
  display: block;
  margin-bottom: 6px;
  font-weight: 600;
}

input {
  display: block;
  width: 100%;
  padding: 10px 12px;
  font-size: 1rem;
  font-family: inherit;
  color: var(--color-text);
  background-color: var(--color-input-bg);
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 6px 0 0;
  font-weight: 600;
  color: var(--color-error);
  min-height: 1.2em;
}

button {
  padding: 12px 22px;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: var(--color-focus);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background-color: #004494;
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  margin-top: 24px;
  padding: 16px 18px;
  font-weight: 600;
  color: var(--color-text);
  background-color: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 4px;
}

#success[hidden] {
  display: none;
}
```

app.js
```js
(function () {
  'use strict';

  var EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var successDiv = document.getElementById('success');

  function setError(fieldId, message) {
    var input = document.getElementById(fieldId);
    var errorEl = document.getElementById(fieldId + '-error');
    errorEl.textContent = message;
    input.setAttribute('aria-invalid', 'true');
  }

  function clearError(fieldId) {
    var input = document.getElementById(fieldId);
    var errorEl = document.getElementById(fieldId + '-error');
    errorEl.textContent = '';
    input.setAttribute('aria-invalid', 'false');
  }

  function validateName() {
    var value = nameInput.value.trim();
    if (value === '') {
      setError('name', 'Please enter your full name.');
      return false;
    }
    clearError('name');
    return true;
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!EMAIL_PATTERN.test(value)) {
      setError('email', 'Please enter a valid email address such as name@example.com.');
      return false;
    }
    clearError('email');
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    var tooShort = value.length < 8;
    var missingDigit = !/\d/.test(value);
    if (tooShort || missingDigit) {
      if (tooShort && missingDigit) {
        setError('password', 'Password must be at least 8 characters and include at least one digit.');
      } else if (tooShort) {
        setError('password', 'Password must be at least 8 characters.');
      } else {
        setError('password', 'Password must include at least one digit.');
      }
      return false;
    }
    clearError('password');
    return true;
  }

  function validateConfirm() {
    if (confirmInput.value === '' || confirmInput.value !== passwordInput.value) {
      setError('confirm', 'Passwords do not match.');
      return false;
    }
    clearError('confirm');
    return true;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var nameValid = validateName();
    var emailValid = validateEmail();
    var passwordValid = validatePassword();
    var confirmValid = validateConfirm();

    if (!(nameValid && emailValid && passwordValid && confirmValid)) {
      if (!nameValid) {
        nameInput.focus();
      } else if (!emailValid) {
        emailInput.focus();
      } else if (!passwordValid) {
        passwordInput.focus();
      } else {
        confirmInput.focus();
      }
      return;
    }

    form.hidden = true;
    successDiv.hidden = false;
    successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
  });
})();
```