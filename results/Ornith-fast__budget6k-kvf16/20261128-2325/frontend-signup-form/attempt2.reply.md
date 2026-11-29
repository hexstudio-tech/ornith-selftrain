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
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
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
  --text: #141414;
  --muted: #3a3a3a;
  --border: #595959;
  --border-error: #8f1d1d;
  --error-text: #8f1d1d;
  --focus: #0b57d0;
  --bg: #ffffff;
  --button-bg: #141414;
  --button-text: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  margin: 0;
  padding: 2rem 1.5rem;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 30rem;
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

/* Keep the form truly hidden when the `hidden` attribute is set, even though
   `form { display: flex }` would otherwise override the UA `hidden` style. */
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
  color: var(--text);
}

input {
  font: inherit;
  color: var(--text);
  background: var(--bg);
  padding: 0.65rem 0.75rem;
  border: 2px solid var(--border);
  border-radius: 6px;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--border-error);
}

.error {
  margin: 0;
  color: var(--error-text);
  font-size: 0.9rem;
  font-weight: 600;
}

/* Hide empty error messages so nothing shows until there is something to say. */
.error:empty {
  display: none;
}

button {
  font: inherit;
  font-weight: 600;
  color: var(--button-text);
  background: var(--button-bg);
  border: 2px solid transparent;
  border-radius: 6px;
  padding: 0.75rem 1rem;
  cursor: pointer;
  align-self: flex-start;
}

button:hover {
  background: #000000;
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#success {
  font-weight: 600;
  color: var(--text);
  padding: 1rem;
  border: 2px solid var(--border);
  border-radius: 6px;
}
```

app.js
```javascript
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');
  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  // Validation order matters for focus management.
  var fields = [
    { id: 'name', validate: validateName },
    { id: 'email', validate: validateEmail },
    { id: 'password', validate: validatePassword },
    { id: 'confirm', validate: validateConfirm }
  ];

  function valueOf(id) {
    return document.getElementById(id).value;
  }

  function setError(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    input.setAttribute('aria-invalid', message ? 'true' : 'false');
    error.textContent = message || '';
  }

  function validateName() {
    if (valueOf('name').trim() === '') {
      return 'Please enter your full name.';
    }
    return '';
  }

  function validateEmail() {
    var value = valueOf('email').trim();
    if (value === '') {
      return 'Please enter your email address.';
    }
    if (!emailPattern.test(value)) {
      return 'Please enter a valid email address.';
    }
    return '';
  }

  function validatePassword() {
    var value = valueOf('password');
    if (value === '') {
      return 'Please enter a password.';
    }
    if (value.length < 8) {
      return 'Password must be at least 8 characters.';
    }
    if (!/\d/.test(value)) {
      return 'Password must contain at least one digit.';
    }
    return '';
  }

  function validateConfirm() {
    var value = valueOf('confirm');
    if (value === '') {
      return 'Please confirm your password.';
    }
    if (value !== valueOf('password')) {
      return 'Passwords do not match.';
    }
    return '';
  }

  function handleSubmit(event) {
    event.preventDefault();

    var firstInvalid = null;
    for (var i = 0; i < fields.length; i++) {
      var message = fields[i].validate();
      setError(fields[i].id, message);
      if (message !== '' && firstInvalid === null) {
        firstInvalid = fields[i].id;
      }
    }

    if (firstInvalid !== null) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + valueOf('name').trim() + '!';
    success.hidden = false;
  }

  form.addEventListener('submit', handleSubmit);
})();
```