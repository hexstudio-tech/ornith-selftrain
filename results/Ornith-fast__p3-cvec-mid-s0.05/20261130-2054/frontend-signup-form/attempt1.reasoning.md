Let me build the three files according to the requirements.

Let me think through the requirements carefully:

1. `<main>` with `<h1>`, `<form id="signup" novalidate>` with fields:
   - `#name` (label "Full name")
   - `#email` (type email, label "Email")
   - `#password` (type password, label "Password")
   - `#confirm` (type password, label "Confirm password")
   - submit button "Create account"

2. Every field has `<p id="<field id>-error">` referenced by `aria-describedby`.

3. Rules:
   - name: not empty after trimming
   - email: `^[^\s@]+@[^\s@]+\.[^\s@]+$`
   - password: at least 8 chars and at least one digit
   - confirm: equal to password and not empty

4. On submit, validate all fields:
   - invalid: `aria-invalid="true"` and non-empty message
   - valid: no `aria-invalid`, empty error element
   - if invalid, focus FIRST invalid field

5. All valid: hide form, show `<div id="success" role="status">` with "Welcome, <trimmed name>!"

6. No reload/navigation.

7. WCAG 2 A/AA compliant, colour contrast included.

Let me think about color contrast. I need colors with sufficient contrast (at least 4.5:1 for normal text, 3:1 for large text).

Let me pick a color scheme:
- Background: #ffffff (white)
- Text: #1a1a1a (very dark) - contrast against white is very high
- Primary button: #0b5cad (dark blue) with white text
- Error text: #b3261e or similar dark red

Let me compute contrast for button: #0b5cad on white.
Actually let me just use safe dark colors.

For error messages, I'll use a dark red like #b3261e (contrast against white).

Let me check contrast ratio for #b3261e:
RGB: (179, 38, 30)
Relative luminance:
R: 179/255 = 0.702 -> ((0.702+0.055)/1.055)^2.4 = (0.757/1.055)^2.4 = (0.7178)^2.4
Actually let me just use values I'm confident are good.

#b3261e - dark red. This is a common accessible error color.

Let me verify roughly. Actually, #b3261e has a contrast ratio around 5.6:1 against white. Good enough for AA.

Actually, let me double-check with a more careful computation.

For #b3261e:
R = 179, G = 38, B = 30

sRGB to linear:
R: 179/255 = 0.70196
  0.70196 > 0.03928, so ((0.70196+0.055)/1.055)^2.4
  = (0.75696/1.055)^2.4 = (0.71749)^2.4
  ln(0.71749) = -0.33197
  * 2.4 = -0.79673
  e^-0.79673 = 0.4508
G: 38/255 = 0.14902
  0.14902 > 0.03928, so ((0.14902+0.055)/1.055)^2.4
  = (0.20402/1.055)^2.4 = (0.19338)^2.4
  ln(0.19338) = -1.6438
  * 2.4 = -3.9451
  e^-3.9451 = 0.01936
B: 30/255 = 0.11765
  ((0.11765+0.055)/1.055)^2.4 = (0.17265/1.055)^2.4 = (0.16365)^2.4
  ln(0.16365) = -1.8098
  * 2.4 = -4.3435
  e^-4.3435 = 0.01299

L = 0.2126*0.4508 + 0.7152*0.01936 + 0.0722*0.01299
= 0.09574 + 0.01384 + 0.000938
= 0.11052

White L = 1.0
Contrast = (1.0 + 0.05) / (0.11052 + 0.05) = 1.05 / 0.16052 = 6.54

Good, 6.54:1.

For button #0b5cad on white:
R = 11, G = 92, B = 173
R: 11/255 = 0.04314
  > 0.03928, so ((0.04314+0.055)/1.055)^2.4 = (0.09814/1.055)^2.4 = (0.09302)^2.4
  ln(0.09302) = -2.3753
  * 2.4 = -5.7007
  e^-5.7007 = 0.003346
G: 92/255 = 0.36078
  ((0.36078+0.055)/1.055)^2.4 = (0.41578/1.055)^2.4 = (0.39410)^2.4
  ln(0.39410) = -0.9311
  * 2.4 = -2.2346
  e^-2.2346 = 0.1071
B: 173/255 = 0.67843
  ((0.67843+0.055)/1.055)^2.4 = (0.73343/1.055)^2.4 = (0.69520)^2.4
  ln(0.69520) = -0.36363
  * 2.4 = -0.87271
  e^-0.87271 = 0.4179

L = 0.2126*0.003346 + 0.7152*0.1071 + 0.0722*0.4179
= 0.000711 + 0.07660 + 0.03017
= 0.10748

Contrast = (1.0 + 0.05)/(0.10748 + 0.05) = 1.05/0.15748 = 6.67

Good, 6.67:1.

For the input text color #1a1a1a on white - very high contrast.

For placeholder - I should use a color with good contrast too, or at least not too light. Let me use #595959 for placeholder.

Actually, placeholders can be a bit lighter but should still meet 4.5:1 ideally. #595959:
R=89, G=89, B=89
R: 89/255 = 0.34902
  ((0.34902+0.055)/1.055)^2.4 = (0.40402/1.055)^2.4 = (0.38300)^2.4
  ln(0.38300) = -0.95976
  * 2.4 = -2.3034
  e^-2.3034 = 0.0999
Same for G, B.
L = 0.0999
Contrast = 1.05/(0.0999+0.05) = 1.05/0.1499 = 7.0

Good.

Now let me think about the focus indicator. I'll use outline with high contrast, e.g., outline: 3px solid #0b5cad with offset. Focus should have at least 3:1 contrast against adjacent colors.

Let me also add `:focus-visible` styles.

For error styling, I'll add a border color for invalid fields. I'll use a red border #b3261e. But note that the error text is also red, so the error message and border are the same color - that's fine, they're separate elements.

Actually, for accessibility, I should also use an icon or visual indicator. Let me add a small error icon. But to keep it simple, I'll use the red border and red text plus aria attributes.

Let me also add a visually hidden but accessible error summary? The requirements don't strictly require an error summary, but it's good practice. However, the requirements are specific about the error elements. Let me stick to what's required but add good practices.

Actually, let me re-read requirement 4 carefully:

"On submit, validate all fields:
- an invalid field gets aria-invalid="true" and a non-empty message in its error element;
- a valid field has no aria-invalid="true" and an empty error element;
- if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens."

So on submit:
1. Validate all fields, collecting results.
2. For each field, set aria-invalid and error text.
3. If any invalid, focus first invalid.
4. If all valid, hide form, show success.

Let me write the JavaScript.

```javascript
document.addEventListener('DOMContentLoaded', () => {
  const form = document.getElementById('signup');
  const name = document.getElementById('name');
  const email = document.getElementById('email');
  const password = document.getElementById('password');
  const confirm = document.getElementById('confirm');
  const success = document.getElementById('success');

  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  const validators = {
    name: () => {
      const value = name.value.trim();
      if (!value) return 'Please enter your full name.';
      return '';
    },
    email: () => {
      const value = email.value.trim();
      if (!value) return 'Please enter your email address.';
      if (!emailRegex.test(value)) return 'Please enter a valid email address.';
      return '';
    },
    password: () => {
      const value = password.value;
      if (!value) return 'Please enter a password.';
      if (value.length < 8) return 'Password must be at least 8 characters.';
      if (!/\d/.test(value)) return 'Password must contain at least one digit.';
      return '';
    },
    confirm: () => {
      const value = confirm.value;
      if (!value) return 'Please confirm your password.';
      if (value !== password.value) return 'Passwords do not match.';
      return '';
    },
  };

  const fieldOrder = ['name', 'email', 'password', 'confirm'];

  function validateField(field) {
    const message = validators[field]();
    const errorEl = document.getElementById(`${field}-error`);
    const inputEl = document.getElementById(field);
    if (message) {
      inputEl.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
      errorEl.classList.remove('is-hidden');
    } else {
      inputEl.removeAttribute('aria-invalid');
      errorEl.textContent = '';
      errorEl.classList.add('is-hidden');
    }
    return message;
  }

  form.addEventListener('submit', (e) => {
    e.preventDefault();

    const results = {};
    let firstInvalid = null;

    for (const field of fieldOrder) {
      const message = validateField(field);
      results[field] = message;
      if (message && !firstInvalid) {
        firstInvalid = field;
      }
    }

    const hasErrors = fieldOrder.some((f) => results[f]);

    if (hasErrors) {
      if (firstInvalid) {
        document.getElementById(firstInvalid).focus();
      }
      return;
    }

    // All valid
    form.classList.add('is-hidden');
    success.textContent = `Welcome, ${name.value.trim()}!`;
    success.classList.remove('is-hidden');
});
```

Wait, I need to handle the "is-hidden" for success. Initially success should be hidden. I'll use CSS to hide it and remove the class on success.

Let me also think about whether to clear errors as the user types. The requirement says on submit validate all. I could also clear errors on input for better UX, but it's not strictly required. Let me add input handlers that clear the error for a field when it becomes valid. Actually, to keep focus behavior correct, I'll clear individual field errors on input.

Actually, let me add real-time clearing: when a user types in a field, if it's valid, clear its error. If invalid, we could show error too, but the requirement focuses on submit behavior. Let me add live validation that updates as user types, but ensure submit does the full validation.

Hmm, but I need to be careful: on submit, "a valid field has no aria-invalid and an empty error element; an invalid field gets aria-invalid and non-empty message." Live validation on input should be consistent with submit validation.

Let me add input listeners that validate each field individually.

Let me write the full code.

For the HTML:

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
  <main class="page">
    <h1>Create your account</h1>
    <form id="signup" novalidate>
      <div class="field">
        <label for="name">Full name</label>
        <input id="name" type="text" autocomplete="name" required aria-describedby="name-error">
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input id="email" type="email" autocomplete="email" required aria-describedby="email-error">
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input id="password" type="password" autocomplete="new-password" required aria-describedby="password-error">
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input id="confirm" type="password" autocomplete="new-password" required aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" class="success" role="status" aria-live="polite" hidden></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, I used `hidden` attribute on success to hide it initially. That's good. But I also need `.is-hidden` class handling. Let me use the `hidden` attribute approach for success and hide via CSS.

Actually, for the error elements, I'll use a `.is-hidden` class that sets `display: none`. Initially they're empty (no content), so they won't show anyway, but I'll add the class.

Let me reconsider: I'll use the `hidden` attribute for success div, and remove it with `.removeAttribute('hidden')`.

For error fields, I'll toggle `.is-hidden` class.

Let me finalize.

CSS:

```css
:root {
  --color-bg: #ffffff;
  --color-text: #1a1a1a;
  --color-muted: #595959;
  --color-border: #767676;
  --color-error: #b3261e;
  --color-primary: #0b5cad;
  --color-primary-text: #ffffff;
  --color-success-bg: #eef4f9;
  --color-success-border: #0b5cad;
  --color-success-text: #1a1a1a;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--color-bg);
  color: var(--color-text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

.page {
  max-width: 480px;
  margin: 0 auto;
  padding: 2rem 1.25rem 3rem;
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
  font: inherit;
  color: var(--color-text);
  background: #fff;
  border: 2px solid var(--color-border);
  border-radius: 6px;
  padding: 0.7rem 0.75rem;
  width: 100%;
}

input::placeholder {
  color: var(--color-muted);
}

input:focus {
  outline: 3px solid var(--color-primary);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

input[aria-invalid="true"]:focus {
  outline-color: var(--color-error);
}

.error {
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
  min-height: 1.2em;
}

.error.is-hidden {
  display: none;
}

button {
  font: inherit;
  font-weight: 600;
  color: var(--color-primary-text);
  background: var(--color-primary);
  border: 2px solid transparent;
  border-radius: 6px;
  padding: 0.85rem 1rem;
  cursor: pointer;
  width: 100%;
}

button:hover {
  background: #094a8f;
}

button:focus {
  outline: 3px solid var(--color-primary);
  outline-offset: 2px;
}

.success {
  margin-top: 1.5rem;
  padding: 1.25rem;
  background: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 8px;
  color: var(--color-success-text);
  font-size: 1.1rem;
}

.success.is-hidden,
[hidden] {
  display: none;
}
```

Wait, I have both `.success.is-hidden` and `[hidden]`. Since I use the `hidden` attribute for success, I just need `[hidden] { display: none; }`. Let me simplify.

Let me double check contrast for hover button #094a8f on white:
R=9, G=74, B=143
R: 9/255 = 0.03529
  0.03529 < 0.03928? 0.03529 < 0.03928 yes, so use linear: 0.03529/12.92 = 0.002731
G: 74/255 = 0.2902
  ((0.2902+0.055)/1.055)^2.4 = (0.3452/1.055)^2.4 = (0.3272)^2.4
  ln(0.3272) = -1.1170
  *2.4 = -2.6808
  e^-2.6808 = 0.0685
B: 143/255 = 0.5608
  ((0.5608+0.055)/1.055)^2.4 = (0.6158/1.055)^2.4 = (0.5837)^2.4
  ln(0.5837) = -0.5384
  *2.4 = -1.2922
  e^-1.2922 = 0.2746
L = 0.2126*0.002731 + 0.7152*0.0685 + 0.0722*0.2746
= 0.000581 + 0.04899 + 0.01983
= 0.0694
Contrast = 1.05/(0.0694+0.05) = 1.05/0.1194 = 8.8

Good.

Now the focus outline on button - white text on button, outline is #0b5cad. The outline is adjacent to white button background and white page. Contrast of #0b5cad vs white = 6.67, meets 3:1. Good.

For input border #767676 - this is a border, not text, so contrast rules for text don't directly apply, but borders should have 3:1 contrast against adjacent colors. #767676 vs white:
R=118: 118/255 = 0.4627
  ((0.4627+0.055)/1.055)^2.4 = (0.5177/1.055)^2.4 = (0.4907)^2.4
  ln(0.4907) = -0.7120
  *2.4 = -1.7088
  e^-1.7088 = 0.181
L = 0.181
Contrast = 1.05/(0.181+0.05) = 1.05/0.231 = 4.54

Good, meets 3:1 for borders.

Now let me make sure the error text is not covered by input text. Error text color #b3261e on white = 6.54. Good.

Now let me also think about the success background #eef4f9 with border #0b5cad and text #1a1a1a. Text on bg: #1a1a1a on #eef4f9.
#1a1a1a: R=26
26/255 = 0.10196
  ((0.10196+0.055)/1.055)^2.4 = (0.15696/1.055)^2.4 = (0.14878)^2.4
  ln(0.14878) = -1.9050
  *2.4 = -4.572
  e^-4.572 = 0.01035
L = 0.01035
#eef4f9:
R=238: 238/255 = 0.9333
  ((0.9333+0.055)/1.055)^2.4 = (0.9883/1.055)^2.4 = (0.9368)^2.4
  ln(0.9368) = -0.0653
  *2.4 = -0.1567
  e^-0.1567 = 0.8549
G=244: 244/255 = 0.9569
  ((0.9569+0.055)/1.055)^2.4 = (1.0119/1.055)^2.4 = (0.9592)^2.4
  ln(0.9592) = -0.04168
  *2.4 = -0.1000
  e^-0.1000 = 0.9048
B=249: 249/255 = 0.9765
  ((0.9765+0.055)/1.055)^2.4 = (1.0315/1.055)^2.4 = (0.9777)^2.4
  ln(0.9777) = -0.02255
  *2.4 = -0.05412
  e^-0.05412 = 0.9473
L = 0.2126*0.8549 + 0.7152*0.9048 + 0.0722*0.9473
= 0.18175 + 0.64712 + 0.06840
= 0.8973
Contrast = (0.8973+0.05)/(0.01035+0.05) = 0.9473/0.06035 = 15.7

Great.

Now let me finalize all three files.

Let me reconsider the JavaScript to include live validation and clear errors.

Actually, I'll write clean final versions.

One thing: the `role="alert"` on error paragraphs. When content is added, screen readers announce it. Initially empty. Good.

For success, `role="status"` with `aria-live="polite"`.

Let me also add `aria-live` to the form errors container? No, individual error elements with role="alert" is enough.

Let me write final files.

Actually, I realize I should double-check: the requirement says "a valid field has no aria-invalid="true"". I use removeAttribute. Good.

Also "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." - I focus firstInvalid. Good.

Let me also make sure I don't add extra stuff that violates. The success div uses `hidden` attribute initially.

Let me write everything out.

For app.js, let me include the live validation in the DOMContentLoaded.

I'll finalize.