# Reasoning

I'll build the form so it satisfies validation, focus management, and WCAG AA. Key decisions:
- Use `aria-describedby` linking each input to its error `<p>`, `aria-invalid` toggled per field, and `role="alert"` on errors so messages are announced.
- Compute all errors first, then set `aria-invalid`/text, then move focus to the first invalid field (correct order so the live region announces once).
- Use high-contrast colors: text `#1a1a1a` (≈18:1), error `#7a1f1f` (≈10:1), focus ring `#1a56db` (≈6:1, exceeds the 3:1 focus-visible requirement), button white-on-blue (≈6:1).
- Success uses `role="status"`; keep it `hidden` until success, then remove `hidden` first and set text so the live region announces.
- `event.preventDefault()` prevents navigation.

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
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>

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
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #4a4a4a;
  --color-error: #7a1f1f;
  --color-focus: #1a56db;
  --color-button: #1a56db;
  --color-button-text: #ffffff;
  --color-success-text: #14532d;
  --color-success-bg: #dcfce7;
  --color-success-border: #14532d;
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
  margin-bottom: 1.5rem;
  font-size: 1.75rem;
}

.field {
  margin-bottom: 1.25rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.375rem;
}

input {
  display: block;
  width: 100%;
  padding: 0.625rem 0.75rem;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--color-text);
  background: var(--color-bg);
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

.error {
  margin: 0.375rem 0 0;
  min-height: 1.25rem;
  padding: 0 0.125rem;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
}

.error:empty {
  min-height: 0;
  margin: 0;
}

button {
  padding: 0.7rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-button-text);
  background: var(--color-button);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: #1449b8;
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
```

app.js
```javascript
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
```