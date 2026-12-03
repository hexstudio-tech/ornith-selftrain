(function () {
  'use strict';

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var successDiv = document.getElementById('success');

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function errorEl(fieldId) {
    return document.getElementById(fieldId + '-error');
  }

  function markInvalid(fieldId, message) {
    document.getElementById(fieldId).setAttribute('aria-invalid', 'true');
    errorEl(fieldId).textContent = message;
  }

  function markValid(fieldId) {
    document.getElementById(fieldId).removeAttribute('aria-invalid');
    errorEl(fieldId).textContent = '';
  }

  function validateName() {
    if (nameInput.value.trim() === '') {
      markInvalid('name', 'Please enter your full name.');
      return false;
    }
    markValid('name');
    return true;
  }

  function validateEmail() {
    if (!emailPattern.test(emailInput.value.trim())) {
      markInvalid('email', 'Please enter a valid email address, for example name@example.com.');
      return false;
    }
    markValid('email');
    return true;
  }

  function validatePassword() {
    if (passwordInput.value.length < 8) {
      markInvalid('password', 'Password must be at least 8 characters long.');
      return false;
    }
    if (!/\d/.test(passwordInput.value)) {
      markInvalid('password', 'Password must contain at least one digit.');
      return false;
    }
    markValid('password');
    return true;
  }

  function validateConfirm() {
    if (confirmInput.value === '') {
      markInvalid('confirm', 'Please confirm your password.');
      return false;
    }
    if (confirmInput.value !== passwordInput.value) {
      markInvalid('confirm', 'The two passwords do not match.');
      return false;
    }
    markValid('confirm');
    return true;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var nameOk = validateName();
    var emailOk = validateEmail();
    var passwordOk = validatePassword();
    var confirmOk = validateConfirm();

    if (!(nameOk && emailOk && passwordOk && confirmOk)) {
      if (!nameOk) {
        nameInput.focus();
      } else if (!emailOk) {
        emailInput.focus();
      } else if (!passwordOk) {
        passwordInput.focus();
      } else {
        confirmInput.focus();
      }
      return;
    }

    form.style.display = 'none';
    successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    successDiv.classList.add('is-visible');
  });
})();
