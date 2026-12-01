(function () {
  "use strict";

  var EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var form = document.getElementById("signup");
  var nameInput = document.getElementById("name");
  var emailInput = document.getElementById("email");
  var passwordInput = document.getElementById("password");
  var confirmInput = document.getElementById("confirm");
  var successDiv = document.getElementById("success");

  function validateName() {
    return nameInput.value.trim() === ""
      ? "Please enter your full name."
      : "";
  }

  function validateEmail() {
    return EMAIL_PATTERN.test(emailInput.value.trim())
      ? ""
      : "Please enter a valid email address.";
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8 || !/\d/.test(value)) {
      return "Password must be at least 8 characters and include at least one digit.";
    }
    return "";
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === "" || value !== passwordInput.value) {
      return "Passwords do not match.";
    }
    return "";
  }

  function setFieldState(input, errorEl, message) {
    if (message) {
      input.setAttribute("aria-invalid", "true");
      errorEl.textContent = message;
    } else {
      input.removeAttribute("aria-invalid");
      errorEl.textContent = "";
    }
  }

  form.addEventListener("submit", function (event) {
    // Never reload / navigate the page.
    event.preventDefault();

    var nameError = document.getElementById("name-error");
    var emailError = document.getElementById("email-error");
    var passwordError = document.getElementById("password-error");
    var confirmError = document.getElementById("confirm-error");

    var nameMessage = validateName();
    var emailMessage = validateEmail();
    var passwordMessage = validatePassword();
    var confirmMessage = validateConfirm();

    setFieldState(nameInput, nameError, nameMessage);
    setFieldState(emailInput, emailError, emailMessage);
    setFieldState(passwordInput, passwordError, passwordMessage);
    setFieldState(confirmInput, confirmError, confirmMessage);

    var anyInvalid =
      nameMessage || emailMessage || passwordMessage || confirmMessage;

    if (anyInvalid) {
      // Move focus to the first invalid field (in field order) and stop.
      if (nameMessage) {
        nameInput.focus();
      } else if (emailMessage) {
        emailInput.focus();
      } else if (passwordMessage) {
        passwordInput.focus();
      } else if (confirmMessage) {
        confirmInput.focus();
      }
      return;
    }

    // All fields valid: hide the form and show the success message.
    form.hidden = true;
    successDiv.textContent = "Welcome, " + nameInput.value.trim() + "!";
    successDiv.hidden = false;
  });
})();
