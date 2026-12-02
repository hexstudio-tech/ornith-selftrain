I'll build the complete accessible sign-up form. Let me address each requirement: structure, error elements with `aria-describedby`, validation rules, submit handling with focus management, success state, no-reload, and WCAG-compliant contrast/focus indicators.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Create your account</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>Create your account</h1>
    <form id="signup" novalidate>
      <div class="field">
        <label for="name">Full name</label>
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error">
        <p id="name-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error">
        <p id="email-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error">
        <p id="password-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status"></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #eef1f4;
  --card-bg: #ffffff;
  --text: #1a1a1a;      /* high-contrast body/label text */
  --border: #5c5c5c;    /* input border, >= 4.5:1 on white */
  --error: #9b0018;     /* dark red, high-contrast error text */
  --focus: #0051a3;     /* dark blue focus ring */
  --success-text: #0a5c23;
  --success-border: #0a5c23;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 28rem;
  margin: 0 auto;
  background: var(--card-bg);
  padding: 2rem;
  border-radius: 0.5rem;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.25);
}

h1 {
  margin-top: 0;
  font-size: 1.5rem;
}

form {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
}

label {
  font-weight: 600;
  color: var(--text);
}

input {
  font: inherit;
  color: var(--text);
  background: #fff;
  padding: 0.6rem 0.75rem;
  border: 2px solid var(--border);
  border-radius: 0.375rem;
}

input:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

/* Colour is not the only indicator: messages also convey the error. */
input[aria-invalid="true"] {
  border-color: var(--error);
}

button {
  font: inherit;
  font-weight: 600;
  color: #fff;
  background: var(--focus);
  padding: 0.75rem 1rem;
  border: 2px solid transparent;
  border-radius: 0.375rem;
  cursor: pointer;
}

button:hover {
  background: #003d7d;
}

button:focus-visible {
  outline: 3px solid var(--text);
  outline-offset: 2px;
}

.error {
  margin: 0;
  color: var(--error);
  font-size: 0.95rem;
  min-height: 1.25em;
}

/* Don't reserve space when there is no message. */
.error:empty {
  min-height: 0;
  margin: 0;
}

#success {
  margin-top: 1.25rem;
  padding: 1rem;
  color: var(--success-text);
  background: #e9f6ec;
  border: 2px solid var(--success-border);
  border-radius: 0.375rem;
  font-weight: 600;
  display: none;
}

#success.is-visible {
  display: block;
}

form.is-hidden {
  display: none;
}
```

app.js
```javascript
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
```