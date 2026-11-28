The failing test expects `#signup` to be hidden, but my `form { display: flex }` rule overrides the `hidden` attribute's default `display: none`, so the form renders visible despite having the `hidden` attribute. I'll make the JS set the `hidden` attribute and add a CSS rule with higher specificity to guarantee the form is actually hidden.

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
        <input type="password" id="confirm" name="confirm" autocomplete="off"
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
  --color-bg: #ffffff;
  --color-text: #1a1a1a;
  --color-border: #4a4a4a;
  --color-error: #b00020;
  --color-focus: #0056d6;
  --color-success-bg: #e8f0fe;
  --color-success-border: #0056d6;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--color-bg);
  color: var(--color-text);
  margin: 0;
  padding: 2rem 1.5rem;
  line-height: 1.5;
}

main {
  max-width: 28rem;
  margin: 0 auto;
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

/* Ensure the form stays hidden even though the generic `form` rule sets display: flex.
   This selector (type + attribute) has higher specificity than the UA `[hidden]` rule. */
form[hidden] {
  display: none !important;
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
  padding: 0.6rem 0.75rem;
  border: 2px solid var(--color-border);
  border-radius: 4px;
  color: var(--color-text);
  background: var(--color-bg);
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
}

button {
  font: inherit;
  font-weight: 600;
  padding: 0.7rem 1.25rem;
  color: #ffffff;
  background: var(--color-focus);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: #0040a8;
}

:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  padding: 1rem;
  border: 2px solid var(--color-success-border);
  border-radius: 4px;
  background: var(--color-success-bg);
  color: var(--color-text);
  font-size: 1.1rem;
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

  var EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  var DIGIT_PATTERN = /\d/;

  function getFieldErrorId(fieldId) {
    return fieldId + '-error';
  }

  function setError(fieldId, message) {
    var field = document.getElementById(fieldId);
    var errorEl = document.getElementById(getFieldErrorId(fieldId));
    field.setAttribute('aria-invalid', 'true');
    errorEl.textContent = message;
  }

  function clearError(fieldId) {
    var field = document.getElementById(fieldId);
    var errorEl = document.getElementById(getFieldErrorId(fieldId));
    field.removeAttribute('aria-invalid');
    errorEl.textContent = '';
  }

  function validateName() {
    var value = document.getElementById('name').value.trim();
    if (value === '') {
      setError('name', 'Please enter your full name.');
      return false;
    }
    clearError('name');
    return true;
  }

  function validateEmail() {
    var value = document.getElementById('email').value.trim();
    if (!EMAIL_PATTERN.test(value)) {
      setError('email', 'Please enter a valid email address.');
      return false;
    }
    clearError('email');
    return true;
  }

  function validatePassword() {
    var value = document.getElementById('password').value;
    if (value.length < 8 || !DIGIT_PATTERN.test(value)) {
      setError('password', 'Password must be at least 8 characters and include at least one digit.');
      return false;
    }
    clearError('password');
    return true;
  }

  function validateConfirm() {
    var value = document.getElementById('confirm').value;
    var password = document.getElementById('password').value;
    if (value === '' || value !== password) {
      setError('confirm', 'Passwords must match.');
      return false;
    }
    clearError('confirm');
    return true;
  }

  function onSubmit(event) {
    event.preventDefault();

    var isNameValid = validateName();
    var isEmailValid = validateEmail();
    var isPasswordValid = validatePassword();
    var isConfirmValid = validateConfirm();

    if (!isNameValid) {
      document.getElementById('name').focus();
      return;
    }
    if (!isEmailValid) {
      document.getElementById('email').focus();
      return;
    }
    if (!isPasswordValid) {
      document.getElementById('password').focus();
      return;
    }
    if (!isConfirmValid) {
      document.getElementById('confirm').focus();
      return;
    }

    // All fields are valid.
    var name = document.getElementById('name').value.trim();
    var form = document.getElementById('signup');
    var success = document.getElementById('success');

    form.setAttribute('hidden', '');
    success.textContent = 'Welcome, ' + name + '!';
    success.removeAttribute('hidden');
  }

  document.addEventListener('DOMContentLoaded', function () {
    var form = document.getElementById('signup');
    if (form) {
      form.addEventListener('submit', onSubmit);
    }
  });
})();
```