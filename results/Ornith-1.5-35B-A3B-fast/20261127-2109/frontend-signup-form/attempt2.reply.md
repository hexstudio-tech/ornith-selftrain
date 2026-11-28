The bug is a CSS cascade issue. My stylesheet contains `form { display: flex }`. The `hidden` attribute's hiding effect comes from the browser's **user-agent stylesheet** (`[hidden] { display: none }`). Author stylesheets always take precedence over UA stylesheets, so my `form { display: flex }` wins over the UA `[hidden] { display: none }`. Setting `form.hidden = true` therefore adds the attribute but the form still renders as `display: flex` — which is exactly why Playwright reports it as `visible` despite the `hidden=""` attribute being present.

The fix is to hide the form with an **inline style** (`display: none`), which has the highest cascade priority and overrides both the UA rule and my author rule. I keep the `hidden` attribute for semantic correctness.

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

    // Set the semantic `hidden` attribute as well as an inline `display: none`.
    // An inline style is required: the author rule `form { display: flex }`
    // outranks the user-agent `[hidden] { display: none }`, so the attribute
    // alone would not actually remove the form from layout.
    form.hidden = true;
    form.style.display = 'none';

    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('is-visible');
  });
});
```