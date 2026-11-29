document.addEventListener("DOMContentLoaded", function () {
  "use strict";

  var form = document.getElementById("signup");
  var nameInput = document.getElementById("name");
  var emailInput = document.getElementById("email");
  var passwordInput = document.getElementById("password");
  var confirmInput = document.getElementById("confirm");
  var successEl = document.getElementById("success");

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function showError(id, message) {
    var errorEl = document.getElementById(id + "-error");
    var input = document.getElementById(id);
    errorEl.textContent = message;
    input.setAttribute("aria-invalid", "true");
  }

  function clearError(id) {
    var errorEl = document.getElementById(id + "-error");
    var input = document.getElementById(id);
    errorEl.textContent = "";
    input.removeAttribute("aria-invalid");
  }

  function validateName() {
    if (nameInput.value.trim() === "") {
      showError("name", "Please enter your full name.");
      return false;
    }
    clearError("name");
    return true;
  }

  function validateEmail() {
    if (!emailPattern.test(emailInput.value.trim())) {
      showError("email", "Please enter a valid email address.");
      return false;
    }
    clearError("email");
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8 || !/\d/.test(value)) {
      showError("password",
        "Password must be at least 8 characters and include at least one digit.");
      return false;
    }
    clearError("password");
    return true;
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === "" || value !== passwordInput.value) {
      showError("confirm", "Passwords must match.");
      return false;
    }
    clearError("confirm");
    return true;
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    var isNameValid = validateName();
    var isEmailValid = validateEmail();
    var isPasswordValid = validatePassword();
    var isConfirmValid = validateConfirm();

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

    // All fields valid: hide the form and show the success message.
    successEl.textContent = "Welcome, " + nameInput.value.trim() + "!";
    form.hidden = true;
    successEl.removeAttribute("hidden");
    successEl.focus();
  });
});
