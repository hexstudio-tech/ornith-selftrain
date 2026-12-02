(function () {
  'use strict';

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var success = document.getElementById('success');

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function getError(id) {
    return document.getElementById(id + '-error');
  }

  function setError(id, message) {
    document.getElementById(id).setAttribute('aria-invalid', 'true');
    getError(id).textContent = message;
  }

  function clearError(id) {
    document.getElementById(id).setAttribute('aria-invalid', 'false');
    getError(id).textContent = '';
  }

  function validateName() {
    var value = nameInput.value.trim();
    if (value === '') {
      setError('name', 'Please enter your full name.');
      return false;
    }
    clearError('name');
    return true;
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!emailPattern.test(value)) {
      setError('email', 'Please enter a valid email address.');
      return false;
    }
    clearError('email');
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8 || !/\d/.test(value)) {
      setError('password', 'Password must be at least 8 characters and include at least one digit.');
      return false;
    }
    clearError('password');
    return true;
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === '' || value !== passwordInput.value) {
      setError('confirm', 'Passwords do not match.');
      return false;
    }
    clearError('confirm');
    return true;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var nameValid = validateName();
    var emailValid = validateEmail();
    var passwordValid = validatePassword();
    var confirmValid = validateConfirm();

    if (!nameValid || !emailValid || !passwordValid || !confirmValid) {
      if (!nameValid) {
        nameInput.focus();
      } else if (!emailValid) {
        emailInput.focus();
      } else if (!passwordValid) {
        passwordInput.focus();
      } else {
        confirmInput.focus();
      }
      return;
    }

    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('is-visible');
    form.hidden = true;
    success.setAttribute('tabindex', '-1');
    success.focus();
  });
})();
