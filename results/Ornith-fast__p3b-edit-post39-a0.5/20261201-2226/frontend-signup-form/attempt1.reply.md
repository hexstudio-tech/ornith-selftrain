Looking at the requirements, I'll build a clean, accessible sign-up form. Let me verify colour contrasts: error text `#8b0000` on white ≈ 10:1, button white-on-`#0056d6` ≈ 6.3:1, success green `#143d1f` on `#e6f4ea` ≈ 10.8:1, focus ring `#0056d6` on white ≈ 6.4:1 — all meet WCAG AA. Errors are conveyed by text (not colour alone) via `role="alert"`, and the success message uses `role="status"`.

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
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error">
        <p id="name-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error">
        <p id="email-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error">
        <p id="password-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" tabindex="-1" hidden>Welcome, ...</div>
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
  --focus: #0056d6;
  --button: #0056d6;
  --button-hover: #0040a8;
  --success-bg: #e6f4ea;
  --success-text: #143d1f;
  --success-border: #1b5e2b;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 40rem;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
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
  gap: 0.35rem;
}

label {
  font-weight: 600;
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0;
  min-height: 0;
  color: var(--error);
  font-size: 0.9rem;
  font-weight: 600;
}

.error:not(:empty) {
  min-height: 1.3em;
}

button {
  align-self: flex-start;
  padding: 0.7rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--button);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: var(--button-hover);
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#success {
  padding: 1rem 1.25rem;
  background: var(--success-bg);
  color: var(--success-text);
  border: 2px solid var(--success-border);
  border-radius: 4px;
  font-weight: 600;
}

#success:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```js
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  // Validation order (also used to pick the first invalid field for focus).
  var order = ['name', 'email', 'password', 'confirm'];
  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function messageFor(id, value) {
    switch (id) {
      case 'name':
        return value.trim() ? '' : 'Please enter your full name.';

      case 'email':
        if (!value.trim()) return 'Please enter your email address.';
        return EMAIL_RE.test(value) ? '' : 'Please enter a valid email address.';

      case 'password':
        if (!value) return 'Please enter a password.';
        if (value.length < 8) return 'Password must be at least 8 characters.';
        if (!/\d/.test(value)) return 'Password must contain at least one digit.';
        return '';

      case 'confirm':
        if (!value) return 'Please confirm your password.';
        if (value !== document.getElementById('password').value) {
          return 'Passwords do not match.';
        }
        return '';

      default:
        return '';
    }
  }

  function setFieldError(id, message) {
    var input = document.getElementById(id);
    var errorEl = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      errorEl.textContent = '';
    }
  }

  function validate() {
    var firstInvalid = null;
    for (var i = 0; i < order.length; i++) {
      var id = order[i];
      var value = document.getElementById(id).value;
      var message = messageFor(id, value);
      setFieldError(id, message);
      if (message && !firstInvalid) {
        firstInvalid = id;
      }
    }
    return firstInvalid;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault(); // never reload / navigate

    var firstInvalid = validate();

    if (firstInvalid) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    var name = document.getElementById('name').value.trim();
    success.textContent = 'Welcome, ' + name + '!';
    form.hidden = true;
    success.hidden = false;
    success.focus();
  });
})();
```