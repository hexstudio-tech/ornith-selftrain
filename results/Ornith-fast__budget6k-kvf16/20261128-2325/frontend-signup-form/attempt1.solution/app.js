(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');
  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  // Validation order matters for focus management.
  var fields = [
    { id: 'name', validate: validateName },
    { id: 'email', validate: validateEmail },
    { id: 'password', validate: validatePassword },
    { id: 'confirm', validate: validateConfirm }
  ];

  function valueOf(id) {
    return document.getElementById(id).value;
  }

  function setError(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    input.setAttribute('aria-invalid', message ? 'true' : 'false');
    error.textContent = message || '';
  }

  function validateName() {
    if (valueOf('name').trim() === '') {
      return 'Please enter your full name.';
    }
    return '';
  }

  function validateEmail() {
    var value = valueOf('email').trim();
    if (value === '') {
      return 'Please enter your email address.';
    }
    if (!emailPattern.test(value)) {
      return 'Please enter a valid email address.';
    }
    return '';
  }

  function validatePassword() {
    var value = valueOf('password');
    if (value === '') {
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

  function validateConfirm() {
    var value = valueOf('confirm');
    if (value === '') {
      return 'Please confirm your password.';
    }
    if (value !== valueOf('password')) {
      return 'Passwords do not match.';
    }
    return '';
  }

  function handleSubmit(event) {
    event.preventDefault();

    var firstInvalid = null;
    for (var i = 0; i < fields.length; i++) {
      var message = fields[i].validate();
      setError(fields[i].id, message);
      if (message !== '' && firstInvalid === null) {
        firstInvalid = fields[i].id;
      }
    }

    if (firstInvalid !== null) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + valueOf('name').trim() + '!';
    success.hidden = false;
  }

  form.addEventListener('submit', handleSubmit);
})();
