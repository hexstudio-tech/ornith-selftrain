(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  // Validation order (also used to pick the first invalid field for focus).
  var order = ['name', 'email', 'password', 'confirm'];
  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function messageFor(id, value) {
    switch (id) {
      case 'name':
        return value.trim() ? '' : 'Please enter your full name.';

      case 'email':
        if (!value.trim()) return 'Please enter your email address.';
        return EMAIL_RE.test(value) ? '' : 'Please enter a valid email address.';

      case 'password':
        if (!value) return 'Please enter a password.';
        if (value.length < 8) return 'Password must be at least 8 characters.';
        if (!/\d/.test(value)) return 'Password must contain at least one digit.';
        return '';

      case 'confirm':
        if (!value) return 'Please confirm your password.';
        if (value !== document.getElementById('password').value) {
          return 'Passwords do not match.';
        }
        return '';

      default:
        return '';
    }
  }

  function setFieldError(id, message) {
    var input = document.getElementById(id);
    var errorEl = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      errorEl.textContent = '';
    }
  }

  function validate() {
    var firstInvalid = null;
    for (var i = 0; i < order.length; i++) {
      var id = order[i];
      var value = document.getElementById(id).value;
      var message = messageFor(id, value);
      setFieldError(id, message);
      if (message && !firstInvalid) {
        firstInvalid = id;
      }
    }
    return firstInvalid;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault(); // never reload / navigate

    var firstInvalid = validate();

    if (firstInvalid) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    var name = document.getElementById('name').value.trim();
    success.textContent = 'Welcome, ' + name + '!';
    form.hidden = true;
    success.hidden = false;
    success.focus();
  });
})();
