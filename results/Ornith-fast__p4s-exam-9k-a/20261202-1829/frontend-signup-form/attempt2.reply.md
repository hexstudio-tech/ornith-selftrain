Looking at the failing test, Playwright's `toBeHidden()` matcher doesn't treat the `hidden` IDL attribute as making an element hidden (it checks the accessibility tree / computed visibility). I need to hide the form via `display: none` instead.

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
        <input type="text" id="name" name="name" autocomplete="name" required aria-describedby="name-error">
        <p id="name-error" class="error" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" required aria-describedby="email-error">
        <p id="email-error" class="error" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" required aria-describedby="password-error">
        <p id="password-error" class="error" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" required aria-describedby="confirm-error">
        <p id="confirm-error" class="error" aria-live="polite"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" aria-live="polite"></div>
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
  --border: #595959;
  --error: #8b0000;
  --error-text: #7a0000;
  --focus: #1a56db;
  --button-bg: #1a1a1a;
  --button-text: #ffffff;
  --success-text: #143d14;
  --success-bg: #e8f5e9;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 40rem;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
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

.field {
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
}

label {
  font-weight: 600;
  color: var(--text);
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--bg);
  border: 2px solid var(--border);
  border-radius: 4px;
}

input:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0;
  color: var(--error-text);
  font-weight: 600;
  min-height: 1em;
}

button {
  align-self: flex-start;
  padding: 0.75rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--button-text);
  background: var(--button-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

#success {
  display: none;
  padding: 1rem 1.25rem;
  color: var(--success-text);
  background: var(--success-bg);
  border: 2px solid var(--success-text);
  border-radius: 4px;
  font-weight: 600;
}

#success.is-visible {
  display: block;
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
  var successDiv = document.getElementById('success');

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function errorEl(fieldId) {
    return document.getElementById(fieldId + '-error');
  }

  function markInvalid(fieldId, message) {
    document.getElementById(fieldId).setAttribute('aria-invalid', 'true');
    errorEl(fieldId).textContent = message;
  }

  function markValid(fieldId) {
    document.getElementById(fieldId).removeAttribute('aria-invalid');
    errorEl(fieldId).textContent = '';
  }

  function validateName() {
    if (nameInput.value.trim() === '') {
      markInvalid('name', 'Please enter your full name.');
      return false;
    }
    markValid('name');
    return true;
  }

  function validateEmail() {
    if (!emailPattern.test(emailInput.value.trim())) {
      markInvalid('email', 'Please enter a valid email address, for example name@example.com.');
      return false;
    }
    markValid('email');
    return true;
  }

  function validatePassword() {
    if (passwordInput.value.length < 8) {
      markInvalid('password', 'Password must be at least 8 characters long.');
      return false;
    }
    if (!/\d/.test(passwordInput.value)) {
      markInvalid('password', 'Password must contain at least one digit.');
      return false;
    }
    markValid('password');
    return true;
  }

  function validateConfirm() {
    if (confirmInput.value === '') {
      markInvalid('confirm', 'Please confirm your password.');
      return false;
    }
    if (confirmInput.value !== passwordInput.value) {
      markInvalid('confirm', 'The two passwords do not match.');
      return false;
    }
    markValid('confirm');
    return true;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var nameOk = validateName();
    var emailOk = validateEmail();
    var passwordOk = validatePassword();
    var confirmOk = validateConfirm();

    if (!(nameOk && emailOk && passwordOk && confirmOk)) {
      if (!nameOk) {
        nameInput.focus();
      } else if (!emailOk) {
        emailInput.focus();
      } else if (!passwordOk) {
        passwordInput.focus();
      } else {
        confirmInput.focus();
      }
      return;
    }

    form.style.display = 'none';
    successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    successDiv.classList.add('is-visible');
  });
})();
```