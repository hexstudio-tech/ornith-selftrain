The failure is because my CSS sets `form { display: flex }`, and the `hidden` attribute's default UA rule (`display: none`) is **not** `!important`, so the author's `display: flex` wins. That means `getComputedStyle(form).display` is `flex`, not `none`, so Playwright's `toBeHidden()` still sees it as visible.

The fix: hide the form with an explicit `display: none` rule (more specific than `form`) instead of relying on the `hidden` attribute.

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

/* Explicitly hide the form on success. This rule is more specific than
   `form { display: flex }` and is not overridden by the `hidden` attribute's
   UA style, so it reliably hides the form (and removes it from the a11y tree). */
#signup.is-hidden {
  display: none;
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

  function setError(id, message) {
    document.getElementById(id).setAttribute('aria-invalid', 'true');
    document.getElementById(id + '-error').textContent = message;
  }

  function clearError(id) {
    document.getElementById(id).setAttribute('aria-invalid', 'false');
    document.getElementById(id + '-error').textContent = '';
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
    form.classList.add('is-hidden');
    success.setAttribute('tabindex', '-1');
    success.focus();
  });
})();
```