(function () {
  "use strict";

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var form = document.getElementById("signup");
  var nameInput = document.getElementById("name");
  var emailInput = document.getElementById("email");
  var passwordInput = document.getElementById("password");
  var confirmInput = document.getElementById("confirm");
  var success = document.getElementById("success");

  var fields = [
    { input: nameInput, errorId: "name-error", validate: validateName },
    { input: emailInput, errorId: "email-error", validate: validateEmail },
    { input: passwordInput, errorId: "password-error", validate: validatePassword },
    { input: confirmInput, errorId: "confirm-error", validate: validateConfirm }
  ];

  function setError(input, message) {
    var errorEl = document.getElementById(input.id + "-error");
    errorEl.textContent = message;
    input.setAttribute("aria-invalid", "true");
  }

  function clearError(input) {
    var errorEl = document.getElementById(input.id + "-error");
    errorEl.textContent = "";
    input.removeAttribute("aria-invalid");
  }

  function validateName() {
    if (nameInput.value.trim() === "") {
      setError(nameInput, "Please enter your full name.");
      return false;
    }
    clearError(nameInput);
    return true;
  }

  function validateEmail() {
    if (!EMAIL_RE.test(emailInput.value.trim())) {
      setError(emailInput, "Please enter a valid email address.");
      return false;
    }
    clearError(emailInput);
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8) {
      setError(passwordInput, "Password must be at least 8 characters.");
      return false;
    }
    if (!/\d/.test(value)) {
      setError(passwordInput, "Password must contain at least one digit.");
      return false;
    }
    clearError(passwordInput);
    return true;
  }

  function validateConfirm() {
    if (confirmInput.value === "") {
      setError(confirmInput, "Please confirm your password.");
      return false;
    }
    if (confirmInput.value !== passwordInput.value) {
      setError(confirmInput, "Passwords do not match.");
      return false;
    }
    clearError(confirmInput);
    return true;
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    var results = fields.map(function (field) {
      return { field: field, valid: field.validate() };
    });

    if (results.some(function (r) { return !r.valid; })) {
      var firstInvalid = results.filter(function (r) { return !r.valid; })[0];
      firstInvalid.field.input.focus();
      return;
    }

    form.hidden = true;
    form.style.display = "none";
    success.textContent = "Welcome, " + nameInput.value.trim() + "!";
    success.removeAttribute("hidden");
  });
})();
