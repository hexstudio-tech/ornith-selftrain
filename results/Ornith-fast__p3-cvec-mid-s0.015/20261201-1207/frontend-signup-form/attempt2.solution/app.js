(function () {
  'use strict';

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var success = document.getElementById('success');

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName() {
    var value = nameInput.value.trim();
    if (value === '') {
      return 'Please enter your full name.';
    }
    return '';
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!EMAIL_RE.test(value)) {
      return 'Please enter a valid email address, e.g. name@example.com.';
    }
    return '';
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8 || !/\d/.test(value)) {
      return 'Password must be at least 8 characters and include at least one digit.';
    }
    return '';
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === '' || value !== passwordInput.value) {
      return 'Passwords must match.';
    }
    return '';
  }

  var fields = [
    { input: nameInput, validate: validateName },
    { input: emailInput, validate: validateEmail },
    { input: passwordInput, validate: validatePassword },
    { input: confirmInput, validate: validateConfirm }
  ];

  function setFieldState(field, message) {
    var errorEl = document.getElementById(field.input.id + '-error');
    if (message) {
      errorEl.textContent = message;
      field.input.setAttribute('aria-invalid', 'true');
    } else {
      errorEl.textContent = '';
      field.input.removeAttribute('aria-invalid');
    }
  }

  form.addEventListener('submit', function (event) {
    // Never reload or navigate.
    event.preventDefault();

    var firstInvalid = null;

    fields.forEach(function (field) {
      var message = field.validate();
      setFieldState(field, message);
      if (message !== '' && firstInvalid === null) {
        firstInvalid = field.input;
      }
    });

    if (firstInvalid !== null) {
      firstInvalid.focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.hidden = false;
    success.focus();
  });
})();
