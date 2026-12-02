(function () {
  'use strict';

  var form = document.getElementById('signup');
  if (!form) {
    return;
  }

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var fields = [
    {
      key: 'name',
      input: document.getElementById('name'),
      error: document.getElementById('name-error'),
      validate: function () {
        return this.input.value.trim() === ''
          ? 'Please enter your full name.'
          : '';
      }
    },
    {
      key: 'email',
      input: document.getElementById('email'),
      error: document.getElementById('email-error'),
      validate: function () {
        var value = this.input.value.trim();
        if (value === '') {
          return 'Please enter your email address.';
        }
        if (!EMAIL_RE.test(value)) {
          return 'Please enter a valid email address.';
        }
        return '';
      }
    },
    {
      key: 'password',
      input: document.getElementById('password'),
      error: document.getElementById('password-error'),
      validate: function () {
        var value = this.input.value;
        if (value === '') {
          return 'Please enter a password.';
        }
        if (value.length < 8) {
          return 'Password must be at least 8 characters.';
        }
        if (!/\d/.test(value)) {
          return 'Password must include at least one digit.';
        }
        return '';
      }
    },
    {
      key: 'confirm',
      input: document.getElementById('confirm'),
      error: document.getElementById('confirm-error'),
      validate: function () {
        var value = this.input.value;
        if (value === '') {
          return 'Please confirm your password.';
        }
        if (value !== form.password.value) {
          return 'Passwords do not match.';
        }
        return '';
      }
    }
  ];

  function showFieldError(field, message) {
    if (message) {
      field.input.setAttribute('aria-invalid', 'true');
      field.error.textContent = message;
    } else {
      field.input.setAttribute('aria-invalid', 'false');
      field.error.textContent = '';
    }
  }

  function validateAll() {
    var firstInvalid = null;
    for (var i = 0; i < fields.length; i++) {
      var field = fields[i];
      var message = field.validate();
      showFieldError(field, message);
      if (firstInvalid === null && message) {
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
    form.classList.add('hidden');

    var success = document.getElementById('success');
    success.textContent = 'Welcome, ' + name + '!';
    success.classList.remove('hidden');
  });
})();
