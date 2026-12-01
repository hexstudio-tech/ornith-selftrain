Here are the complete files implementing the accessible sign-up form.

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
        <input
          type="text"
          id="name"
          name="name"
          autocomplete="name"
          aria-required="true"
          aria-describedby="name-error" />
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input
          type="email"
          id="email"
          name="email"
          autocomplete="email"
          aria-required="true"
          aria-describedby="email-error" />
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input
          type="password"
          id="password"
          name="password"
          autocomplete="new-password"
          aria-required="true"
          aria-describedby="password-error" />
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input
          type="password"
          id="confirm"
          name="confirm"
          autocomplete="new-password"
          aria-required="true"
          aria-describedby="confirm-error" />
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" aria-live="polite" hidden></div>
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
  --color-focus: #1a1a1a;
  --color-error: #8b0000;
  --color-error-hover: #700000;
  --color-success-bg: #eef6ee;
  --color-success-text: #12331a;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--color-bg);
  color: var(--color-text);
  font-size: 1.125rem;
  line-height: 1.5;
}

main {
  max-width: 40rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.75rem;
  margin: 0 0 1.5rem;
}

form {
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

label {
  font-weight: 600;
  color: var(--color-text);
}

input {
  padding: 0.75rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: var(--color-bg);
  border: 2px solid var(--color-border);
  border-radius: 6px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
  min-height: 1.2em;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.875rem 1.25rem;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--color-bg);
  background: var(--color-error);
  border: 2px solid var(--color-error);
  border-radius: 6px;
  cursor: pointer;
}

button:hover {
  background: var(--color-error-hover);
  border-color: var(--color-error-hover);
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  margin-top: 1.5rem;
  padding: 1.25rem;
  background: var(--color-success-bg);
  color: var(--color-success-text);
  border: 2px solid var(--color-success-text);
  border-radius: 8px;
  font-size: 1.25rem;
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

  const form = document.getElementById("signup");
  const nameInput = document.getElementById("name");
  const emailInput = document.getElementById("email");
  const passwordInput = document.getElementById("password");
  const confirmInput = document.getElementById("confirm");
  const successDiv = document.getElementById("success");

  const emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function setError(fieldId, message) {
    const errorEl = document.getElementById(fieldId + "-error");
    const input = document.getElementById(fieldId);

    if (message) {
      errorEl.textContent = message;
      input.setAttribute("aria-invalid", "true");
    } else {
      errorEl.textContent = "";
      input.removeAttribute("aria-invalid");
    }
  }

  function validateName() {
    const value = nameInput.value.trim();
    if (!value) {
      setError("name", "Please enter your full name.");
      return false;
    }
    setError("name", "");
    return true;
  }

  function validateEmail() {
    const value = emailInput.value.trim();
    if (!emailPattern.test(value)) {
      setError("email", "Please enter a valid email address.");
      return false;
    }
    setError("email", "");
    return true;
  }

  function validatePassword() {
    const value = passwordInput.value;
    const hasDigit = /\d/.test(value);
    if (value.length < 8 || !hasDigit) {
      setError("password", "Password must be at least 8 characters and include at least one digit.");
      return false;
    }
    setError("password", "");
    return true;
  }

  function validateConfirm() {
    const value = confirmInput.value;
    if (!value || value !== passwordInput.value) {
      setError("confirm", "Passwords must match.");
      return false;
    }
    setError("confirm", "");
    return true;
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    const isNameValid = validateName();
    const isEmailValid = validateEmail();
    const isPasswordValid = validatePassword();
    const isConfirmValid = validateConfirm();

    if (!isNameValid || !isEmailValid || !isPasswordValid || !isConfirmValid) {
      if (!isNameValid) {
        nameInput.focus();
      } else if (!isEmailValid) {
        emailInput.focus();
      } else if (!isPasswordValid) {
        passwordInput.focus();
      } else {
        confirmInput.focus();
      }
      return;
    }

    successDiv.textContent = "Welcome, " + nameInput.value.trim() + "!";
    successDiv.hidden = false;
    form.hidden = true;
  });
})();
```

Notes on the implementation:
- **Accessibility**: Visible `<label for>` for each field, `aria-describedby` linking each input to its error `<p>`, `aria-required="true"`, `role="alert"`/`aria-live` on error messages so screen readers announce them, and `role="status"`/`aria-live="polite"` on the success message. Error text (`#8b0000`) and success text (`#12331a`) both clear WCAG 2 AA contrast against their backgrounds. Visible focus rings are provided.
- **Validation**: Runs all four rules on submit; invalid fields get `aria-invalid="true"` and a message, valid fields have empty errors and no `aria-invalid`. Focus moves to the first invalid field in order, and nothing else proceeds.
- **Success**: Form is hidden (`form.hidden = true`) and `#success` becomes visible with `Welcome, <trimmed name>!`. `preventDefault()` keeps the page from reloading.