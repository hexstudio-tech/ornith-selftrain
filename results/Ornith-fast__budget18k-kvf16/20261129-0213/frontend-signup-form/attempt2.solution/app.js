(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');
  var nameInput = document.getElementById('name');

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var fields = [
    {
      input: document.getElementById('name'),
      error: document.getElementById('name-error'),
      message: function (value) {
        return value.trim() === '' ? 'Please enter your full name.' : '';
      }
    },
    {
      input: document.getElementById('email'),
      error: document.getElementById('email-error'),
      message: function (value) {
        var v = value.trim();
        if (v === '') return 'Please enter your email address.';
        return emailPattern.test(v) ? '' : 'Please enter a valid email address.';
      }
    },
    {
      input: document.getElementById('password'),
      error: document.getElementById('password-error'),
      message: function (value) {
        if (value.length === 0) return 'Please enter a password.';
        if (value.length < 8) return 'Password must be at least 8 characters.';
        if (!/\d/.test(value)) return 'Password must contain at least one digit.';
        return '';
      }
    },
    {
      input: document.getElementById('confirm'),
      error: document.getElementById('confirm-error'),
      message: function (value) {
        if (value.length === 0) return 'Please confirm your password.';
        if (value !== document.getElementById('password').value) return 'Passwords do not match.';
        return '';
      }
    }
  ];

  function setFieldState(field, message) {
    if (message) {
      field.error.textContent = message;
      field.input.setAttribute('aria-invalid', 'true');
    } else {
      // Avoid announcing an empty "blank" when a previously invalid field is now valid.
      if (field.error.textContent !== '') {
        field.error.textContent = '';
      }
      field.input.removeAttribute('aria-invalid');
    }
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var firstInvalid = null;

    for (var i = 0; i < fields.length; i++) {
      var field = fields[i];
      var message = field.message(field.input.value);
      setFieldState(field, message);
      if (message && !firstInvalid) {
        firstInvalid = field;
      }
    }

    if (firstInvalid) {
      firstInvalid.input.focus();
      return;
    }

    // All valid: hide the form and reveal the success message.
    form.classList.add('is-hidden');
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('is-visible');
    success.focus();
  });
})();
