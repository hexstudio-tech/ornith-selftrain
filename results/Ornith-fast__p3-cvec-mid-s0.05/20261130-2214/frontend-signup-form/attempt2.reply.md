The failing test expects `#signup` itself to be hidden (not just `#success`). I'll update the submit handler to hide the form and reveal the success panel.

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
        <input id="name" type="text" autocomplete="name"
               aria-describedby="name-error" required>
        <p id="name-error" class="error" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input id="email" type="email" autocomplete="email"
               aria-describedby="email-error" required>
        <p id="email-error" class="error" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input id="password" type="password" autocomplete="new-password"
               aria-describedby="password-error" required>
        <p id="password-error" class="error" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input id="confirm" type="password" autocomplete="new-password"
               aria-describedby="confirm-error" required>
        <p id="confirm-error" class="error" aria-live="polite"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" aria-live="polite" hidden>
      <h2>Account created</h2>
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
  --bg: #ffffff;
  --text: #141414;
  --border: #4a4a4a;
  --invalid-border: #8b0000;
  --invalid-text: #8b0000;
  --focus: #1565c0;
  --focus-dark: #0f4fa0;
  --max-width: 32rem;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

.page {
  max-width: var(--max-width);
  margin: 0 auto;
  padding: 2rem 1.25rem 4rem;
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
  color: var(--text);
  font-size: 1rem;
}

input {
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  padding: 0.65rem 0.75rem;
  width: 100%;
}

input::placeholder {
  color: #5a5a5a;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

input[aria-invalid="true"],
input.is-invalid {
  border-color: var(--invalid-border);
}

.error {
  margin: 0;
  color: var(--invalid-text);
  font-size: 0.95rem;
  font-weight: 600;
  min-height: 1.2em;
}

.error:not(:empty) {
  margin-top: 0.125rem;
}

button {
  font-size: 1.05rem;
  font-weight: 700;
  color: #fff;
  background: var(--focus);
  border: 2px solid var(--focus);
  border-radius: 6px;
  padding: 0.75rem 1.25rem;
  cursor: pointer;
  width: 100%;
}

button:hover {
  background: var(--focus-dark);
  border-color: var(--focus-dark);
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 3px;
}

/* Success state (hidden until valid) */
#success {
  margin-top: 1.5rem;
  padding: 1.5rem;
  background: #eaf5ea;
  border: 2px solid #2e7d32;
  border-radius: 8px;
  color: var(--text);
}

#success h2 {
  margin: 0 0 0.5rem;
  font-size: 1.4rem;
}

#success p {
  margin: 0;
  font-size: 1.1rem;
}

#success[hidden] {
  display: none;
}

/* Form hidden on success */
#signup[hidden] {
  display: none;
}
```

app.js
```javascript
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var fields = [
    {
      id: 'name',
      errorId: 'name-error',
      validate: function (value) {
        var trimmed = value.trim();
        if (!trimmed) {
          return 'Please enter your full name.';
        }
        return '';
      }
    },
    {
      id: 'email',
      errorId: 'email-error',
      validate: function (value) {
        var trimmed = value.trim();
        if (!trimmed) {
          return 'Please enter your email address.';
        }
        if (!emailRe.test(trimmed)) {
          return 'Please enter a valid email address.';
        }
        return '';
      }
    },
    {
      id: 'password',
      errorId: 'password-error',
      validate: function (value) {
        if (!value) {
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
    },
    {
      id: 'confirm',
      errorId: 'confirm-error',
      validate: function (value) {
        var password = document.getElementById('password').value;
        if (!value) {
          return 'Please confirm your password.';
        }
        if (value !== password) {
          return 'Passwords do not match.';
        }
        return '';
      }
    }
  ];

  function setFieldState(field, message) {
    var input = document.getElementById(field.id);
    var errorEl = document.getElementById(field.errorId);

    if (message) {
      input.setAttribute('aria-invalid', 'true');
      input.classList.add('is-invalid');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      input.classList.remove('is-invalid');
      errorEl.textContent = '';
    }
  }

  function validateAll() {
    var results = fields.map(function (field) {
      var input = document.getElementById(field.id);
      return { field: field, input: input, message: field.validate(input.value) };
    });

    var firstInvalid = null;
    for (var i = 0; i < results.length; i++) {
      var current = results[i];
      setFieldState(current.field, current.message);
      if (!firstInvalid && current.message) {
        firstInvalid = current;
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

    var name = document.getElementById('name').value.trim();
    document.getElementById('success-message').textContent = 'Welcome, ' + name + '!';
    form.setAttribute('hidden', '');
    success.removeAttribute('hidden');
  });
})();
```