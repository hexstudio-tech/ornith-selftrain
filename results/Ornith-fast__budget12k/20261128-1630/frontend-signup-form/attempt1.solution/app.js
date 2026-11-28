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
