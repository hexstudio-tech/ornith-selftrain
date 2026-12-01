document.addEventListener('DOMContentLoaded', () => {
  const form = document.getElementById('signup');
  const name = document.getElementById('name');
  const email = document.getElementById('email');
  const password = document.getElementById('password');
  const confirm = document.getElementById('confirm');
  const success = document.getElementById('success');

  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  const validators = {
    name: () => {
      const value = name.value.trim();
      if (!value) return 'Please enter your full name.';
      return '';
    },
    email: () => {
      const value = email.value.trim();
      if (!value) return 'Please enter your email address.';
      if (!emailRegex.test(value)) return 'Please enter a valid email address.';
      return '';
    },
    password: () => {
      const value = password.value;
      if (!value) return 'Please enter a password.';
      if (value.length < 8) return 'Password must be at least 8 characters.';
      if (!/\d/.test(value)) return 'Password must contain at least one digit.';
      return '';
    },
    confirm: () => {
      const value = confirm.value;
      if (!value) return 'Please confirm your password.';
      if (value !== password.value) return 'Passwords do not match.';
      return '';
    },
  };

  const fieldOrder = ['name', 'email', 'password', 'confirm'];

  function validateField(field) {
    const message = validators[field]();
    const errorEl = document.getElementById(`${field}-error`);
    const inputEl = document.getElementById(field);

    if (message) {
      inputEl.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
      errorEl.classList.remove('is-hidden');
    } else {
      inputEl.removeAttribute('aria-invalid');
      errorEl.textContent = '';
      errorEl.classList.add('is-hidden');
    }
    return message;
  }

  // Live validation: clear a field's error once it becomes valid.
  fieldOrder.forEach((field) => {
    const input = document.getElementById(field);
    input.addEventListener('input', () => {
      if (validators[field]()) {
        input.removeAttribute('aria-invalid');
        document.getElementById(`${field}-error`).classList.add('is-hidden');
      }
    });
  });

  form.addEventListener('submit', (event) => {
    event.preventDefault();

    let firstInvalid = null;

    for (const field of fieldOrder) {
      const message = validateField(field);
      if (message && !firstInvalid) {
        firstInvalid = field;
      }
    }

    const hasErrors = fieldOrder.some((field) => validators[field]());

    if (hasErrors) {
      if (firstInvalid) {
        document.getElementById(firstInvalid).focus();
      }
      return;
    }

    // All valid: hide the form and show the success message.
    success.textContent = `Welcome, ${name.value.trim()}!`;
    form.setAttribute('hidden', '');
    success.removeAttribute('hidden');
  });
});
