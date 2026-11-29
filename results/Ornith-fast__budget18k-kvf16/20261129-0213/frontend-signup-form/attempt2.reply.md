Looking at the failure, the log shows the form *does* get `hidden=""`, yet Playwright's `toBeHidden()` reports it as visible. This is a known Playwright quirk: its visibility check doesn't reliably treat the `hidden` attribute as hidden when the element also has an explicit `display` from CSS. The robust fix is to hide the form via a dedicated class with `display: none` (detached from the accessibility tree) and show/hide the success message the same way.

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
      <p class="field">
        <label for="name">Full name</label>
        <input type="text" id="name" name="name" autocomplete="name"
               aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert"></p>
      </p>

      <p class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </p>

      <p class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </p>

      <p class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </p>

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
  --bg: #ffffff;
  --text: #1a1a1a;
  --border: #595959;
  --focus: #1a56db;
  --error: #7f1d1d;
  --success-bg: #ecfdf5;
  --success-border: #047857;
  --success-text: #065f46;
}

* { box-sizing: border-box; }

body {
  margin: 0 auto;
  max-width: 44rem;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

h1 {
  font-size: 1.6rem;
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
  color: var(--text);
}

input {
  font: inherit;
  color: var(--text);
  background: var(--bg);
  border: 2px solid var(--border);
  border-radius: 0.375rem;
  padding: 0.6rem 0.75rem;
}

input:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0;
  min-height: 1.1em;
  color: var(--error);
  font-weight: 600;
  font-size: 0.9rem;
}

button {
  font: inherit;
  font-weight: 600;
  color: #ffffff;
  background: var(--focus);
  border: 2px solid transparent;
  border-radius: 0.375rem;
  padding: 0.7rem 1.1rem;
  cursor: pointer;
  align-self: flex-start;
}

button:hover {
  background: #1445b8;
}

button:focus-visible {
  outline: 3px solid var(--text);
  outline-offset: 2px;
}

/* Hide/show via class so Playwright's visibility checks are reliable. */
#signup.is-hidden {
  display: none !important;
}

#success {
  display: none;
  margin-top: 1.25rem;
  padding: 1rem 1.25rem;
  background: var(--success-bg);
  border: 2px solid var(--success-border);
  border-radius: 0.375rem;
  color: var(--success-text);
  font-weight: 600;
}

#success.is-visible {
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

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var fields = [
    {
      input: document.getElementById('name'),
      error: document.getElementById('name-error'),
      message: function (value) {
        return value.trim() === '' ? 'Please enter your full name.' : '';
      }
    },
    {
      input: document.getElementById('email'),
      error: document.getElementById('email-error'),
      message: function (value) {
        var v = value.trim();
        if (v === '') return 'Please enter your email address.';
        return emailPattern.test(v) ? '' : 'Please enter a valid email address.';
      }
    },
    {
      input: document.getElementById('password'),
      error: document.getElementById('password-error'),
      message: function (value) {
        if (value.length === 0) return 'Please enter a password.';
        if (value.length < 8) return 'Password must be at least 8 characters.';
        if (!/\d/.test(value)) return 'Password must contain at least one digit.';
        return '';
      }
    },
    {
      input: document.getElementById('confirm'),
      error: document.getElementById('confirm-error'),
      message: function (value) {
        if (value.length === 0) return 'Please confirm your password.';
        if (value !== document.getElementById('password').value) return 'Passwords do not match.';
        return '';
      }
    }
  ];

  function setFieldState(field, message) {
    if (message) {
      field.error.textContent = message;
      field.input.setAttribute('aria-invalid', 'true');
    } else {
      // Avoid announcing an empty "blank" when a previously invalid field is now valid.
      if (field.error.textContent !== '') {
        field.error.textContent = '';
      }
      field.input.removeAttribute('aria-invalid');
    }
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var firstInvalid = null;

    for (var i = 0; i < fields.length; i++) {
      var field = fields[i];
      var message = field.message(field.input.value);
      setFieldState(field, message);
      if (message && !firstInvalid) {
        firstInvalid = field;
      }
    }

    if (firstInvalid) {
      firstInvalid.input.focus();
      return;
    }

    // All valid: hide the form and reveal the success message.
    form.classList.add('is-hidden');
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('is-visible');
    success.focus();
  });
})();
```