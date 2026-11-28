Below are the complete contents of the three editable files. I implemented client-side validation on submit, wired up `aria-invalid`/`aria-describedby` error messaging, moved focus to the first invalid field, and hid the form / revealed the success region when valid. Colors were chosen to meet WCAG 2 AA contrast (error text ~7.3:1, focus outline ~10:1, button text ~11:1, success text ~11:1), errors are conveyed by text + border (not color alone), and `autocomplete` attributes are included for input-purpose identification.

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
        <input type="text" id="name" name="name" autocomplete="name" required aria-describedby="name-error">
        <p id="name-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" required aria-describedby="email-error">
        <p id="email-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" required aria-describedby="password-error">
        <p id="password-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" required aria-describedby="confirm-error">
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
  --color-bg: #ffffff;
  --color-text: #1a1a1a;
  --color-border: #6b6b6b;
  --color-error: #a82020;
  --color-button: #143d5c;
  --color-button-hover: #0d2c42;
  --color-button-text: #ffffff;
  --color-focus: #004080;
  --color-success-bg: #eef2ea;
  --color-success-text: #14391a;
  --color-success-border: #3a6b3a;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 40rem;
  padding: 2rem 1.25rem;
  background: var(--color-bg);
  color: var(--color-text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

main {
  margin-top: 1rem;
}

h1 {
  font-size: 1.6rem;
  line-height: 1.25;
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
  font-family: inherit;
  color: var(--color-text);
  background: #ffffff;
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
  min-height: 1.2em;
  color: var(--color-error);
  font-weight: 600;
}

button {
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  font-family: inherit;
  color: var(--color-button-text);
  background: var(--color-button);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: var(--color-button-hover);
}

button:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  display: none;
  padding: 1.25rem;
  background: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 4px;
  color: var(--color-success-text);
  font-weight: 600;
}

#success.is-visible {
  display: block;
}
```

app.js
```javascript
document.addEventListener('DOMContentLoaded', () => {
  const form = document.getElementById('signup');
  const nameInput = document.getElementById('name');
  const emailInput = document.getElementById('email');
  const passwordInput = document.getElementById('password');
  const confirmInput = document.getElementById('confirm');
  const success = document.getElementById('success');

  const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function setFieldState(input, message) {
    const errorEl = document.getElementById(input.id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      errorEl.textContent = '';
    }
  }

  function validateName() {
    if (nameInput.value.trim() === '') {
      setFieldState(nameInput, 'Please enter your full name.');
      return false;
    }
    setFieldState(nameInput, '');
    return true;
  }

  function validateEmail() {
    if (!EMAIL_PATTERN.test(emailInput.value.trim())) {
      setFieldState(emailInput, 'Please enter a valid email address.');
      return false;
    }
    setFieldState(emailInput, '');
    return true;
  }

  function validatePassword() {
    const value = passwordInput.value;
    if (value.length < 8) {
      setFieldState(passwordInput, 'Password must be at least 8 characters.');
      return false;
    }
    if (!/\d/.test(value)) {
      setFieldState(passwordInput, 'Password must contain at least one digit.');
      return false;
    }
    setFieldState(passwordInput, '');
    return true;
  }

  function validateConfirm() {
    if (confirmInput.value === '' || confirmInput.value !== passwordInput.value) {
      setFieldState(confirmInput, 'Passwords do not match.');
      return false;
    }
    setFieldState(confirmInput, '');
    return true;
  }

  form.addEventListener('submit', (event) => {
    event.preventDefault();

    const nameValid = validateName();
    const emailValid = validateEmail();
    const passwordValid = validatePassword();
    const confirmValid = validateConfirm();

    if (!(nameValid && emailValid && passwordValid && confirmValid)) {
      if (!nameValid) nameInput.focus();
      else if (!emailValid) emailInput.focus();
      else if (!passwordValid) passwordInput.focus();
      else confirmInput.focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('is-visible');
  });
});
```