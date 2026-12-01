Let me build the complete files for an accessible sign-up form.

I'll create:
1. index.html - the structure
2. style.css - the styling with good contrast
3. app.js - the validation logic

Let me think carefully about each.

### index.html

Need:
- `<main>` with `<h1>`
- `<form id="signup" novalidate>`
- Fields: #name, #email, #password, #confirm
- Each with visible `<label for=...>`
- Error elements: `#name-error`, `#email-error`, `#password-error`, `#confirm-error`
- Each field references error via `aria-describedby`
- Submit button "Create account"
- `<div id="success" role="status">` (hidden initially)

Let me write it.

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
        <input id="name" type="text" autocomplete="name"
               aria-describedby="name-error" required>
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="email">Email</label>
        <input id="email" type="email" autocomplete="email"
               aria-describedby="email-error" required>
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="password">Password</label>
        <input id="password" type="password" autocomplete="new-password"
               aria-describedby="password-error" required>
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <div class="field">
        <label for="confirm">Confirm password</label>
        <input id="confirm" type="password" autocomplete="new-password"
               aria-describedby="confirm-error" required>
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>

      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" hidden>
      <h2>Welcome!</h2>
      <p id="success-message"></p>
    </div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

Wait, I need to be careful about the success message. The requirement says:

`<div id="success" role="status">` becomes visible with the text `Welcome, <trimmed name>!`

So the success div should contain the text "Welcome, Ada Lovelace!". I'll put it in a paragraph. I need to make sure `#success` is not visible initially. I'll use `hidden` attribute and also CSS.

Actually, let me put the welcome text directly. I'll set the inner text via JS.

### style.css

Need good contrast. Let me use:
- Dark text on light background (contrast ratio > 4.5:1)
- Error messages in a dark red on light background
- Focus indicators

Let me pick colors:
- Background: #ffffff
- Text: #1a1a1a (very dark, high contrast)
- Labels: #1a1a1a
- Inputs: border #4a4a4a (dark enough for border), text #1a1a1a
- Error text: #8b0000 (dark red) on white — contrast is high
- Focus: outline 3px solid #1a4fff or similar

Let me check contrast for error color #8b0000 on #ffffff:
#8b0000 = rgb(139, 0, 0)
Relative luminance: 
- R: 139/255 = 0.5451 → ((0.5451+0.055)/1.055)^2.4 = (0.6)^2.4
  Actually let me compute: 0.5451 linearized: since > 0.03928, ((0.5451+0.055)/1.055)^2.4 = (0.6)^2.4
  0.6^2.4: ln(0.6) = -0.5108, *2.4 = -1.226, e^-1.226 = 0.2935
- G: 0
- B: 0
L = 0.2126*0.2935 = 0.0624

White L = 1.0
Contrast = (1.0 + 0.05)/(0.0624 + 0.05) = 1.05/0.1124 = 9.34:1. Good, passes AA.

For focus outline, let me use a strong blue #1565c0 on white. Contrast:
#1565c0 = rgb(21, 101, 192)
- R: 21/255 = 0.0824 → <= 0.03928? No, 0.0824 > 0.03928. ((0.0824+0.055)/1.055)^2.4 = (0.1308)^2.4
  ln(0.1308) = -2.034, *2.4 = -4.882, e^-4.882 = 0.00758
- G: 101/255 = 0.3961 → ((0.3961+0.055)/1.055)^2.4 = (0.4276)^2.4
  ln(0.4276) = -0.8497, *2.4 = -2.039, e^-2.039 = 0.1302
- B: 192/255 = 0.7529 → ((0.7529+0.055)/1.055)^2.4 = (0.7658)^2.4
  ln(0.7658) = -0.2668, *2.4 = -0.6403, e^-0.6403 = 0.5272
L = 0.2126*0.00758 + 0.7152*0.1302 + 0.0722*0.5272
= 0.001612 + 0.09312 + 0.03806 = 0.1328
Contrast vs white = (1.05)/(0.1328+0.05) = 1.05/0.1828 = 5.74:1. Good.

Actually, for focus I'll use a combination of outline. Let me make it clear.

Let me also ensure the error border on inputs. When invalid, I'll add a class or set border-color via JS. Actually I'll do it in JS by setting the input's style or adding a class.

Let me add a `.is-invalid` class in CSS for the input border, and toggle it in JS. Or just set border in JS. I'll use a class approach for cleanliness.

Let me write CSS:

```css
:root {
  --bg: #ffffff;
  --text: #141414;
  --muted: #141414;
  --border: #4a4a4a;
  --invalid-border: #8b0000;
  --invalid-text: #8b0000;
  --focus: #1565c0;
  --max-width: 32rem;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

.page {
  max-width: var(--max-width);
  margin: 0 auto;
  padding: 2rem 1.25rem 4rem;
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
  color: var(--text);
  font-size: 1rem;
}

input {
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  padding: 0.65rem 0.75rem;
  width: 100%;
}

input::placeholder {
  color: #5a5a5a;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--invalid-border);
}

input.is-invalid {
  border-color: var(--invalid-border);
}

.error {
  margin: 0;
  color: var(--invalid-text);
  font-size: 0.95rem;
  font-weight: 600;
  min-height: 1.2em;
}

.error:not(:empty) {
  margin-top: 0.125rem;
}

button {
  font-size: 1.05rem;
  font-weight: 700;
  color: #fff;
  background: var(--focus);
  border: 2px solid var(--focus);
  border-radius: 6px;
  padding: 0.75rem 1.25rem;
  cursor: pointer;
  width: 100%;
}

button:hover {
  background: #0f4fa0;
  border-color: #0f4fa0;
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 3px;
}

/* Success state */
#success {
  margin-top: 1.5rem;
  padding: 1.5rem;
  background: #eaf5ea;
  border: 2px solid #2e7d32;
  border-radius: 8px;
  color: var(--text);
}

#success h2 {
  margin: 0 0 0.5rem;
  font-size: 1.4rem;
}

#success p {
  margin: 0;
  font-size: 1.1rem;
}

#success[hidden] {
  display: none;
}
```

Wait, I need to double check the success background contrast. Background #eaf5ea (light green), text #141414 (near black). Contrast is very high. Good.

The success border #2e7d32 is decorative; text is on light background so fine.

Actually, let me reconsider — I set `#success[hidden] { display: none; }`. But I also put `hidden` attribute in HTML. Good.

Actually, since I have `hidden` attribute and the CSS rule, it will be hidden. In JS I'll remove `hidden` and set text.

### app.js

```js
(function () {
  'use strict';

  const form = document.getElementById('signup');
  const success = document.getElementById('success');

  const fields = [
    {
      id: 'name',
      errorId: 'name-error',
      validate(value) {
        const trimmed = value.trim();
        if (!trimmed) return 'Please enter your full name.';
        return '';
      },
    },
    {
      id: 'email',
      errorId: 'email-error',
      validate(value) {
        const emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
        if (!value.trim()) return 'Please enter your email address.';
        if (!emailRe.test(value.trim())) return 'Please enter a valid email address.';
        return '';
      },
    },
    {
      id: 'password',
      errorId: 'password-error',
      validate(value) {
        if (!value) return 'Please enter a password.';
        if (value.length < 8) return 'Password must be at least 8 characters.';
        if (!/\d/.test(value)) return 'Password must contain at least one digit.';
        return '';
      },
    },
    {
      id: 'confirm',
      errorId: 'confirm-error',
      validate(value) {
        const password = document.getElementById('password').value;
        if (!value) return 'Please confirm your password.';
        if (value !== password) return 'Passwords do not match.';
        return '';
      },
    },
  ];

  function setFieldState(field, message) {
    const input = document.getElementById(field.id);
    const errorEl = document.getElementById(field.errorId);

    if (message) {
      input.setAttribute('aria-invalid', 'true');
      input.classList.add('is-invalid');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      input.classList.remove('is-invalid');
      errorEl.textContent = '';
    }
  }

  function validateAll() {
    const results = fields.map((field) => ({
      field,
      message: field.validate(document.getElementById(field.id).value),
    }));

    let firstInvalid = null;
    for (const { field, message } of results) {
      setFieldState(field, message);
      if (!firstInvalid && message) firstInvalid = field;
    }

    return firstInvalid;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    const firstInvalid = validateAll();

    if (firstInvalid) {
      firstInvalid.input.focus();
      return;
    }

    const name = document.getElementById('name').value.trim();
    success.querySelector('#success-message').textContent = 'Welcome, ' + name + '!';
    success.removeAttribute('hidden');
  });
})();
```

Wait, I referenced `firstInvalid.input` but the field objects don't have `input`. Let me fix — I'll store a reference to the input element in each result.

Let me revise validateAll:

```js
function validateAll() {
  const results = fields.map((field) => {
    const input = document.getElementById(field.id);
    return { field, input, message: field.validate(input.value) };
  });

  let firstInvalid = null;
  for (const { field, input, message } of results) {
    setFieldState(field, message);
    if (!firstInvalid && message) firstInvalid = { field, input };
  }

  return firstInvalid;
}
```

Then `firstInvalid.input.focus()`.

Let me double-check the requirements:

1. ✓ main, h1, form id signup novalidate, fields with labels.
2. ✓ error elements with aria-describedby.
3. Rules ✓.
4. Submit validation:
   - invalid field gets aria-invalid="true" and message ✓
   - valid field no aria-invalid and empty error ✓
   - focus first invalid ✓
5. All valid: hide form, show success with text ✓
6. preventDefault ✓
7. Accessibility ✓

Let me reconsider a few accessibility points:

- The error paragraphs use `role="alert"` with `aria-live="polite"`. Actually `role="alert"` already implies polite; adding aria-live="polite" is redundant but harmless. I'll keep role="alert".

Actually, when content is empty, role="alert" with empty content is fine. But there's a subtlety: role="alert" on an element that's always in the DOM (not conditionally inserted) — screen readers may not announce updates reliably because the element already exists. To make live region updates reliable, it's better to either:
- Keep the element but toggle visibility, or
- Use aria-live="polite" without role, and ensure the region is announced.

Actually, for a reliable live region that updates in place, `aria-live="polite"` is recommended. role="alert" is for urgent messages. Since these are inline error messages that update as you type/submit, I'll use aria-live="polite" and also keep them visible (they're always visible, just empty or not).

Hmm, but there's a known issue: if the element exists in DOM from the start and is empty, and you later add text, assistive tech should announce it with polite live region. This works in most modern AT.

Let me use `<p id="...-error" class="error" aria-live="polite"></p>` without role="alert" to avoid redundancy. Actually role="alert" is fine too. I'll use aria-live="polite" and role="status"? No. Let me just use aria-live="polite".

Actually, I'll keep it simple with aria-live="polite".

For the success div, role="status" with aria-live="polite". role="status" implies polite, so I'll add aria-live="polite" too.

Now, one concern: requirement 4 says "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So on submit, only validation + focus. Good. I should NOT validate on input (not required), just on submit. But it's fine to only do on submit.

Actually, let me reconsider whether to validate on input too. The requirements only require submit behavior. I'll keep it to submit only to match spec precisely. Though adding live validation on input would be nice, it's not required and could add complexity. I'll keep submit-only to be safe and match the spec exactly.

Wait, but there's a subtle issue: requirement 5 says "Before that, #success is not visible." I have it hidden via `hidden` attribute and CSS. Good.

Also requirement 5: form is hidden. I'll set `form.hidden = true` or add hidden attribute.

Let me also make sure the success message exactly matches format: `Welcome, <trimmed name>!`. E.g. "Welcome, Ada Lovelace!". My code: `'Welcome, ' + name + '!'`. Good.

Let me also double check the email regex matches the required one exactly: `^[^\s@]+@[^\s@]+\.[^\s@]+$`. ✓

Password: at least 8 chars and at least one digit. ✓

Now let me reconsider the contrast for all text elements:
- Body text #141414 on #fff: very high. ✓
- Labels #141414: ✓
- Input border #4a4a4a: borders don't need contrast ratio but should be distinguishable; #4a4a4a is dark enough.
- Input text #141414: ✓
- Error text #8b0000 on #fff: 9.34:1 ✓
- Button #fff on #1565c0: computed 5.74:1 ✓
- Button hover #fff on #0f4fa0: slightly darker, still > 4.5. Let me verify #0f4fa0:
  rgb(15, 79, 160)
  - R: 15/255=0.0588 → ((0.0588+0.055)/1.055)^2.4 = (0.1079)^2.4
    ln(0.1079) = -2.226, *2.4 = -5.343, e^-5.343 = 0.00477
  - G: 79/255=0.3098 → ((0.3098+0.055)/1.055)^2.4 = (0.3458)^2.4
    ln(0.3458) = -1.062, *2.4 = -2.549, e^-2.549 = 0.0782
  - B: 160/255=0.6275 → ((0.6275+0.055)/1.055)^2.4 = (0.6470)^2.4
    ln(0.6470) = -0.4354, *2.4 = -1.045, e^-1.045 = 0.3517
  L = 0.2126*0.00477 + 0.7152*0.0782 + 0.0722*0.3517
    = 0.001014 + 0.05593 + 0.02540 = 0.08234
  Contrast = 1.05/(0.08234+0.05) = 1.05/0.13234 = 7.93:1 ✓

- Success background #eaf5ea, text #141414: very high. ✓

Focus outlines: 3px solid #1565c0. On white and on inputs. Visible.

One more: I should ensure the inputs have visible focus and that aria-invalid styling shows a clear border. Good.

Let me also add `required` attributes (helps but novalidate overrides; still good for semantics).

Also add autocomplete attributes for good UX.

Let me also reconsider: the success div currently has an h2 "Welcome!" and a paragraph with id success-message. The requirement says the div contains text "Welcome, <name>!". Having an h2 plus paragraph is fine; the key text is in the paragraph. Actually, requirement says the div "becomes visible with the text `Welcome, <trimmed name>!`". I'll keep the h2 as a heading and the message in paragraph. That's fine.

Actually, let me reconsider — to be safe and match exactly, I'll include the message text. The h2 is a nice touch.

Let me finalize.

For the success div, I'll use:
```html
<div id="success" role="status" aria-live="polite" hidden>
  <h2>Account created</h2>
  <p id="success-message"></p>
</div>
```

Now finalize all three files.

Let me write app.js carefully.

I'll also add a small note that the script runs on DOMContentLoaded — but since script is at end of body, DOM is ready. I'll wrap in IIFE anyway.

Let me write the final answer.

Double-checking the HTML structure once more and that all ids match.

Fields: name, email, password, confirm.
Error ids: name-error, email-error, password-error, confirm-error.
aria-describedby on each input points to its error id.

Good.

One thing: I should make sure the inputs aren't disabled and that focus works. The firstInvalid.input.focus() will work.

Let me also think: should I prevent re-focusing if already focused? Not necessary.

Also, requirement: "a valid field has no aria-invalid="true" and an empty error element". My setFieldState handles this.

Final answer below.