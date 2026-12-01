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
    if (!value) return 'Please enter your full name.';
    return '';
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!value) return 'Please enter your email address.';
    if (!EMAIL_RE.test(value)) return 'Please enter a valid email address.';
    return '';
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (!value) return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (!value) return 'Please confirm your password.';
    if (value !== passwordInput.value) return 'Passwords do not match.';
    return '';
  }

  function setFieldState(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    error.textContent = message;
    if (message) {
      input.setAttribute('aria-invalid', 'true');
    } else {
      input.removeAttribute('aria-invalid');
    }
  }

  function validateAll() {
    var fields = [
      ['name', validateName()],
      ['email', validateEmail()],
      ['password', validatePassword()],
      ['confirm', validateConfirm()]
    ];

    var firstInvalid = null;
    for (var i = 0; i < fields.length; i++) {
      var id = fields[i][0];
      var message = fields[i][1];
      setFieldState(id, message);
      if (message && !firstInvalid) {
        firstInvalid = document.getElementById(id);
      }
    }
    return firstInvalid;
  }

  function clearField(id) {
    var message;
    if (id === 'name') message = validateName();
    else if (id === 'email') message = validateEmail();
    else if (id === 'confirm') message = validateConfirm();
    else message = validatePassword();
    setFieldState(id, message);
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var firstInvalid = validateAll();

    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.remove('hidden');
  });

  // Clear each field's error as soon as it becomes valid.
  nameInput.addEventListener('input', function () { clearField('name'); });
  emailInput.addEventListener('input', function () { clearField('email'); });
  passwordInput.addEventListener('input', function () {
    clearField('password');
    clearField('confirm');
  });
  confirmInput.addEventListener('input', function () { clearField('confirm'); });
})();
