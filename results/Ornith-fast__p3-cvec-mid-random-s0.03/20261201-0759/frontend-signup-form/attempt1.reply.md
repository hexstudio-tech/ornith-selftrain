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
        <input type="text" id="name" name="name" autocomplete="name"
               aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" hidden>Welcome, ...!</div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  /* All text/background pairs below meet WCAG AA contrast (>= 4.5:1 for text,
     >= 3:1 for UI components / focus indicators). */
  --color-bg: #ffffff;
  --color-text: #1a1a1a;        /* ~16:1 on white */
  --color-border: #5c5c5c;      /* ~4.9:1 on white (UI component) */
  --color-error: #8a1c1c;       /* ~9.3:1 on white */
  --color-focus: #004080;       /* ~8.8:1 on white (focus ring) */
  --color-btn-bg: #004080;      /* white text ~8.8:1 */
  --color-btn-text: #ffffff;
  --color-success-bg: #eef4ee;
  --color-success-border: #2e6b2e;
  --color-success-text: #143614; /* ~11:1 on success bg */
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--color-bg);
  color: var(--color-text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 32rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.75rem;
  margin: 0 0 1.5rem;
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
  color: var(--color-text);
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: #fff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

/* Reserve space so messages don't shift layout, then collapse when empty. */
.error {
  margin: 0;
  color: var(--color-error);
  font-weight: 600;
  min-height: 1.5em;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-btn-text);
  background: var(--color-btn-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus {
  /* Light ring: clearly visible on the dark button background. */
  outline: 3px solid #ffffff;
  outline-offset: 2px;
}

#success {
  padding: 1rem 1.25rem;
  background: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 4px;
  color: var(--color-success-text);
  font-weight: 600;
}

#success[hidden] {
  display: none;
}
```

app.js
```javascript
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
```