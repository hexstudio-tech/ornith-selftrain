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

    <div id="success" role="status" aria-live="polite" tabindex="-1" hidden>
      Welcome, ...!
    </div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #4a4a4a;
  --color-error: #8a0a0a;
  --color-error-bg: #fff4f4;
  --color-focus: #0047a0;
  --color-btn: #0047a0;
  --color-btn-hover: #003375;
  --color-success-text: #0f4a24;
  --color-success-bg: #e6f0ea;
  --color-success-border: #1a7a3a;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  margin: 0;
  padding: 0;
  background: var(--color-bg);
  color: var(--color-text);
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  padding: 2rem 1.5rem 3rem;
}

h1 {
  font-size: 1.75rem;
  line-height: 1.2;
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
  font-size: 1rem;
}

input {
  font-size: 1rem;
  padding: 0.625rem 0.75rem;
  color: var(--color-text);
  background: var(--color-bg);
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:hover {
  border-color: #2a2a2a;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
  background: var(--color-error-bg);
}

.error {
  margin: 0;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--color-error);
  min-height: 1.1em;
}

.error:not(:empty)::before {
  content: "\26A0 FE0F  ";
}

button {
  font-size: 1rem;
  font-weight: 600;
  padding: 0.75rem 1rem;
  color: #ffffff;
  background: var(--color-btn);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: var(--color-btn-hover);
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  padding: 1rem 1.25rem;
  font-weight: 600;
  color: var(--color-success-text);
  background: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 4px;
}

#success[hidden] {
  display: none;
}
```

app.js
```javascript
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
```