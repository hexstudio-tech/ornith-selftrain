(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  var digitRe = /\d/;

  var fields = [
    {
      id: 'name',
      input: document.getElementById('name'),
      error: document.getElementById('name-error'),
      validate: function (value) {
        if (value.trim() === '') {
          return 'Please enter your full name.';
        }
        return '';
      }
    },
    {
      id: 'email',
      input: document.getElementById('email'),
      error: document.getElementById('email-error'),
      validate: function (value) {
        var text = value.trim();
        if (text === '') {
          return 'Please enter your email address.';
        }
        if (!emailRe.test(text)) {
          return 'Please enter a valid email address.';
        }
        return '';
      }
    },
    {
      id: 'password',
      input: document.getElementById('password'),
      error: document.getElementById('password-error'),
      validate: function (value) {
        if (value === '') {
          return 'Please enter a password.';
        }
        if (value.length < 8) {
          return 'Password must be at least 8 characters.';
        }
        if (!digitRe.test(value)) {
          return 'Password must contain at least one digit.';
        }
        return '';
      }
    },
    {
      id: 'confirm',
      input: document.getElementById('confirm'),
      error: document.getElementById('confirm-error'),
      validate: function (value) {
        if (value === '') {
          return 'Please confirm your password.';
        }
        if (value !== document.getElementById('password').value) {
          return 'Passwords do not match.';
        }
        return '';
      }
    }
  ];

  function setFieldState(field, message) {
    field.error.textContent = message || '';
    field.input.setAttribute('aria-invalid', message ? 'true' : 'false');
  }

  function validateAll() {
    var firstInvalid = null;
    for (var i = 0; i < fields.length; i++) {
      var field = fields[i];
      var message = field.validate(field.input.value);
      setFieldState(field, message);
      if (message && firstInvalid === null) {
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
    document.getElementById('success-message').textContent = 'Welcome, ' + name + '!';
    form.hidden = true;
    success.hidden = false;
  });
})();
