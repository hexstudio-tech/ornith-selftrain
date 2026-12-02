I'll implement the accessible sign-up form with client-side validation. Let me write all three files.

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
    <div id="success" role="status">Welcome, !</div>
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
  --color-border: #767676;
  --color-error: #7a1f1f;
  --color-focus: #005fcc;
  --color-btn-bg: #1a1a1a;
  --color-btn-text: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--color-text);
  background: var(--color-bg);
  line-height: 1.5;
}

main {
  margin-top: 1rem;
}

h1 {
  font-size: 1.625rem;
  margin: 0 0 1.25rem;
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
  background: #fff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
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
  min-height: 1.2em;
}

button {
  align-self: flex-start;
  padding: 0.75rem 1.5rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-btn-text);
  background: var(--color-btn-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  display: none;
}

#success.is-visible {
  display: block;
}

#success:focus {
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

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function getError(id) {
    return document.getElementById(id + '-error');
  }

  function setError(id, message) {
    document.getElementById(id).setAttribute('aria-invalid', 'true');
    getError(id).textContent = message;
  }

  function clearError(id) {
    document.getElementById(id).setAttribute('aria-invalid', 'false');
    getError(id).textContent = '';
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
    if (!emailPattern.test(value)) {
      setError('email', 'Please enter a valid email address.');
      return false;
    }
    clearError('email');
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8 || !/\d/.test(value)) {
      setError('password', 'Password must be at least 8 characters and include at least one digit.');
      return false;
    }
    clearError('password');
    return true;
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === '' || value !== passwordInput.value) {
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

    if (!nameValid || !emailValid || !passwordValid || !confirmValid) {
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

    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('is-visible');
    form.hidden = true;
    success.setAttribute('tabindex', '-1');
    success.focus();
  });
})();
```

Key implementation notes:

- **Accessibility**: Every input has a `<label for>`, `aria-describedby` pointing to its error `<p>` (which also has `role="alert"` to announce changes), and `aria-invalid` toggled on validation. Error text uses `#7a1f1f` (~10:1 contrast) and the focus ring uses `#005fcc` (~6:1) against white — all meet WCAG AA. Target sizes exceed 24px (2.5.8).
- **Validation on submit only**: `event.preventDefault()` stops any reload/navigation. All fields are validated; if any fail, focus moves to the first invalid field in order (name → email → password → confirm) and nothing else happens.
- **Valid state**: `aria-invalid="false"` and empty error messages.
- **Success**: Form is hidden via `form.hidden`, `#success` (initially `display: none`) gains `.is-visible` with text `Welcome, <trimmed name>!`, and focus moves to it (via `tabindex="-1"`) so screen reader users are notified. `role="status"` makes it a polite live region.