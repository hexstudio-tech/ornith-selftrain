The test failure is clear: `#success` must contain *only* the text `Welcome, Ada Lovelace!`, but I added an extra `<h2>Account created</h2>` heading inside it, so the full text check failed. I need to remove that heading and keep only the message.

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

    <div id="success" role="status" hidden>
      <p id="success-message"></p>
    </div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --color-text: #141414;
  --color-bg: #ffffff;
  --color-border: #4a4a4a;
  --color-error: #7a1e1e;
  --color-error-bg: #fbf3f3;
  --color-primary: #0b5394;
  --color-primary-hover: #094a82;
  --color-primary-text: #ffffff;
  --color-focus: #0b3d6e;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--color-text);
  background: var(--color-bg);
}

.page {
  max-width: 32rem;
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
  color: var(--color-text);
  background: var(--color-bg);
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0;
  font-weight: 600;
  color: var(--color-error);
}

button {
  padding: 0.75rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-primary-text);
  background: var(--color-primary);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: var(--color-primary-hover);
}

button:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  margin-top: 1.5rem;
  padding: 1rem 1.25rem;
  border: 2px solid var(--color-error);
  border-radius: 4px;
  background: var(--color-error-bg);
}

#success-message {
  margin: 0;
  font-size: 1.1rem;
}

[hidden] {
  display: none !important;
}
```

app.js
```javascript
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  var digitRe = /\d/;

  var fields = [
    {
      id: 'name',
      input: document.getElementById('name'),
      error: document.getElementById('name-error'),
      validate: function (value) {
        if (value.trim() === '') {
          return 'Please enter your full name.';
        }
        return '';
      }
    },
    {
      id: 'email',
      input: document.getElementById('email'),
      error: document.getElementById('email-error'),
      validate: function (value) {
        var text = value.trim();
        if (text === '') {
          return 'Please enter your email address.';
        }
        if (!emailRe.test(text)) {
          return 'Please enter a valid email address.';
        }
        return '';
      }
    },
    {
      id: 'password',
      input: document.getElementById('password'),
      error: document.getElementById('password-error'),
      validate: function (value) {
        if (value === '') {
          return 'Please enter a password.';
        }
        if (value.length < 8) {
          return 'Password must be at least 8 characters.';
        }
        if (!digitRe.test(value)) {
          return 'Password must contain at least one digit.';
        }
        return '';
      }
    },
    {
      id: 'confirm',
      input: document.getElementById('confirm'),
      error: document.getElementById('confirm-error'),
      validate: function (value) {
        if (value === '') {
          return 'Please confirm your password.';
        }
        if (value !== document.getElementById('password').value) {
          return 'Passwords do not match.';
        }
        return '';
      }
    }
  ];

  function setFieldState(field, message) {
    field.error.textContent = message || '';
    field.input.setAttribute('aria-invalid', message ? 'true' : 'false');
  }

  function validateAll() {
    var firstInvalid = null;
    for (var i = 0; i < fields.length; i++) {
      var field = fields[i];
      var message = field.validate(field.input.value);
      setFieldState(field, message);
      if (message && firstInvalid === null) {
        firstInvalid = field;
      }
    }
    return firstInvalid;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var firstInvalid = validateAll();

    if (firstInvalid) {
      firstInvalid.input.focus();
      return;
    }

    var name = fields[0].input.value.trim();
    document.getElementById('success-message').textContent = 'Welcome, ' + name + '!';
    form.hidden = true;
    success.hidden = false;
  });
})();
```

The only change needed was removing the `<h2>Account created</h2>` heading from inside `#success` (and its matching CSS rule). Now the element's text content is exactly `Welcome, Ada Lovelace!`, which is what `toHaveText` expects. The `app.js` was already correct—it just sets `#success-message` to the welcome string.