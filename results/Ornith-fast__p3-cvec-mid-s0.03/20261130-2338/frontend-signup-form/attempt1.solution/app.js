(function () {
  "use strict";

  const form = document.getElementById("signup");
  const nameInput = document.getElementById("name");
  const emailInput = document.getElementById("email");
  const passwordInput = document.getElementById("password");
  const confirmInput = document.getElementById("confirm");
  const successDiv = document.getElementById("success");

  const emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function setError(fieldId, message) {
    const errorEl = document.getElementById(fieldId + "-error");
    const input = document.getElementById(fieldId);

    if (message) {
      errorEl.textContent = message;
      input.setAttribute("aria-invalid", "true");
    } else {
      errorEl.textContent = "";
      input.removeAttribute("aria-invalid");
    }
  }

  function validateName() {
    const value = nameInput.value.trim();
    if (!value) {
      setError("name", "Please enter your full name.");
      return false;
    }
    setError("name", "");
    return true;
  }

  function validateEmail() {
    const value = emailInput.value.trim();
    if (!emailPattern.test(value)) {
      setError("email", "Please enter a valid email address.");
      return false;
    }
    setError("email", "");
    return true;
  }

  function validatePassword() {
    const value = passwordInput.value;
    const hasDigit = /\d/.test(value);
    if (value.length < 8 || !hasDigit) {
      setError("password", "Password must be at least 8 characters and include at least one digit.");
      return false;
    }
    setError("password", "");
    return true;
  }

  function validateConfirm() {
    const value = confirmInput.value;
    if (!value || value !== passwordInput.value) {
      setError("confirm", "Passwords must match.");
      return false;
    }
    setError("confirm", "");
    return true;
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    const isNameValid = validateName();
    const isEmailValid = validateEmail();
    const isPasswordValid = validatePassword();
    const isConfirmValid = validateConfirm();

    if (!isNameValid || !isEmailValid || !isPasswordValid || !isConfirmValid) {
      if (!isNameValid) {
        nameInput.focus();
      } else if (!isEmailValid) {
        emailInput.focus();
      } else if (!isPasswordValid) {
        passwordInput.focus();
      } else {
        confirmInput.focus();
      }
      return;
    }

    successDiv.textContent = "Welcome, " + nameInput.value.trim() + "!";
    successDiv.hidden = false;
    form.hidden = true;
  });
})();
