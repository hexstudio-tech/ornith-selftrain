(function () {
  "use strict";

  var form = document.getElementById("signup");
  var nameInput = document.getElementById("name");
  var emailInput = document.getElementById("email");
  var passwordInput = document.getElementById("password");
  var confirmInput = document.getElementById("confirm");
  var successEl = document.getElementById("success");

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName() {
    if (nameInput.value.trim() === "") {
      return "Please enter your full name.";
    }
    return "";
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (value === "") {
      return "Please enter your email address.";
    }
    if (!emailPattern.test(value)) {
      return "Please enter a valid email address.";
    }
    return "";
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value === "") {
      return "Please enter a password.";
    }
    if (value.length < 8) {
      return "Password must be at least 8 characters.";
    }
    if (!/\d/.test(value)) {
      return "Password must include at least one digit.";
    }
    return "";
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === "") {
      return "Please confirm your password.";
    }
    if (value !== passwordInput.value) {
      return "Passwords do not match.";
    }
    return "";
  }

  function setFieldState(input, errorEl, message) {
    if (message) {
      input.setAttribute("aria-invalid", "true");
      errorEl.textContent = message;
    } else {
      input.setAttribute("aria-invalid", "false");
      errorEl.textContent = "";
    }
  }

  function findFirstInvalid() {
    if (nameInput.getAttribute("aria-invalid") === "true") return nameInput;
    if (emailInput.getAttribute("aria-invalid") === "true") return emailInput;
    if (passwordInput.getAttribute("aria-invalid") === "true") return passwordInput;
    if (confirmInput.getAttribute("aria-invalid") === "true") return confirmInput;
    return null;
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    var nameError = validateName();
    var emailError = validateEmail();
    var passwordError = validatePassword();
    var confirmError = validateConfirm();

    setFieldState(nameInput, document.getElementById("name-error"), nameError);
    setFieldState(emailInput, document.getElementById("email-error"), emailError);
    setFieldState(passwordInput, document.getElementById("password-error"), passwordError);
    setFieldState(confirmInput, document.getElementById("confirm-error"), confirmError);

    var firstInvalid = findFirstInvalid();
    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    form.hidden = true;
    form.style.display = "none";
    successEl.textContent = "Welcome, " + nameInput.value.trim() + "!";
    successEl.hidden = false;
    successEl.focus();
  });
})();
