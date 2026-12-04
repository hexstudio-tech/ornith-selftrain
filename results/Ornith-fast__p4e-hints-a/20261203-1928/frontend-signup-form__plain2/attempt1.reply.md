The problem is in the success handler. My CSS has `form { display: flex }`, which has higher specificity than the user-agent rule `*[hidden] { display: none }`. So setting `form.hidden = true` leaves the form's computed `display` as `flex`, and Playwright's `toBeHidden()` (which reads computed style) still sees it as visible.

The fix is to hide the form with an inline `display: none`, which always wins over other rules.

app.js
```js
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName(value) {
    if (!value.trim()) {
      return 'Please enter your full name.';
    }
    return '';
  }

  function validateEmail(value) {
    if (!emailRe.test(value)) {
      return 'Please enter a valid email address.';
    }
    return '';
  }

  function validatePassword(value) {
    if (value.length < 8) {
      return 'Password must be at least 8 characters.';
    }
    if (!/\d/.test(value)) {
      return 'Password must contain at least one digit.';
    }
    return '';
  }

  function validateConfirm(value, password) {
    if (!value) {
      return 'Please confirm your password.';
    }
    if (value !== password) {
      return 'Passwords do not match.';
    }
    return '';
  }

  function validateField(id) {
    var input = document.getElementById(id);
    var errorEl = document.getElementById(id + '-error');
    var password = document.getElementById('password').value;
    var message = '';

    switch (id) {
      case 'name':
        message = validateName(input.value);
        break;
      case 'email':
        message = validateEmail(input.value);
        break;
      case 'password':
        message = validatePassword(input.value);
        break;
      case 'confirm':
        message = validateConfirm(input.value, password);
        break;
    }

    if (message) {
      input.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
      return false;
    }

    input.removeAttribute('aria-invalid');
    errorEl.textContent = '';
    return true;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var order = ['name', 'email', 'password', 'confirm'];
    var firstInvalid = null;

    for (var i = 0; i < order.length; i++) {
      if (!validateField(order[i]) && firstInvalid === null) {
        firstInvalid = order[i];
      }
    }

    if (firstInvalid !== null) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    var name = document.getElementById('name').value.trim();
    form.style.display = 'none';
    success.textContent = 'Welcome, ' + name + '!';
    success.hidden = false;
  });
})();
```