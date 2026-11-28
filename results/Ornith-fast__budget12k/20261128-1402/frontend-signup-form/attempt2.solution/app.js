(function () {
  'use strict';

  var EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  var DIGIT_PATTERN = /\d/;

  function getFieldErrorId(fieldId) {
    return fieldId + '-error';
  }

  function setError(fieldId, message) {
    var field = document.getElementById(fieldId);
    var errorEl = document.getElementById(getFieldErrorId(fieldId));
    field.setAttribute('aria-invalid', 'true');
    errorEl.textContent = message;
  }

  function clearError(fieldId) {
    var field = document.getElementById(fieldId);
    var errorEl = document.getElementById(getFieldErrorId(fieldId));
    field.removeAttribute('aria-invalid');
    errorEl.textContent = '';
  }

  function validateName() {
    var value = document.getElementById('name').value.trim();
    if (value === '') {
      setError('name', 'Please enter your full name.');
      return false;
    }
    clearError('name');
    return true;
  }

  function validateEmail() {
    var value = document.getElementById('email').value.trim();
    if (!EMAIL_PATTERN.test(value)) {
      setError('email', 'Please enter a valid email address.');
      return false;
    }
    clearError('email');
    return true;
  }

  function validatePassword() {
    var value = document.getElementById('password').value;
    if (value.length < 8 || !DIGIT_PATTERN.test(value)) {
      setError('password', 'Password must be at least 8 characters and include at least one digit.');
      return false;
    }
    clearError('password');
    return true;
  }

  function validateConfirm() {
    var value = document.getElementById('confirm').value;
    var password = document.getElementById('password').value;
    if (value === '' || value !== password) {
      setError('confirm', 'Passwords must match.');
      return false;
    }
    clearError('confirm');
    return true;
  }

  function onSubmit(event) {
    event.preventDefault();

    var isNameValid = validateName();
    var isEmailValid = validateEmail();
    var isPasswordValid = validatePassword();
    var isConfirmValid = validateConfirm();

    if (!isNameValid) {
      document.getElementById('name').focus();
      return;
    }
    if (!isEmailValid) {
      document.getElementById('email').focus();
      return;
    }
    if (!isPasswordValid) {
      document.getElementById('password').focus();
      return;
    }
    if (!isConfirmValid) {
      document.getElementById('confirm').focus();
      return;
    }

    // All fields are valid.
    var name = document.getElementById('name').value.trim();
    var form = document.getElementById('signup');
    var success = document.getElementById('success');

    form.setAttribute('hidden', '');
    success.textContent = 'Welcome, ' + name + '!';
    success.removeAttribute('hidden');
  }

  document.addEventListener('DOMContentLoaded', function () {
    var form = document.getElementById('signup');
    if (form) {
      form.addEventListener('submit', onSubmit);
    }
  });
})();
