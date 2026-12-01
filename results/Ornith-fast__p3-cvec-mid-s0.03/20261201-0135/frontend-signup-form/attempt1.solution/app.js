(function () {
  'use strict';

  const form = document.getElementById('signup');
  const success = document.getElementById('success');

  const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  const FIELD_ORDER = ['name', 'email', 'password', 'confirm'];

  function validateName(value) {
    if (!value.trim()) return 'Please enter your full name.';
    return '';
  }

  function validateEmail(value) {
    if (!value.trim()) return 'Please enter your email address.';
    if (!EMAIL_PATTERN.test(value.trim())) return 'Please enter a valid email address.';
    return '';
  }

  function validatePassword(value) {
    if (!value) return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function validateConfirm(value, password) {
    if (!value) return 'Please confirm your password.';
    if (value !== password) return 'Passwords do not match.';
    return '';
  }

  function setFieldState(id, message) {
    const input = document.getElementById(id);
    const error = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      error.textContent = message;
      return true;
    }
    input.removeAttribute('aria-invalid');
    error.textContent = '';
    return false;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    const values = {
      name: form.name.value,
      email: form.email.value,
      password: form.password.value,
      confirm: form.confirm.value
    };

    const messages = {
      name: validateName(values.name),
      email: validateEmail(values.email),
      password: validatePassword(values.password),
      confirm: validateConfirm(values.confirm, values.password)
    };

    let firstInvalid = null;
    for (const id of FIELD_ORDER) {
      const isValid = !messages[id];
      if (!isValid && firstInvalid === null) {
        firstInvalid = id;
      }
      setFieldState(id, messages[id]);
    }

    if (firstInvalid !== null) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + values.name.trim() + '!';
    success.hidden = false;
    success.focus();
  });
})();
