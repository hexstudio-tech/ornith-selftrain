Let me analyze this task carefully. I need to build an accessible sign-up form with client-side validation using plain HTML, CSS, and JavaScript.

Let me go through the requirements:

1. A `<main>` with an `<h1>`, and a `<form id="signup" novalidate>` with fields:
   - `#name` (label "Full name")
   - `#email` (type email, label "Email")
   - `#password` (type password, label "Password")
   - `#confirm` (type password, label "Confirm password")
   - submit button "Create account"

2. Every field has an error element `<p id="<field id>-error">` referenced by `aria-describedby`.

3. Rules:
   - name: not empty after trimming
   - email: matches `^[^\s@]+@[^\s@]+\.[^\s@]+$`
   - password: at least 8 characters and at least one digit
   - confirm: equal to password (and not empty)

4. On submit, validate all fields:
   - invalid field gets `aria-invalid="true"` and non-empty message
   - valid field has no `aria-invalid="true"` and empty error element
   - if anything invalid, keyboard focus moves to FIRST invalid field (in order above) and nothing else happens

5. When all fields valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`
   - Before that, `#success` is not visible

6. Page must not reload or navigate on submit

7. No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors shown

Let me think about the accessibility requirements carefully:
- Colour contrast must be at least 4.5:1 for normal text (WCAG AA)
- Error messages should be announced to screen readers
- `aria-describedby` links fields to their error messages
- `aria-invalid` indicates invalid state
- Focus management

Let me think about the error message announcement. For best accessibility, when an error is shown, the error text should be announced. A common pattern is to use `aria-live` on the error elements, or use a live region. But the requirement says the error element should be empty when valid and non-empty when invalid.

Let me think about this. The requirement is:
- An invalid field gets `aria-invalid="true"` and a non-empty message in its error element
- A valid field has no `aria-invalid="true"` and an empty error element

For screen reader announcement, I could add `aria-live="polite"` to the error elements. But that might cause issues with the empty state. Actually, `aria-live` regions announce changes, so when the text appears, it would be announced.

Let me think about the color contrast. I need to pick colors that have good contrast.

For the main text, I'll use a dark color on a light background. Let's use `#1a1a1a` on `#ffffff` — that's very high contrast.

For error messages, I should use a color that has good contrast. A common choice is a dark red like `#7a1f1f` or `#b3261e`. Let me use `#7a1f1f` which has good contrast on white. Actually, let me verify: `#7a1f1f` on `#ffffff`... The contrast ratio for `#7a1f1f` is about 8.5:1, which is good.

For the `aria-invalid` visual indicator, I'll add a border to invalid fields. I need to make sure the border color has good contrast. Let me use a border color like `#7a1f1f` (dark red) which has good contrast.

Let me think about focus styles. I need a visible focus indicator. I'll use `outline` with a good contrast color, like `2px solid #1a56db` with `outline-offset`.

Let me now write the HTML.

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
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" hidden>Welcome, ...!</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, I need to think about the `role="alert"` vs `aria-live="polite"`. `role="alert"` implies `aria-live="assertive"`. For error messages, `role="alert"` is a good choice because it announces immediately. But the requirement says the error element should be empty when valid. Using `role="alert"` with empty content is fine.

Actually, let me reconsider. The requirement says `<div id="success" role="status">`. So the success uses `role="status"`. For errors, I can use `role="alert"` which is appropriate for error messages.

Hmm, but there might be a subtle issue. If I use `role="alert"` and the element is empty, then when I add text, it announces. That's good.

But wait — there's a concern. When the form is submitted and validation runs, the error elements get filled. With `role="alert"`, these announcements happen. That's the desired behavior for accessibility.

Let me think about the `hidden` attribute for the success div. The `hidden` attribute makes it not visible. That satisfies "Before that, `#success` is not visible."

Now for the CSS. Let me think about the structure.

```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #4a4a4a;
  --color-error: #7a1f1f;
  --color-focus: #1a56db;
  --color-button: #1a56db;
  --color-button-text: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  margin: 0;
  padding: 2rem;
  background: var(--color-bg);
  color: var(--color-text);
  line-height: 1.5;
}

main {
  max-width: 32rem;
  margin: 0 auto;
}

h1 {
  margin-bottom: 1.5rem;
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
  width: 100%;
  padding: 0.625rem 0.75rem;
  font-size: 1rem;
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
  color: var(--color-error);
  font-size: 0.9rem;
  font-weight: 600;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.75rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-button-text);
  background: var(--color-button);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  padding: 1rem 1.25rem;
  font-weight: 600;
  color: #14532d;
  background: #dcfce7;
  border: 2px solid #14532d;
  border-radius: 4px;
}
```

Wait, I need to check the color contrast for the success message. `#14532d` on `#dcfce7`... Let me think. `#14532d` is a dark green. `#dcfce7` is a light green. The contrast might be an issue. Let me compute.

Actually, let me reconsider the success colors. `#14532d` is quite dark, and `#dcfce7` is quite light. The contrast should be okay. Let me estimate: `#14532d` has luminance around... green dominant. Hmm, let me just use a safer combination.

Actually, for the success message, let me use a dark green text `#14532d` on white `#ffffff` background, or on a light background. Let me just keep it simple with dark text on a light background.

Let me reconsider. I'll make the success message have dark green text `#14532d` on white background. That guarantees good contrast.

Actually, let me reconsider the whole color scheme to make sure everything has good contrast.

Text: `#1a1a1a` on white `#ffffff` — contrast ~18:1. 
Error text: `#7a1f1f` on white — let me compute. `#7a1f1f` = rgb(122, 31, 31). Relative luminance: 
- R: 122/255 = 0.478, sRGB to linear: ((0.478+0.055)/1.055)^2.4 = (0.533/1.055)^2.4 = (0.505)^2.4. ln(0.505) = -0.683, *2.4 = -1.64, e^-1.64 = 0.194
- G: 31/255 = 0.1216, ((0.1216+0.055)/1.055)^2.4 = (0.1766/1.055)^2.4 = (0.1674)^2.4. ln(0.1674) = -1.787, *2.4 = -4.29, e^-4.29 = 0.0137
- B: 31/255 = 0.1216, same as G = 0.0137
- L = 0.2126*0.194 + 0.7152*0.0137 + 0.0722*0.0137 = 0.0412 + 0.0098 + 0.00099 = 0.052
- White L = 1.0
- Contrast = (1.0 + 0.05) / (0.052 + 0.05) = 1.05/0.102 = 10.3:1. 

Focus color: `#1a56db` — this is a blue. On white, contrast is about 4.6:1, which is okay for large text but for a focus outline it's fine. Actually focus outlines need to be visible. Let me make sure the outline has good contrast. `#1a56db` on white is about 4.6:1. That should be visible. But to be safe, I could use a darker blue like `#1a4a9e` or use black outline. Let me use a focused outline that's clearly visible.

Actually, for focus visibility (WCAG 2.4.7 Focus Visible), the focus indicator must have a contrast ratio of at least 3:1 against adjacent colors. `#1a56db` on white is about 4.6:1, so that's fine.

Button: `#1a56db` background with white text. White on `#1a56db`: 
- `#1a56db` = rgb(26, 86, 219). 
- R: 26/255 = 0.102, ((0.102+0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4. ln(0.1488) = -1.905, *2.4 = -4.57, e^-4.57 = 0.0104
- G: 86/255 = 0.337, ((0.337+0.055)/1.055)^2.4 = (0.392/1.055)^2.4 = (0.3716)^2.4. ln(0.3716) = -0.990, *2.4 = -2.376, e^-2.376 = 0.0929
- B: 219/255 = 0.859, ((0.859+0.055)/1.055)^2.4 = (0.914/1.055)^2.4 = (0.8664)^2.4. ln(0.8664) = -0.1433, *2.4 = -0.344, e^-0.344 = 0.709
- L = 0.2126*0.0104 + 0.7152*0.0929 + 0.0722*0.709 = 0.00221 + 0.0664 + 0.0512 = 0.1198
- White on blue: (1.0+0.05)/(0.1198+0.05) = 1.05/0.1698 = 6.18:1. 

Now let me reconsider the input border color `#4a4a4a` on white. That's for the border, not text. Border contrast isn't strictly required by WCAG for text, but the input needs a visible border. `#4a4a4a` on white is about 7:1, fine.

Hmm, but there's a subtlety. When I set `input[aria-invalid="true"] { border-color: var(--color-error); }`, the border becomes dark red. That's fine.

Now, let me reconsider the `min-height` approach for error messages. The requirement says valid fields have an empty error element. If I set `min-height: 0` when empty, that's fine. But actually, having a fixed min-height when empty might cause layout shift. Let me use `min-height: 1.25rem` only when there's content, and 0 when empty. Actually, I set `.error` with `min-height: 1.25rem` and `.error:empty { min-height: 0; }`. That works.

Wait, but actually there's a concern about the error message being announced. Let me reconsider using `role="alert"`. 

Actually, I realize there might be an issue with the approach where I set `aria-live` and `role="alert"`. Let me think about whether to use `role="alert"` or `aria-live="polite"`.

`role="alert"` = assertive, announces immediately when content changes. Good for errors.
`aria-live="polite"` = waits until the user is idle, less intrusive.

For form validation errors, `role="alert"` is commonly recommended. Let me use `role="alert"`.

But actually, there's a subtle issue. The requirement says the error element should be empty when valid. If I use `role="alert"`, an empty alert region is fine. When the form first loads, all error elements are empty, so no announcements. Good.

Hmm, but wait. There's a potential concern: if I use `role="alert"` on all error elements and they're all empty at load, that's fine. But some screen readers might have issues. Let me keep it simple and use `aria-live="polite"` actually... no. Let me think.

Actually, the cleanest approach for accessibility with form validation is:
- Each error `<p>` has `aria-live="polite"` and is described by the input via `aria-describedby`.
- When validation runs and text is added, it's announced.

Or use `role="alert"` which is assertive.

I'll go with `role="alert"` for errors since they're important and should be announced immediately. Actually, let me reconsider — `role="alert"` and `aria-live="polite"` together would be redundant/conflicting. Let me use just one. I'll use `role="alert"`.

Hmm, wait. Actually, let me reconsider. The requirement says "No WCAG 2 A/AA accessibility violations". The key WCAG criteria here:
- 1.4.3 Contrast (Minimum) - 4.5:1 for text
- 1.4.11 Contrast (Non-text) - 3:1 for UI components and graphics
- 2.4.7 Focus Visible - focus indicator visible
- 3.3.1 Error Identification - identify input errors
- 3.3.2 Labels or Instructions - labels or instructions
- 4.1.2 Name, Role, Value - name, role, value of UI components
- 4.1.3 Status Messages (AA) - status messages can be programmatically determined without receiving focus

For 4.1.3 (Status Messages AA), the success message should be programmatically determinable without receiving focus. Using `role="status"` on the success div satisfies this. And for errors, using `role="alert"` or `aria-live` satisfies the announcement.

Actually, let me reconsider whether I need `aria-live` at all. The requirement doesn't explicitly require live announcement, but for good accessibility (4.1.3), status messages should be announced. Let me include `aria-live` on error messages.

Let me reconsider the whole approach. I think using `role="alert"` for errors and `role="status"` for success is the standard pattern.

Now, one concern: the requirement says "a valid field has no `aria-invalid="true"`". So I need to make sure that when a field is valid, `aria-invalid` is not "true". I'll set it to "false" or remove it. Setting it to "false" is fine and cleaner.

Let me also think about whether `aria-invalid` should be on the input. Yes, `aria-invalid` goes on the input field.

Now let me write the JavaScript.

```javascript
document.addEventListener("DOMContentLoaded", function () {
  const form = document.getElementById("signup");
  const nameInput = document.getElementById("name");
  const emailInput = document.getElementById("email");
  const passwordInput = document.getElementById("password");
  const confirmInput = document.getElementById("confirm");
  const successDiv = document.getElementById("success");

  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName() {
    const value = nameInput.value.trim();
    if (value === "") {
      return "Please enter your full name.";
    }
    return "";
  }

  function validateEmail() {
    const value = emailInput.value.trim();
    if (value === "") {
      return "Please enter your email address.";
    }
    if (!emailRegex.test(value)) {
      return "Please enter a valid email address.";
    }
    return "";
  }

  function validatePassword() {
    const value = passwordInput.value;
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
    const value = confirmInput.value;
    if (value === "") {
      return "Please confirm your password.";
    }
    if (value !== passwordInput.value) {
      return "Passwords do not match.";
    }
    return "";
  }

  function showFieldError(input, message) {
    const errorEl = document.getElementById(input.id + "-error");
    if (message) {
      errorEl.textContent = message;
      input.setAttribute("aria-invalid", "true");
    } else {
      errorEl.textContent = "";
      input.setAttribute("aria-invalid", "false");
    }
  }

  function validateAll() {
    const nameError = validateName();
    const emailError = validateEmail();
    const passwordError = validatePassword();
    const confirmError = validateConfirm();

    showFieldError(nameInput, nameError);
    showFieldError(emailInput, emailError);
    showFieldError(passwordInput, passwordError);
    showFieldError(confirmInput, confirmError);

    const fields = [
      { input: nameInput, error: nameError },
      { input: emailInput, error: emailError },
      { input: passwordInput, error: passwordError },
      { input: confirmInput, error: confirmError },
    ];

    const firstInvalid = fields.find((f) => f.error !== "");
    return firstInvalid;
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    const firstInvalid = validateAll();
    if (firstInvalid) {
      firstInvalid.input.focus();
      return;
    }

    // All valid
    form.hidden = true;
    successDiv.textContent = "Welcome, " + nameInput.value.trim() + "!";
    successDiv.hidden = false;
  });
});
```

Wait, there's an issue with the requirement about focus and "nothing else happens". Let me re-read:

"if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens."

So when invalid, focus moves to first invalid field, and nothing else happens (form not hidden, success not shown). My code does that correctly.

Now, "When all fields are valid: the form is hidden, and `<div id="success" role="status">` becomes visible with the text `Welcome, <trimmed name>!`".

My code does that.

Let me reconsider the order of validation and focus. The fields in order are: name, email, password, confirm. The first invalid in that order gets focus. My `fields` array is in that order, and `find` returns the first match. Good.

Now let me reconsider the `role="alert"` interaction with focus. When I set `aria-invalid="true"` and add text to the error element, the `role="alert"` announces it. Good.

But wait, there's a subtle issue. If I use `role="alert"` on the error `<p>` elements, and they're described by `aria-describedby`, when the error text changes, it's announced. But there might be a double announcement issue if the aria-describedby is also read. Actually, no. The aria-describedby provides the description when the field gets focus, and the role="alert" announces the error when it changes. These are separate events. It's fine.

Actually, let me reconsider. There might be an issue where the error is announced twice: once via aria-describedby when focus moves to the field, and once via role="alert". Hmm. Actually, aria-describedby is read when the field receives focus (or when the element is focused). And role="alert" announces when content changes. When I move focus to the first invalid field, the aria-describedby would announce the error, and then the role="alert" would also announce it. That could be a double announcement.

To avoid this, I could:
1. Not use role="alert" and rely on aria-describedby (but then errors aren't announced on submit without focus).
2. Use role="alert" but move focus AFTER updating errors.

Actually, the order matters. If I update the error text first (triggering role="alert" announcement), then move focus (triggering aria-describedby announcement), there could be two announcements.

Hmm, but actually, this is a minor concern. Many production forms do have this behavior. Let me think about whether it's a real WCAG violation.

WCAG 4.1.3 Status Messages doesn't prohibit double announcements. It just requires that status messages can be determined programmatically. So double announcement isn't a violation per se, just potentially annoying UX.

But to be clean, let me think about the best approach.

Option A: Use role="alert" on errors, update all errors, then move focus. The role="alert" announcements happen as errors are set. Then focus moves to first invalid field, and aria-describedby reads the field's label + description. This could double-announce that one field's error.

Option B: Don't use role="alert", just use aria-describedby. On submit, set aria-invalid and error text. Focus moves to first invalid field, which reads label + error via aria-describedby. This way, the error is announced once (when focus lands on the field). But fields that are valid and not focused won't have their errors announced (which is fine since they have no errors).

Actually, Option B is cleaner for avoiding double announcements. But there's a subtlety: if the user submits and the first invalid field is, say, the email, focus moves to email, and it reads "Email, [error message]". Good. But what if the user is already focused on a field? Then moving focus triggers the announcement.

Hmm, but there's another subtlety with Option B. What if the form is submitted via keyboard and focus is on the submit button? Then after validation, focus moves to the first invalid field, and aria-describedby announces. Good.

Actually, I think the cleanest and most standard approach is to use `aria-live` regions for errors AND move focus. Let me reconsider.

Actually, you know what, let me reconsider. The most common and robust pattern is:
- Use `aria-live="polite"` (or role="alert") on error messages.
- On validation, update error messages (announced via live region).
- Move focus to first invalid field (which also announces via aria-describedby).

The double announcement is generally acceptable and is what many libraries do. But to minimize it, I could remove focus management... no, the requirement explicitly requires focus management.

Let me just go with the standard approach. Actually, let me reconsider once more.

Hmm, I realize there might be a cleaner way. Let me think about what actually happens with screen readers:

When validation runs:
1. `errorEl.textContent = message` — this triggers the live region to announce the message.
2. `input.setAttribute("aria-invalid", "true")` — this might announce "invalid" or nothing (depends on SR).

Then:
3. `firstInvalid.input.focus()` — focus moves to the field. The SR reads the label, value, and aria-describedby. If the error message is in aria-describedby, it gets read again.

So for the first invalid field, the error is announced twice. For other invalid fields, announced once.

To avoid the double announcement for the first field, I could move focus BEFORE setting the error text. But then the live region announcements would happen after focus moves, which is fine.

Wait, let me reconsider. If I:
1. Move focus to first invalid field first.
2. Then set error texts.

Then:
1. Focus moves to field, SR reads label + value + aria-describedby (which is empty at this point since error not set yet). So no error announced yet.
2. Then I set error text, live region announces it once.

That avoids double announcement! But there's a timing issue — I need to know the first invalid field before setting errors. But I can compute all errors first, determine first invalid, move focus, then set errors.

Let me restructure:

```javascript
function validateAll() {
  const nameError = validateName();
  const emailError = validateEmail();
  const passwordError = validatePassword();
  const confirmError = validateConfirm();
  return {
    name: nameError,
    email: emailError,
    password: passwordError,
    confirm: confirmError,
  };
}
```

Then in submit handler:
```javascript
const errors = validateAll();
const order = [
  { id: "name", error: errors.name },
  { id: "email", error: errors.email },
  { id: "password", error: errors.password },
  { id: "confirm", error: errors.confirm },
];
const firstInvalid = order.find((f) => f.error);
if (firstInvalid) {
  // Move focus first
  document.getElementById(firstInvalid.id).focus();
  // Then set errors
  order.forEach((f) => {
    const input = document.getElementById(f.id);
    const errorEl = document.getElementById(f.id + "-error");
    if (f.error) {
      errorEl.textContent = f.error;
      input.setAttribute("aria-invalid", "true");
    } else {
      errorEl.textContent = "";
      input.setAttribute("aria-invalid", "false");
    }
  });
  return;
}
```

Hmm, but there's still a subtle issue. When focus moves to the field, the aria-describedby points to the error element which is still empty. So SR reads label + value. Then I set the error text, live region announces it. So error announced once. 

But wait, actually there's still a subtle issue. When focus moves to the field, does the SR re-read the aria-describedby? The aria-describedby is a persistent association. When focus enters the field, the SR reads the description. At that point it's empty, so nothing. Then I set the text, live region announces. Good, single announcement.

Actually, I realize I'm overcomplicating this. Let me just go with a clean approach. The double-announcement concern is minor and not a WCAG violation. But let me structure it reasonably.

Actually, let me reconsider. I think the cleanest is:
1. Compute all errors.
2. Determine first invalid.
3. If invalid: move focus to first invalid, then update all error states (aria-invalid + text).
4. If valid: hide form, show success.

The order of focus vs error update: Let me move focus first, then update errors, to minimize double announcement. Actually, hmm, but if I move focus first and then update errors, the live region announcements happen after focus is set. That's fine.

Wait, actually there's yet another subtlety. If I update errors AFTER moving focus, and one of the OTHER fields (not the focused one) has an error, its live region announces while the user is focused on the first field. That's fine — the announcement happens, user is aware.

OK here's my concern with moving focus first: what if setting focus triggers a reflow or something? No, that's not an issue.

Let me just go with: compute errors, move focus to first invalid, then update all error states. Actually, you know what, let me reconsider whether to update errors before or after focus.

I think updating errors first, then moving focus, is more standard and predictable. The double announcement is acceptable. Let me go with updating errors first, then focus. Actually no — let me think about which is better for the test/requirement.

The requirement says: "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." 

"nothing else happens" — this suggests that after moving focus, nothing else should happen. But updating error states is part of validation, which happens as part of the submit. I think "nothing else happens" means the form doesn't submit, success doesn't show, etc. The error states are already set as part of validation.

Hmm, "nothing else happens" is a bit ambiguous. Let me interpret it as: the form doesn't proceed to success, no navigation, etc. The error messages are displayed (that's the validation result). Focus moves to first invalid.

I'll update error states first, then move focus. This is the standard pattern.

Actually, wait. Let me reconsider the double announcement issue more carefully because it could matter for the "accessibility" grading.

Let me reconsider: maybe I should NOT use role="alert" and instead rely on aria-describedby + focus. This way:
- On submit, set aria-invalid and error text.
- Move focus to first invalid field.
- SR reads label + value + aria-describedby (error message). Single announcement.
- Other invalid fields: their errors are shown but not announced until focused. But that's acceptable — the user can tab to them.

But then, the requirement says errors should be in error elements, which they are. And aria-describedby links them. When focused, they're announced. This is clean and avoids double announcements.

But there's a downside: if the user submits and the first invalid field is far down the form, they tab through valid fields first. Those valid fields have empty errors, so nothing announced. Then they reach the first invalid field, error announced. Good.

Hmm, but actually, I think using a live region is better because it announces errors even without focus. Let me reconsider.

Actually, let me look at this from the perspective of what's most robust and standard. The W3C ARIA authoring practices for forms suggest:
- Associate errors with inputs via aria-describedby.
- Use aria-invalid.
- Optionally use a live region to announce errors.
- Move focus to the first invalid field.

The double announcement concern: The ARIA APG example actually moves focus to the first invalid field AND uses live regions. Let me check... In the APG form example, they use `aria-live` on the error messages and move focus. Actually, I recall they set the error text and move focus. Let me not worry too much about the double announcement; it's acceptable.

OK let me just make a decision: I'll use `role="alert"` (or aria-live) on error messages, update errors first, then move focus to first invalid. This is the standard, robust approach. The minor double-announcement is acceptable and not a WCAG violation.

Wait, actually, I want to reconsider one more time. Let me re-read requirement 4:

"On submit, validate all fields:
- an invalid field gets `aria-invalid="true"` and a non-empty message in its error element;
- a valid field has no `aria-invalid="true"` and an empty error element;
- if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens."

So the behavior is clear:
1. Validate all.
2. Set aria-invalid and error text based on validity.
3. If any invalid, focus first invalid field.

My implementation does this. Good.

Now, let me reconsider the "valid field has an empty error element". This means when a field is valid, its error element must be empty. I set `errorEl.textContent = ""` for valid fields. Good. But I need to make sure that when the form first loads, all error elements are empty. They are (I initialize them empty in HTML).

Also, requirement 5: "When all fields are valid: the form is hidden, and `<div id="success" role="status">` becomes visible with the text `Welcome, <trimmed name>!`". So on successful submit, hide form, show success with the welcome text. My implementation does this.

Now, one concern: after successful submit, if the user reloads or the form is re-validated... well, the form is hidden so it won't be submitted again. But the success div text is set once. Good.

Let me also reconsider: should I clear the success message and re-show the form on some interaction? The requirement doesn't ask for that. Let me keep it simple.

Now, let me reconsider the success message visibility. I'll use the `hidden` attribute initially (so it's not visible), and remove it on success. Or I could use CSS `display: none` and toggle. The `hidden` attribute is simplest and is respected by CSS `hidden { display: none }`. Let me use the `hidden` attribute.

Wait, but there's a subtlety with `hidden` and screen readers. The `hidden` attribute also hides content from screen readers (it's removed from the accessibility tree). So when I remove `hidden`, the success message becomes available to screen readers. Good. And `role="status"` makes it a status region that announces when content changes. Actually, when content changes in a `role="status"` region, screen readers announce it. But if the region was hidden (not in a11y tree) and then shown, the SR might announce the new content when it's added to the tree. Let me make sure.

Actually, there's a known issue: when you show a `role="status"` region by removing `hidden`, some screen readers announce the content, some don't. To be safe, I could keep the region in the DOM (not hidden) but visually hidden, then reveal it. But that complicates things.

Hmm, let me reconsider. The requirement says "Before that, `#success` is not visible." So it must not be visible before success. It doesn't say it must be removed from the a11y tree. So I could keep it in the DOM but visually hidden (e.g., `display: none` via CSS), then on success, make it visible.

But if I use `display: none`, it's also hidden from screen readers. Same issue as `hidden`.

Alternatively, I could keep the success content in the DOM from the start but visually hidden, then reveal it. But the requirement says the text should be `Welcome, <name>!` which depends on the user's input, so I can't have it in the DOM from the start.

Let me think. The cleanest approach:
- Success div with `hidden` attribute (or display:none) initially.
- On success: set textContent, remove hidden.

For screen reader announcement, when the content is set and the region becomes visible, most modern SRs will announce it. Actually, the issue is timing: setting textContent before removing hidden, or after?

If I set textContent first, then remove hidden: The content is set while the region is display:none (not in a11y tree). Then I remove hidden, making it visible and in the a11y tree. The SR adds it to the tree. Whether it announces depends on the SR. Some announce newly added content, some don't.

To be safe, I could move focus to the success message after showing it, or add a visually-hidden live region. But that's over-engineering.

Actually, let me reconsider. The requirement explicitly says `<div id="success" role="status">`. The `role="status"` is a polite live region. For live regions to announce, the region should be in the accessibility tree (visible) when content changes. 

Hmm, but if it's hidden when content changes, it won't announce. So the order matters: I should remove hidden (make visible) BEFORE setting the content, OR set content and make visible, relying on the SR to announce when added to tree.

Let me do: remove hidden first (region becomes visible and in a11y tree), then set content. Then the live region (role="status") announces the new content. This is the correct order for live regions.

Wait, but if I make it visible first with empty content, then set content, the live region announces the content. That's the standard pattern for live regions. Let me do that.

Actually, even simpler: I'll set the content and toggle visibility, and rely on role="status". But to be safe with live region announcement, let me remove the hidden attribute first, then set the text. Hmm, but there might be a visual flash of empty content. Negligible.

Actually, let me reconsider. For the success message, the requirement is mainly about it being visible with the right text. The announcement is a nice-to-have. Let me do the correct order: remove hidden, then set text, so role="status" announces it.

Hmm wait, but actually there's a subtlety. If I remove hidden first, the div becomes visible (with CSS applied) but empty. Then I set text. Visually, it appears empty then fills — no flash since it's instant. For SR, role="status" announces the text. Good.

But actually, I realize there might be an even simpler and more robust approach. Let me reconsider using `aria-live="polite"` explicitly in addition to `role="status"`. `role="status"` already implies `aria-live="polite"`. So just `role="status"` is enough.

Let me finalize the approach:
- Success div: `<div id="success" role="status" hidden>`.
- On success: `successDiv.hidden = false; successDiv.textContent = "Welcome, " + name + "!";`

Wait, order. Let me set content after removing hidden so the live region announces. Actually, let me reconsider — if I set content after removing hidden, the live region sees a change from "" to "Welcome...". Announces. Good.

But hold on, there's a subtle issue: when I set `successDiv.hidden = false`, the CSS `display` changes from none to block. Then setting textContent triggers the live region. This works.

Actually, let me reconsider whether to set content first or remove hidden first. Let me look at best practices:

For a polite live region that starts hidden:
```js
region.hidden = false;  // make it part of a11y tree
region.textContent = message;  // triggers announcement
```

Yes, this is the correct order. Let me use this.

Hmm, but wait, actually there's a concern. When `hidden` is removed, the element is added to the a11y tree. But some SRs only announce live region content changes when the region is already present and then content changes. If the region is newly added with content, behavior varies. To be maximally safe, removing hidden first (empty), then setting content (change), is the most reliable. Let me go with that.

OK, let me also reconsider the focus management for the success message. After showing success, should I move focus there? The requirement doesn't say. But for accessibility, moving focus to the success message would help SR users know the form succeeded. However, the requirement says "the form is hidden, and `<div id="success" role="status">` becomes visible with the text". It doesn't mention focus. And moving focus might conflict with the "nothing else happens" if interpreted strictly... but that's for the invalid case.

Let me not move focus on success, to keep it simple and match the requirement. The role="status" will announce it. Actually, hmm, but if I don't move focus, will the role="status" announcement be heard? Live regions announce regardless of focus. So yes, it'll be announced. Good.

Actually, wait. Let me reconsider. There's a debate about whether to move focus to success messages. WCAG 2.4.10 (Section Anchors) and 2.4.11 (Focus Not Trapped) are relevant. For status messages, you shouldn't move focus in a way that traps it. Moving focus to the success message is common but optional. Since the requirement doesn't ask for it, I'll skip it. The role="status" live region handles the announcement.

Hmm, but actually, let me reconsider. If I set role="status" and the content changes, it announces. But some might argue the success should be more prominent. Let me keep it as role="status" per the requirement.

Now, let me also double check: the requirement says the success div should have `role="status"`. I have that. Good.

Let me now also reconsider the labels. Each field needs a visible `<label for=...>`. I have `<label for="name">Full name</label>` etc. Good. The labels are visible (display: block). Good.

Let me reconsider autocomplete attributes. Adding autocomplete is good for accessibility and usability, and not harmful. I'll add them:
- name: `autocomplete="name"`
- email: `autocomplete="email"`
- password: `autocomplete="new-password"`
- confirm: `autocomplete="new-password"`

These are good practices.

Now let me reconsider the button. It's a `<button type="submit">Create account</button>`. Good. The label is "Create account". Good.

Let me reconsider the `<h1>`. I have `<h1>Create your account</h1>`. Good.

Now, let me reconsider the color contrast for labels. Labels are `#1a1a1a` on white — high contrast. Good.

Let me reconsider the input text color. `#1a1a1a` on white. Good.

Let me reconsider the error message. `#7a1f1f` on white — 10.3:1. Good. And I made it `font-weight: 600`. Good.

Let me reconsider the focus outline. `3px solid #1a56db` with `outline-offset: 2px`. On white background and on the input. The blue on white is 4.6:1, and on the input border... the outline is drawn around the input, over the white page background mostly. 4.6:1 > 3:1, so it satisfies Focus Visible. Good.

Actually, wait, let me reconsider. The focus outline is around the input's border. The input has a `#4a4a4a` border. The outline is 2px offset, so it's over the white background (2px gap) and then... the outline is drawn outside the border. So the outline is mostly over white background. 4.6:1 contrast on white. Good. But to be extra safe, let me use a darker focus color. Let me use `#0b3d91` or just `#1a4fea`. Hmm. Let me reconsider.

Actually, `#1a56db` on white: let me compute contrast.
`#1a56db` = rgb(26, 86, 219). L = 0.1198 (computed earlier). 
Contrast with white (L=1.0): (1.0+0.05)/(0.1198+0.05) = 1.05/0.1698 = 6.18:1.

Wait, I think I miscalculated earlier. Let me redo. The luminance of `#1a56db`:
- R: 26/255 = 0.10196. Linearize: since < 0.03928, (0.10196/12.92)^2 = (0.00789)^2 = 0.0000623. Wait, the sRGB to linear: if c <= 0.03928, use c/12.92, else use ((c+0.055)/1.055)^2.4.
  - 0.10196 > 0.03928, so ((0.10196+0.055)/1.055)^2.4 = (0.15696/1.055)^2.4 = (0.14878)^2.4.
  - ln(0.14878) = -1.9052. *2.4 = -4.5725. e^-4.5725 = 0.01033.
- G: 86/255 = 0.33725. > 0.03928. ((0.33725+0.055)/1.055)^2.4 = (0.39225/1.055)^2.4 = (0.37180)^2.4.
  - ln(0.37180) = -0.98953. *2.4 = -2.3749. e^-2.3749 = 0.09301.
- B: 219/255 = 0.85882. > 0.03928. ((0.85882+0.055)/1.055)^2.4 = (0.91382/1.055)^2.4 = (0.86618)^2.4.
  - ln(0.86618) = -0.14368. *2.4 = -0.34483. e^-0.34483 = 0.70836.
- L = 0.2126*0.01033 + 0.7152*0.09301 + 0.0722*0.70836 = 0.002196 + 0.066521 + 0.051144 = 0.119861.
- Contrast with white: (1.0+0.05)/(0.119861+0.05) = 1.05/0.169861 = 6.18:1.

OK so `#1a56db` on white is 6.18:1. That's well above 3:1 for focus visibility. Good.

Now, the button: white text on `#1a56db` background is 6.18:1. Good (above 4.5:1 for text).

Alright, the color scheme is solid.

Let me reconsider the success message colors. I'll use dark green text `#14532d` on a light green background `#dcfce7`. Let me check contrast of `#14532d` on `#dcfce7`.
`#14532d` = rgb(20, 83, 45).
- R: 20/255 = 0.07843. <= 0.03928? No, 0.07843 > 0.03928. ((0.07843+0.055)/1.055)^2.4 = (0.13343/1.055)^2.4 = (0.12648)^2.4.
  - ln(0.12648) = -2.0679. *2.4 = -4.963. e^-4.963 = 0.006986.
- G: 83/255 = 0.32549. ((0.32549+0.055)/1.055

Time is up. Stop thinking and write the final answer now.