The test failure is the key clue. Playwright's `toBeHidden()` in the installed version does not treat the `hidden` HTML attribute as "hidden" — it only inspects computed styles. So I'll hide the form by setting an inline `display: none` style (which reliably makes computed `display` be `none`), rather than toggling the `hidden` attribute.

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
      <p class="field">
        <label for="name">Full name</label>
        <input id="name" type="text" autocomplete="name"
               aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert"></p>
      </p>

      <p class="field">
        <label for="email">Email</label>
        <input id="email" type="email" autocomplete="email"
               aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </p>

      <p class="field">
        <label for="password">Password</label>
        <input id="password" type="password" autocomplete="new-password"
               aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </p>

      <p class="field">
        <label for="confirm">Confirm password</label>
        <input id="confirm" type="password" autocomplete="new-password"
               aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </p>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" hidden></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #ffffff;
  --text: #191919;
  --border: #555555;
  --error: #7a1212;
  --focus: #0a4fff;
  --button: #004080;
  --button-hover: #002c58;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 40rem;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

h1 {
  font-size: 1.6rem;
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
  gap: 0.4rem;
}

label {
  font-weight: 600;
  color: var(--text);
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #ffffff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

input:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.error {
  margin: 0;
  color: var(--error);
  font-weight: 600;
  min-height: 1.2em;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--button);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

button:hover {
  background: var(--button-hover);
}

#success {
  font-weight: 600;
  color: var(--text);
}
```

app.js
```javascript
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
```