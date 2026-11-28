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
               aria-required="true" aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-required="true" aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-required="true" aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-required="true" aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status"></div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #ffffff;
  --text: #1b1b1b;
  --border: #6b6b6b;
  --error: #7d1616;
  --focus: #0056d6;
  --surface: #e8f0fe;
  --surface-border: #0056d6;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 34rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.75rem;
  line-height: 1.2;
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
  gap: 0.35rem;
}

label {
  font-weight: 600;
  color: var(--text);
}

input {
  padding: 0.65rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--bg);
  border: 2px solid var(--border);
  border-radius: 6px;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.error {
  margin: 0;
  color: var(--error);
  font-weight: 600;
  font-size: 0.95rem;
  min-height: 1.2em;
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
}

button:focus {
  outline: 3px solid var(--text);
  outline-offset: 2px;
}

#success {
  display: none;
  margin-top: 1.5rem;
  padding: 1rem 1.25rem;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--text);
  background: var(--surface);
  border: 2px solid var(--surface-border);
  border-radius: 6px;
}
```

app.js
```js
(function () {
  'use strict';

  var EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  var DIGIT_PATTERN = /\d/;

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  function getValue(id) {
    return document.getElementById(id).value;
  }

  function validateName() {
    var name = getValue('name').trim();
    if (name === '') {
      return { valid: false, message: 'Please enter your full name.' };
    }
    return { valid: true };
  }

  function validateEmail() {
    var email = getValue('email').trim();
    if (email === '') {
      return { valid: false, message: 'Please enter your email address.' };
    }
    if (!EMAIL_PATTERN.test(email)) {
      return { valid: false, message: 'Please enter a valid email address.' };
    }
    return { valid: true };
  }

  function validatePassword() {
    var password = getValue('password');
    if (password === '') {
      return { valid: false, message: 'Please enter a password.' };
    }
    if (password.length < 8 || !DIGIT_PATTERN.test(password)) {
      return {
        valid: false,
        message: 'Password must be at least 8 characters and include at least one digit.'
      };
    }
    return { valid: true };
  }

  function validateConfirm() {
    var password = getValue('password');
    var confirm = getValue('confirm');
    if (confirm === '') {
      return { valid: false, message: 'Please confirm your password.' };
    }
    if (confirm !== password) {
      return { valid: false, message: 'Passwords do not match.' };
    }
    return { valid: true };
  }

  function applyResult(id, result) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    if (result.valid) {
      error.textContent = '';
      input.setAttribute('aria-invalid', 'false');
    } else {
      error.textContent = result.message;
      input.setAttribute('aria-invalid', 'true');
    }
    return result.valid;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var steps = [
      { id: 'name', check: validateName },
      { id: 'email', check: validateEmail },
      { id: 'password', check: validatePassword },
      { id: 'confirm', check: validateConfirm }
    ];

    var firstInvalid = null;
    for (var i = 0; i < steps.length; i++) {
      var result = steps[i].check();
      applyResult(steps[i].id, result);
      if (!result.valid && firstInvalid === null) {
        firstInvalid = document.getElementById(steps[i].id);
      }
    }

    if (firstInvalid !== null) {
      firstInvalid.focus();
      return;
    }

    var name = getValue('name').trim();
    success.textContent = 'Welcome, ' + name + '!';
    success.style.display = 'block';
    form.style.display = 'none';
  });
})();
```