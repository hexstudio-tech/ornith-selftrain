(function () {
  "use strict";

  var form = document.getElementById("signup");
  var success = document.getElementById("success");

  var emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  // Validation order matters: this is also the focus order.
  var fields = [
    {
      id: "name",
      validate: function (value) {
        if (value.trim() === "") {
          return "Please enter your full name.";
        }
        return "";
      }
    },
    {
      id: "email",
      validate: function (value) {
        if (!emailRe.test(value.trim())) {
          return "Please enter a valid email address.";
        }
        return "";
      }
    },
    {
      id: "password",
      validate: function (value) {
        if (value.length < 8 || !/\d/.test(value)) {
          return "Password must be at least 8 characters and include a digit.";
        }
        return "";
      }
    },
    {
      id: "confirm",
      validate: function (value, formEl) {
        var password = formEl.querySelector("#password").value;
        if (value === "" || value !== password) {
          return "Passwords must match.";
        }
        return "";
      }
    }
  ];

  function setFieldState(field, message) {
    var input = document.getElementById(field.id);
    var errorEl = document.getElementById(field.id + "-error");
    if (message) {
      input.setAttribute("aria-invalid", "true");
      errorEl.textContent = message;
    } else {
      input.removeAttribute("aria-invalid");
      errorEl.textContent = "";
    }
  }

  form.addEventListener("submit", function (event) {
    // Never reload or navigate.
    event.preventDefault();

    var firstInvalid = null;

    fields.forEach(function (field) {
      var input = document.getElementById(field.id);
      var message = field.validate(input.value, form);
      setFieldState(field, message);
      if (message && !firstInvalid) {
        firstInvalid = input;
      }
    });

    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    // All fields valid: hide form, reveal success message.
    var name = document.getElementById("name").value.trim();
    form.classList.add("is-hidden");
    success.textContent = "Welcome, " + name + "!";
    success.classList.add("is-visible");
  });
})();
