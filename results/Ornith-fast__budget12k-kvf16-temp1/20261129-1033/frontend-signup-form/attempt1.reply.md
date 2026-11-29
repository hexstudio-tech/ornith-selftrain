Here are the complete files for the accessible, client-side validated sign-up form.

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
               aria-describedby="name-error" />
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" />
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" />
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" />
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" tabindex="-1" hidden></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --text: #1a1a1a;      /* near-black text, ~14:1 vs white */
  --bg: #ffffff;
  --card-border: #b3b3b3;
  --input-border: #4d4d4d; /* ~8.5:1 vs white, satisfies non-text contrast */
  --focus: #1565c0;      /* blue focus ring */
  --error: #8b0000;      /* dark red, ~10:1 vs white */
  --success-border: #2e7d32;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--text);
  background-color: var(--bg);
}

main {
  width: 100%;
  max-width: 32rem;
  background-color: #fff;
  padding: 2rem;
  border: 1px solid var(--card-border);
  border-radius: 0.5rem;
}

h1 {
  margin: 0 0 1.5rem;
  font-size: 1.5rem;
  line-height: 1.25;
}

.field {
  margin-bottom: 1.25rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.35rem;
}

input {
  display: block;
  width: 100%;
  padding: 0.6rem 0.7rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background-color: #fff;
  border: 2px solid var(--input-border);
  border-radius: 0.25rem;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0.4rem 0 0;
  min-height: 1.2em;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--error);
}

button {
  display: block;
  width: 100%;
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  font-family: inherit;
  color: #fff;
  background-color: var(--focus);
  border: 2px solid transparent;
  border-radius: 0.25rem;
  cursor: pointer;
}

button:hover {
  background-color: #0d4f96;
}

button:focus {
  outline: 3px solid var(--text);
  outline-offset: 2px;
}

#success {
  margin-top: 1.5rem;
  padding: 1rem;
  font-weight: 600;
  text-align: center;
  color: var(--text);
  background-color: #f0f7f0;
  border: 2px solid var(--success-border);
  border-radius: 0.25rem;
}

#success:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#success[hidden] {
  display: none;
}
```

app.js
```js
document.addEventListener("DOMContentLoaded", function () {
  "use strict";

  var form = document.getElementById("signup");
  var nameInput = document.getElementById("name");
  var emailInput = document.getElementById("email");
  var passwordInput = document.getElementById("password");
  var confirmInput = document.getElementById("confirm");
  var successEl = document.getElementById("success");

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function showError(id, message) {
    var errorEl = document.getElementById(id + "-error");
    var input = document.getElementById(id);
    errorEl.textContent = message;
    input.setAttribute("aria-invalid", "true");
  }

  function clearError(id) {
    var errorEl = document.getElementById(id + "-error");
    var input = document.getElementById(id);
    errorEl.textContent = "";
    input.removeAttribute("aria-invalid");
  }

  function validateName() {
    if (nameInput.value.trim() === "") {
      showError("name", "Please enter your full name.");
      return false;
    }
    clearError("name");
    return true;
  }

  function validateEmail() {
    if (!emailPattern.test(emailInput.value.trim())) {
      showError("email", "Please enter a valid email address.");
      return false;
    }
    clearError("email");
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8 || !/\d/.test(value)) {
      showError("password",
        "Password must be at least 8 characters and include at least one digit.");
      return false;
    }
    clearError("password");
    return true;
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === "" || value !== passwordInput.value) {
      showError("confirm", "Passwords must match.");
      return false;
    }
    clearError("confirm");
    return true;
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    var isNameValid = validateName();
    var isEmailValid = validateEmail();
    var isPasswordValid = validatePassword();
    var isConfirmValid = validateConfirm();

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

    // All fields valid: hide the form and show the success message.
    successEl.textContent = "Welcome, " + nameInput.value.trim() + "!";
    form.hidden = true;
    successEl.removeAttribute("hidden");
    successEl.focus();
  });
});
```

Notes on how the requirements are met:
- All four fields have visible `<label for>` associations and `aria-describedby` pointing to `<p id="<id>-error">` elements (also `role="alert"` so messages are announced on submit).
- `novalidate` disables native validation; all logic is in JS.
- On submit, every field is validated: invalid ones get `aria-invalid="true"` + a non-empty message, valid ones get their error emptied and `aria-invalid` removed.
- If anything is invalid, focus moves only to the first invalid field (in name → email → password → confirm order), and the function returns without showing success.
- `event.preventDefault()` stops any reload/navigation.
- On success, `#success` (initially `hidden`, thus not visible) becomes visible with `Welcome, <name>!` and the form is hidden.
- Colors chosen exceed WCAG AA contrast (text ~14:1, error ~10:1, focus indicators ~5.7:1), with clearly visible focus rings on all interactive controls.