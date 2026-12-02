(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName(value) {
    return value.trim() !== '' ? '' : 'Please enter your full name.';
  }

  function validateEmail(value) {
    return emailPattern.test(value.trim()) ? '' : 'Please enter a valid email address.';
  }

  function validatePassword(value) {
    if (value.length < 8) return 'Password must be at least 8 characters.';
    if (!/\d/.test(value)) return 'Password must include at least one digit.';
    return '';
  }

  function validateConfirm(value, data) {
    if (value === '' || value !== data.password) {
      return 'Please enter the same password again.';
    }
    return '';
  }

  // Order matters: this defines the "first invalid field" priority.
  var fields = [
    { id: 'name', validate: validateName },
    { id: 'email', validate: validateEmail },
    { id: 'password', validate: validatePassword },
    { id: 'confirm', validate: validateConfirm }
  ];

  function validate() {
    var data = { password: passwordInput.value };
    var firstInvalid = null;

    fields.forEach(function (field) {
      var input = document.getElementById(field.id);
      var errorEl = document.getElementById(field.id + '-error');
      var message = field.validate(input.value, data);

      if (message) {
        errorEl.textContent = message;
        input.setAttribute('aria-invalid', 'true');
        if (!firstInvalid) {
          firstInvalid = input;
        }
      } else {
        errorEl.textContent = '';
        input.removeAttribute('aria-invalid');
      }
    });

    return firstInvalid;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var firstInvalid = validate();

    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    form.style.display = 'none';
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('visible');
    success.focus();
  });
})();
