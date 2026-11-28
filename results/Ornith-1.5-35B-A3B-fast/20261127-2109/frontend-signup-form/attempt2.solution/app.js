document.addEventListener('DOMContentLoaded', () => {
  const form = document.getElementById('signup');
  const nameInput = document.getElementById('name');
  const emailInput = document.getElementById('email');
  const passwordInput = document.getElementById('password');
  const confirmInput = document.getElementById('confirm');
  const success = document.getElementById('success');

  const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function setFieldState(input, message) {
    const errorEl = document.getElementById(input.id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      errorEl.textContent = '';
    }
  }

  function validateName() {
    if (nameInput.value.trim() === '') {
      setFieldState(nameInput, 'Please enter your full name.');
      return false;
    }
    setFieldState(nameInput, '');
    return true;
  }

  function validateEmail() {
    if (!EMAIL_PATTERN.test(emailInput.value.trim())) {
      setFieldState(emailInput, 'Please enter a valid email address.');
      return false;
    }
    setFieldState(emailInput, '');
    return true;
  }

  function validatePassword() {
    const value = passwordInput.value;
    if (value.length < 8) {
      setFieldState(passwordInput, 'Password must be at least 8 characters.');
      return false;
    }
    if (!/\d/.test(value)) {
      setFieldState(passwordInput, 'Password must contain at least one digit.');
      return false;
    }
    setFieldState(passwordInput, '');
    return true;
  }

  function validateConfirm() {
    if (confirmInput.value === '' || confirmInput.value !== passwordInput.value) {
      setFieldState(confirmInput, 'Passwords do not match.');
      return false;
    }
    setFieldState(confirmInput, '');
    return true;
  }

  form.addEventListener('submit', (event) => {
    event.preventDefault();

    const nameValid = validateName();
    const emailValid = validateEmail();
    const passwordValid = validatePassword();
    const confirmValid = validateConfirm();

    if (!(nameValid && emailValid && passwordValid && confirmValid)) {
      if (!nameValid) nameInput.focus();
      else if (!emailValid) emailInput.focus();
      else if (!passwordValid) passwordInput.focus();
      else confirmInput.focus();
      return;
    }

    // Set the semantic `hidden` attribute as well as an inline `display: none`.
    // An inline style is required: the author rule `form { display: flex }`
    // outranks the user-agent `[hidden] { display: none }`, so the attribute
    // alone would not actually remove the form from layout.
    form.hidden = true;
    form.style.display = 'none';

    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('is-visible');
  });
});
