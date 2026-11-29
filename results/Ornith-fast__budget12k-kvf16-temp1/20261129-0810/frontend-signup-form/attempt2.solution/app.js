(function () {
  "use strict";

  var form = document.getElementById("signup");
  var success = document.getElementById("success");

  var EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var fields = [
    {
      id: "name",
      validate: function (value) {
        if (value.trim() === "") {
          return "Please enter your full name.";
        }
        return "";
      },
    },
    {
      id: "email",
      validate: function (value) {
        if (!EMAIL_PATTERN.test(value.trim())) {
          return "Please enter a valid email address.";
        }
        return "";
      },
    },
    {
      id: "password",
      validate: function (value) {
        if (value.length < 8) {
          return "Password must be at least 8 characters.";
        }
        if (!/\d/.test(value)) {
          return "Password must contain at least one digit.";
        }
        return "";
      },
    },
    {
      id: "confirm",
      validate: function (value, values) {
        if (value === "") {
          return "Please confirm your password.";
        }
        if (value !== values.password) {
          return "Passwords do not match.";
        }
        return "";
      },
    },
  ];

  function setError(field, message) {
    var input = document.getElementById(field.id);
    var error = document.getElementById(field.id + "-error");

    if (message) {
      input.setAttribute("aria-invalid", "true");
      error.textContent = message;
    } else {
      input.removeAttribute("aria-invalid");
      error.textContent = "";
    }
  }

  function validateAll() {
    var values = {};
    var firstInvalid = null;

    fields.forEach(function (field) {
      var input = document.getElementById(field.id);
      values[field.id] = input.value;

      var message = field.validate(input.value, values);
      setError(field, message);

      if (message && firstInvalid === null) {
        firstInvalid = input;
      }
    });

    return { firstInvalid: firstInvalid, allValid: firstInvalid === null };
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    var result = validateAll();

    if (!result.allValid) {
      if (result.firstInvalid) {
        result.firstInvalid.focus();
      }
      return;
    }

    var name = document.getElementById("name").value.trim();
    success.textContent = "Welcome, " + name + "!";
    success.removeAttribute("hidden");
    // Inline style so display:none wins over the #signup { display: flex } rule,
    // otherwise the form would still be visible (computed display: flex).
    form.style.display = "none";

    success.setAttribute("tabindex", "-1");
    success.focus();
  });
})();
