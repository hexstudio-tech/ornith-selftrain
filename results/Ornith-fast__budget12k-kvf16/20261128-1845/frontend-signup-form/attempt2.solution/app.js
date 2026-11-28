(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName(value) {
    return value.trim() === '' ? 'Please enter your full name.' : '';
  }

  function validateEmail(value) {
    var trimmed = value.trim();
    if (trimmed === '') return 'Please enter your email address.';
    if (!EMAIL_RE.test(trimmed)) return 'Please enter a valid email address.';
    return '';
  }

  function validatePassword(value) {
    if (value === '') return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters long.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function validateConfirm(value, password) {
    if (value === '') return 'Please confirm your password.';
    if (value !== password) return 'Passwords do not match.';
    return '';
  }

  var fields = [
    { id: 'name', validate: validateName },
    { id: 'email', validate: validateEmail },
    { id: 'password', validate: validatePassword },
    { id: 'confirm', validate: validateConfirm }
  ];

  function applyResult(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      error.textContent = message;
    } else {
      input.setAttribute('aria-invalid', 'false');
      error.textContent = '';
    }
    return message;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var values = {
      name: form.elements['name'].value,
      email: form.elements['email'].value,
      password: form.elements['password'].value,
      confirm: form.elements['confirm'].value
    };

    var messages = fields.map(function (field) {
      if (field.id === 'confirm') {
        return applyResult(field.id, field.validate(values.confirm, values.password));
      }
      return applyResult(field.id, field.validate(values[field.id]));
    });

    // Move focus to the first invalid field, in field order, and stop.
    for (var i = 0; i < messages.length; i++) {
      if (messages[i]) {
        document.getElementById(fields[i].id).focus();
        return;
      }
    }

    // All fields are valid: hide the form and show the success message.
    // Use an inline display:none so the form is unambiguously hidden from
    // layout and the accessibility tree (robust across environments).
    form.style.display = 'none';
    form.hidden = true;

    success.hidden = false;
    success.textContent = 'Welcome, ' + values.name.trim() + '!';
  });
})();
