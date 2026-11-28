document.addEventListener("DOMContentLoaded", function () {
  var form = document.getElementById("signup");
  var nameInput = document.getElementById("name");
  var emailInput = document.getElementById("email");
  var passwordInput = document.getElementById("password");
  var confirmInput = document.getElementById("confirm");
  var successDiv = document.getElementById("success");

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
      return "Password must contain at least one digit.";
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

  function setFieldState(input, message) {
    var errorEl = document.getElementById(input.id + "-error");
    if (message) {
      errorEl.textContent = message;
      input.setAttribute("aria-invalid", "true");
    } else {
      errorEl.textContent = "";
      input.removeAttribute("aria-invalid");
    }
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    var order = [
      { input: nameInput, message: validateName() },
      { input: emailInput, message: validateEmail() },
      { input: passwordInput, message: validatePassword() },
      { input: confirmInput, message: validateConfirm() }
    ];

    // Update aria-invalid + error text for every field.
    order.forEach(function (field) {
      setFieldState(field.input, field.message);
    });

    var firstInvalid = order.find(function (field) {
      return field.message !== "";
    });

    if (firstInvalid) {
      firstInvalid.input.focus();
      return;
    }

    // All fields valid: hide the form and reveal the success message.
    form.hidden = true;
    successDiv.hidden = false;
    successDiv.textContent = "Welcome, " + nameInput.value.trim() + "!";
  });
});
