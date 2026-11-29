The test failure reveals the root cause: my CSS rule `#signup { display: flex }` has higher specificity than the UA stylesheet's `hidden { display: none }` rule, so the `hidden` attribute on the form does **not** actually make it invisible (computed `display` stays `flex`). Playwright's visibility check (based on computed layout) therefore still sees the form as visible.

The fix is to hide the form with an inline `display: none`, which always wins. The `#success` element has no conflicting rule, so toggling its `hidden` attribute works fine there.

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
  <main class="container">
    <h1>Create your account</h1>
    <form id="signup" novalidate>
      <div class="field">
        <label for="name">Full name</label>
        <input type="text" id="name" name="name" autocomplete="name"
               aria-describedby="name-error" required>
        <p id="name-error" class="error"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" required>
        <p id="email-error" class="error"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password"
               autocomplete="new-password" aria-describedby="password-error" required>
        <p id="password-error" class="error"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm"
               autocomplete="new-password" aria-describedby="confirm-error" required>
        <p id="confirm-error" class="error"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" class="success" hidden></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --text: #1b1b1b;
  --border: #4d4d4d;
  --error: #b3000b;
  --focus: #0056b3;
  --white: #ffffff;
  --success-border: #2e7d32;
  --success-bg: #f2f7f2;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 40rem;
  padding: 2rem 1.25rem 3rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--text);
  background-color: var(--white);
}

.container {
  width: 100%;
}

h1 {
  font-size: 1.75rem;
  line-height: 1.2;
  margin: 0 0 1.5rem;
}

#signup {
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
}

input {
  font: inherit;
  color: var(--text);
  background-color: var(--white);
  border: 2px solid var(--border);
  border-radius: 0.375rem;
  padding: 0.6rem 0.75rem;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0;
  font-weight: 600;
  color: var(--error);
}

.error:empty {
  display: none;
}

button {
  align-self: flex-start;
  font: inherit;
  font-weight: 600;
  color: var(--white);
  background-color: var(--focus);
  border: 2px solid var(--focus);
  border-radius: 0.375rem;
  padding: 0.7rem 1.1rem;
  cursor: pointer;
}

button:focus {
  outline: 3px solid var(--white);
  outline-offset: 2px;
}

#success {
  margin-top: 1.5rem;
  padding: 1rem 1.1rem;
  background-color: var(--success-bg);
  border: 2px solid var(--success-border);
  border-left-width: 6px;
  border-radius: 0.375rem;
  font-weight: 600;
  color: var(--text);
}
```

app.js
```javascript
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
```