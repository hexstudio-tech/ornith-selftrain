(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var fields = [
    {
      id: 'name',
      errorId: 'name-error',
      validate: function (value) {
        var trimmed = value.trim();
        if (!trimmed) {
          return 'Please enter your full name.';
        }
        return '';
      }
    },
    {
      id: 'email',
      errorId: 'email-error',
      validate: function (value) {
        var trimmed = value.trim();
        if (!trimmed) {
          return 'Please enter your email address.';
        }
        if (!emailRe.test(trimmed)) {
          return 'Please enter a valid email address.';
        }
        return '';
      }
    },
    {
      id: 'password',
      errorId: 'password-error',
      validate: function (value) {
        if (!value) {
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
    },
    {
      id: 'confirm',
      errorId: 'confirm-error',
      validate: function (value) {
        var password = document.getElementById('password').value;
        if (!value) {
          return 'Please confirm your password.';
        }
        if (value !== password) {
          return 'Passwords do not match.';
        }
        return '';
      }
    }
  ];

  function setFieldState(field, message) {
    var input = document.getElementById(field.id);
    var errorEl = document.getElementById(field.errorId);

    if (message) {
      input.setAttribute('aria-invalid', 'true');
      input.classList.add('is-invalid');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      input.classList.remove('is-invalid');
      errorEl.textContent = '';
    }
  }

  function validateAll() {
    var results = fields.map(function (field) {
      var input = document.getElementById(field.id);
      return { field: field, input: input, message: field.validate(input.value) };
    });

    var firstInvalid = null;
    for (var i = 0; i < results.length; i++) {
      var current = results[i];
      setFieldState(current.field, current.message);
      if (!firstInvalid && current.message) {
        firstInvalid = current;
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

    var name = document.getElementById('name').value.trim();
    document.getElementById('success-message').textContent = 'Welcome, ' + name + '!';
    form.setAttribute('hidden', '');
    success.removeAttribute('hidden');
  });
})();
