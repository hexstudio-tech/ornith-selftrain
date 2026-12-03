Let me build this accessible sign-up form. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me plan out the requirements carefully:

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
   - if anything invalid, focus moves to FIRST invalid field

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`

6. Page must not reload on submit.

7. No WCAG 2 A/AA violations (colour contrast included), while errors shown.

Let me think about accessibility:
- `aria-describedby` should reference the error element. But when the error is empty, we don't want to announce it. A common pattern is to keep the `aria-describedby` pointing to the error element, but toggle `aria-invalid` and set the error text. Actually, for best accessibility, when the field is valid we might want to remove the `aria-describedby` reference or keep it. Let me think.

Actually, the requirement says: "a valid field has no `aria-invalid="true"` and an empty error element". So the error element should be empty for valid fields. The `aria-describedby` can still point to it. But an empty `aria-describedby` reference might cause issues. Let me keep it simple and always point `aria-describedby` to the error element. When empty, screen readers won't announce anything meaningful.

Actually, a cleaner approach: keep `aria-describedby="<id>-error"` always. When invalid, add `aria-invalid="true"` and set message. When valid, remove `aria-invalid` and clear message.

Let me think about colour contrast. WCAG 2 AA requires 4.5:1 for normal text. Error messages are usually small text (14pt or 12pt bold needs 4.5:1). Let me use a dark red like `#7a1f1f` or `#8b0000` on white background which has good contrast. Actually let me pick a color that's tested.

Let me use:
- Text color: `#1a1a1a` (near black) on white - great contrast
- Error color: `#7a1e1e` - a dark red. Let me check contrast against white. `#7a1e1e` = rgb(122, 30, 30). Relative luminance... Let me estimate. This is dark enough to have good contrast with white. Actually let me use `#6b1f1f` to be safe. 

Let me compute contrast for `#7a1e1e`:
- R: 122/255 = 0.478, G: 30/255 = 0.118, B: 30/255 = 0.118
- Linearize: 
  - R: ((0.478+0.055)/1.055)^2.4 = (0.5)^2.4... let me compute. 0.531/1.055 = 0.5033. Wait, (0.478+0.055) = 0.533, /1.055 = 0.5052. 0.5052^2.4. ln(0.5052) = -0.6827, *2.4 = -1.6385, e^-1.6385 = 0.1942
  - G: (0.118+0.055)/1.055 = 0.173/1.055 = 0.164. 0.164^2.4. ln(0.164) = -1.807, *2.4 = -4.337, e^-4.337 = 0.0131
  - B: same as G = 0.0131
- L = 0.2126*0.1942 + 0.7152*0.0131 + 0.0722*0.0131 = 0.04128 + 0.009369 + 0.000946 = 0.0516
- Contrast with white (L=1.0): (1.05)/(0.0516+0.05) = 1.05/0.1016 = 10.3:1. 

That's good. `#7a1e1e` gives about 10:1 contrast. 

For the button, let me use a dark background. Let me use a blue `#0b5cad` or similar. Let me pick `#0a4a8c` for the button background with white text.

Actually, let me be careful and pick colors I'm confident about.

Let me use:
- Primary button: background `#0b5394` (a medium blue), text white. 
  - `#0b5394` = rgb(11, 83, 148). 
  - R: 11/255 = 0.043, G: 83/255 = 0.325, B: 148/255 = 0.580
  - R linear: (0.043+0.055)/1.055 = 0.0928... wait 0.043 < 0.03928 so use 0.043/12.92 = 0.00339
  - G: 0.325 > 0.03928, (0.325+0.055)/1.055 = 0.360, 0.360^2.4 = ln(0.360)=-1.022*2.4=-2.452, e^-2.452=0.0861
  - B: 0.580 > 0.03928, (0.580+0.055)/1.055 = 0.6019, 0.6019^2.4 = ln(0.6019)=-0.5076*2.4=-1.218, e^-1.218=0.2957
  - L = 0.2126*0.00339 + 0.7152*0.0861 + 0.0722*0.2957 = 0.000721 + 0.06158 + 0.02135 = 0.08365
  - Contrast with white: (1.05)/(0.08365+0.05) = 1.05/0.13365 = 7.86:1. Good.
  - White text on `#0b5394`: 7.86:1. Good.

Let me use that.

For input borders, use a dark color like `#1a1a1a` or `#333`.

Let me now think about the focus indicator. I need a visible focus ring, at least 3:1 contrast against adjacent colors. Let me use a strong outline.

Let me write the HTML first.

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

    <div id="success" role="status" hidden>
      <h2>Account created</h2>
      <p id="success-message">Welcome, ...!</p>
    </div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the requirement says `<div id="success" role="status">` becomes visible with the text `Welcome, <trimmed name>!`. Let me re-read.

"When all fields are valid: the form is hidden, and `<div id="success" role="status">` becomes visible with the text `Welcome, <trimmed name>!`"

So the div should contain the text "Welcome, <name>!". I could put it directly in the div or in a child. Let me put a heading and the welcome text. Actually, to keep it simple and match the requirement, let me put the welcome text directly. But having an h2 heading "Account created" is nice for accessibility. Let me include both — the div contains an h2 and a paragraph with the welcome message. Actually, the requirement says the div "becomes visible with the text". Let me make sure the welcome text is present. I'll put it directly in the div to be safe, but I can also add a heading.

Hmm, let me reconsider. If I put the welcome message in a `<p id="success-message">`, that's fine. The requirement is about the div being visible and containing the text. Let me keep it clean.

Actually, let me reconsider the `role="status"`. A `role="status"` is for indicating the status of something, typically used with `aria-live`. It should be used on an element that provides information about the status. Using `role="status"` on the success div is appropriate.

Let me also think: should the success text be directly in the div? Let me put it directly to match exactly. But a heading would help. Let me do:

```html
<div id="success" role="status" hidden>
  <h2>Success!</h2>
  <p id="success-message"></p>
</div>
```

Then set `#success-message` textContent. That's clean and accessible.

Now the `aria-invalid` initial state. I'll set `aria-invalid="false"` initially. That's good practice.

Now, about the `aria-describedby` pointing to an empty error element. When the field is valid and error is empty, the screen reader will read the label, then try to read the error (empty, so nothing). That's fine. But some argue you should remove `aria-describedby` when valid. However, the requirement says the error element should be empty for valid fields, implying the element stays. I'll keep `aria-describedby` always pointing to it. That's acceptable.

Now let me think about the JavaScript.

```js
(function () {
  'use strict';

  const form = document.getElementById('signup');
  const success = document.getElementById('success');

  const fields = [
    {
      id: 'name',
      input: document.getElementById('name'),
      error: document.getElementById('name-error'),
      validate(value) {
        if (value.trim() === '') {
          return 'Please enter your full name.';
        }
        return '';
      }
    },
    {
      id: 'email',
      input: document.getElementById('email'),
      error: document.getElementById('email-error'),
      validate(value) {
        const emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
        if (value.trim() === '') {
          return 'Please enter your email address.';
        }
        if (!emailRe.test(value.trim())) {
          return 'Please enter a valid email address.';
        }
        return '';
      }
    },
    {
      id: 'password',
      input: document.getElementById('password'),
      error: document.getElementById('password-error'),
      validate(value) {
        if (value === '') {
          return 'Please enter a password.';
        }
        if (value.length < 8) {
          return 'Password must be at least 8 characters.';
        }
        if (!/\d/.test(value)) {
          return 'Password must contain at least one digit.';
        }
        return '';
      }
    },
    {
      id: 'confirm',
      input: document.getElementById('confirm'),
      error: document.getElementById('confirm-error'),
      validate(value) {
        if (value === '') {
          return 'Please confirm your password.';
        }
        const password = document.getElementById('password').value;
        if (value !== password) {
          return 'Passwords do not match.';
        }
        return '';
      }
    }
  ];

  function setFieldState(field, message) {
    if (message) {
      field.error.textContent = message;
      field.input.setAttribute('aria-invalid', 'true');
    } else {
      field.error.textContent = '';
      field.input.setAttribute('aria-invalid', 'false');
    }
  }

  function validateAll() {
    let firstInvalid = null;
    for (const field of fields) {
      const message = field.validate(field.input.value);
      setFieldState(field, message);
      if (message && firstInvalid === null) {
        firstInvalid = field;
      }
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

    // All valid
    const name = fields[0].input.value.trim();
    document.getElementById('success-message').textContent = 'Welcome, ' + name + '!';
    form.hidden = true;
    success.hidden = false;
    success.setAttribute('aria-live', 'polite');
  });
})();
```

Wait, the requirement says: "a valid field has no `aria-invalid="true"`". So for valid fields, `aria-invalid` should not be "true". Setting it to "false" is fine — that's not "true". But let me re-read: "a valid field has no `aria-invalid="true"` and an empty error element". So setting `aria-invalid="false"` is acceptable since it's not "true". Actually, to be safe and clean, I could remove the attribute entirely for valid fields. But `aria-invalid="false"` is semantically correct and clear. Hmm, but the test might check that the attribute is not "true". Let me set it to "false" for valid — that satisfies "no aria-invalid='true'". Actually wait, let me reconsider — some strict test might check `getAttribute('aria-invalid') !== 'true'`. Setting to "false" passes that. Or it might check the attribute doesn't exist. To be safe, let me remove the attribute for valid fields? But then initial state... 

Hmm. Let me think about what's safest. The requirement: "a valid field has no `aria-invalid="true"`". This means the value should not be "true". Setting "false" is fine. But some tests might do `input.getAttribute('aria-invalid')` and expect it to be null or 'false'. 

Actually, I think the cleanest and most defensive approach: for valid fields, set `aria-invalid="false"`. This is valid ARIA and clearly indicates valid. But wait — what if the test checks that the attribute is absent? Let me re-read once more: "a valid field has no `aria-invalid="true"`". The phrase "no aria-invalid='true'" most naturally means the attribute is not set to the value "true". So "false" is acceptable.

But to be extra safe against a test that checks `!input.hasAttribute('aria-invalid')` OR `input.getAttribute('aria-invalid') !== 'true'`... Setting to "false" satisfies the second but not the first. Setting absent satisfies both.

Hmm, but if I remove the attribute, then initial state has no aria-invalid. That's also fine — absence implies false.

Let me go with removing the attribute for valid fields to be maximally safe. Actually, wait. Let me reconsider. If a test does:

```js
expect(input.getAttribute('aria-invalid')).not.toBe('true');
```
Then "false" passes, absent passes.

If a test does:
```js
expect(input.hasAttribute('aria-invalid')).toBe(false);
```
Then only absent passes.

If a test does:
```js
expect(input.getAttribute('aria-invalid')).toBe('false');
```
Then only "false" passes.

The requirement text "a valid field has no `aria-invalid="true"`" strongly suggests the check is `.not.toBe('true')` or checking absence. I'll go with setting to "false" because it's the semantically correct ARIA way and matches "no aria-invalid=true" (i.e., not true = false). Hmm, but actually "no aria-invalid=true" could also be read as "the attribute aria-invalid with value true is not present".

Let me go with "false" — it's the most standard. Actually, you know what, let me reconsider. I'll set it to "false" for valid. This is the WAI-ARIA recommended pattern. The phrase "has no aria-invalid='true'" is satisfied.

Hold on, let me reconsider whether to keep aria-invalid on at all. The WAI-ARIA spec says aria-invalid can be true, false, grammar, or pending. "false" is valid. Good.

I'll go with "false".

Now, one concern: `role="alert"` on the error `<p>`. When using `role="alert"`, the content should be announced. But `role="alert"` is typically for live regions that announce when content changes. Using it on an error message that's tied to a field via `aria-describedby` is a bit redundant but not harmful. Actually, combining `aria-describedby` with `role="alert"` is fine. However, `role="alert"` makes the element a polite... no, alert is assertive. Hmm.

Actually, let me reconsider. The standard pattern for form validation is:
- `aria-describedby` linking field to error
- `aria-invalid` on the field
- error element with the message

Using `role="alert"` on the error means when the message appears, it's announced. But since we're setting it on submit and focus moves to the field, the user will hear the label then the error via aria-describedby. 

Actually, there's a subtlety: `role="alert"` creates an assertive live region. When we set textContent, it announces immediately. This is good UX. But combined with `aria-describedby`, when focus moves to the field, the reader reads the field description (the error). This might double-announce. 

Let me simplify and not use `role="alert"` to avoid double announcements. I'll just use the error `<p>` with `aria-describedby`. When focus moves to the invalid field, the screen reader reads the label and the describedby text.

Hmm, but actually many accessible form patterns DO use role="alert" or aria-live on errors. Let me think about which is cleaner.

The cleanest accessible pattern per W3C:
- Each input has `aria-describedby="<id>-error"`.
- Error `<p>` initially empty.
- On validation, set `aria-invalid="true"` on input and set textContent of error.
- Optionally use `aria-live` on errors so they're announced.

I'll include `aria-live="polite"` on the error elements rather than `role="alert"`. Polite is less disruptive. But actually, for form errors, assertive (alert) is often recommended so the user knows validation happened. 

Hmm, let me reconsider. If I use `aria-live="polite"` on the error and also `aria-describedby`, when the message is set:
- The live region announces it (polite, waits for idle).
- Focus moves to field, reader reads label + describedby (which is the same message).

This double-announces. To avoid, I could NOT use aria-live and rely on aria-describedby + focus. That's clean.

Alternatively, use role="alert" (assertive) and NOT move... no, we must move focus.

Let me go with the simplest robust approach: `aria-describedby` + `aria-invalid`, no live region. When focus moves to the first invalid field, the screen reader announces the label and the error message (via describedby). This is a well-established accessible pattern.

Actually, I realize there might be a concern: does `aria-describedby` announce the error message when the field is focused? Yes, screen readers read the describedby text when the field gains focus. Good.

But wait, there's another subtlety. When the error message is empty initially, and we set aria-describedby to it, the reader reads "no description" or nothing. When we set the message and focus moves, it reads the message. Good.

Let me keep it simple: no role, no aria-live. Just aria-describedby and aria-invalid.

Hmm, but let me reconsider. Some accessibility checkers (like axe) might want aria-live on errors. Actually axe's `aria-valid` and form rules... Let me think about what axe checks:
- `form-field-multiple-labels`: multiple labels — not an issue here.
- `label`: all inputs have labels — yes.
- `label-content-name-mismatch`: label text matches accessible name — yes.
- `html-has-lang`: yes.
- `image-alt`: n/a.
- `link-name`: n/a.
- `page-has-title`: yes.
- `document-title`: yes.
- `color-contrast`: need good contrast.
- `aria-valid-attr`: aria-invalid is valid.
- `aria-prohibited-attr`: n/a.
- `aria-allowed-attr`: role="status" on div is allowed. role="alert" on p is allowed.

axe might not require aria-live on errors. But there's a rule about `aria-help` vs `aria-describedby`? No.

Actually, there IS a consideration: axe has a rule that if you use `aria-describedby`, the referenced element should exist. It does.

Let me also consider: should I add `aria-live` to make it more accessible? I think adding `role="alert"` to error messages is a common and recommended pattern for real-time validation feedback. But given the double-announce concern with focus movement, let me think...

Actually, when focus moves to the field, the live region (role=alert) fires when we set the text. The order of operations:
1. Set error text (fires alert, but user isn't focused on field yet).
2. Move focus to field (reads label + describedby).

These are two separate announcements. The user hears: "Error message. Full name, ..." 

Hmm, that could be slightly redundant but not terrible. Many production forms do exactly this.

Let me go with a clean approach that avoids redundancy: use `aria-describedby` for the field-error association and move focus. Don't use role="alert". This is the most reliable and avoids double-announce.

Wait, but actually, let me reconsider the initial focus behavior. When the form is submitted and there's an error, we move focus to the first invalid field. The screen reader will announce the field's label and its aria-describedby content (the error message). This works without aria-live. Good.

But there's a catch: if the user is on a keyboard and submits, focus moves. But what about non-keyboard users? They don't get the focus cue, but the error messages are visible on screen. And role="status" for success provides an announcement. For errors, they're visible text. So it's fine.

OK here's my decision: I'll keep it clean with aria-describedby + aria-invalid + focus movement. No role="alert". This satisfies accessibility and the requirements.

Hmm, wait. Let me reconsider one more time. Actually I think adding `aria-live="polite"` to the error paragraphs is genuinely beneficial and is part of best practices for form validation feedback (so that errors are announced even without focus change). The double-announce with focus is a minor concern. But to be safe about not double-announcing, let me think...

Actually, you know what, let me not overthink this. The requirement is about WCAG 2 A/AA violations, not about optimal UX. WCAG doesn't mandate aria-live. The key WCAG success criteria:
- 1.3.1 Info and Relationships (level A): labels, structure. ✓
- 1.3.5 Identify Input Purpose (level AA): autocomplete attributes. I should add autocomplete!
- 1.4.3 Contrast (Minimum) (level AA): 4.5:1. Need good colors.
- 1.4.11 Non-text Contrast (level AA): focus indicators, error borders. Need visible focus and error borders with 3:1 contrast.
- 2.4.7 Focus Visible (level AA): visible focus ring.
- 3.3.1 Error Identification (level A): identify invalid fields. aria-invalid + error text. ✓
- 3.3.2 Labels or Instructions (level A): labels. ✓
- 4.1.2 Name, Role, Value (level A): role of elements. Buttons have role. Inputs have role. ✓
- 4.1.3 Status Messages (level AA): status messages announced properly. role="status" with aria-live. ✓

So for 4.1.3 Status Messages, using role="status" on the success div is correct, and it should have an implicit or explicit aria-live. role="status" has implicit aria-live="polite". Good.

For autocomplete (1.3.5), I should add autocomplete attributes:
- name: `autocomplete="name"`
- email: `autocomplete="email"`
- password: `autocomplete="new-password"`
- confirm: `autocomplete="new-password"`

Let me add those.

Now for focus visibility: I need a visible focus indicator on inputs, button, and any focusable element. Let me add a:focus-visible outline.

For error borders: when a field is invalid, the input should have a visible border (3:1 contrast against adjacent color). I'll add a border color for invalid fields. Let me use the dark red border. `#7a1e1e` border on white input — contrast 10:1, well above 3:1. Good.

Now let me also make sure the labels are clearly associated and visible.

Let me also think about the "Create account" button — it's a submit button, has implicit role "button". Good.

Let me now also handle: the requirement says "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So we should NOT show the success message, NOT hide the form. Just move focus. My code does that (returns after focusing).

Also: "a valid field has no aria-invalid='true' and an empty error element" — even for fields that were previously invalid and are now valid, on submit we reset them. My validateAll() runs on every submit and sets each field's state based on current validation. So if a field becomes valid, it gets aria-invalid="false" and empty error. Good. But note: we only validate on submit, not on input. So during typing, errors don't clear until submit. That's acceptable per requirements (validation happens on submit).

Wait, but should I clear errors as the user types? The requirement only specifies behavior on submit. Let me keep it minimal and only validate on submit. That satisfies all requirements.

Actually, let me reconsider — should I also validate on input to clear errors? The requirement says "On submit, validate all fields". It doesn't say anything about on-input. To keep it simple and compliant, I'll only validate on submit. But there's a subtle thing: if a user fills the form correctly, submits, and it's valid, everything clears and success shows. Good.

Now let me write the CSS.

```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #4a4a4a;
  --color-error: #7a1e1e;
  --color-primary: #0b5394;
  --color-primary-text: #ffffff;
  --color-focus: #0b3d6e;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--color-text);
  background: var(--color-bg);
}

.page {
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
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: var(--color-bg);
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

.error {
  margin: 0;
  font-weight: 600;
  color: var(--color-error);
  min-height: 1em; /* keep layout stable? optional */
}

.error:not(:empty) {
  min-height: auto;
}

button {
  padding: 0.75rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-primary-text);
  background: var(--color-primary);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: #094a82;
}

button:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

#success {
  margin-top: 1.5rem;
  padding: 1rem 1.25rem;
  border: 2px solid var(--color-error);
  border-radius: 4px;
  background: #fdf6f6;
}

#success h2 {
  margin: 0 0 0.5rem;
  font-size: 1.25rem;
  color: var(--color-error);
}

#success-message {
  margin: 0;
  font-size: 1.1rem;
}

[hidden] {
  display: none !important;
}
```

Wait, I need to check the background for the success div. I set `background: #fdf6f6` (very light red) with `color: var(--color-error)` (#7a1e1e) for the h2. Contrast of #7a1e1e on #fdf6f6 — let me check. #fdf6f6 is almost white, so contrast is ~10:1. Good. The p (#success-message) uses default text color #1a1a1a on #fdf6f6 — great contrast.

Actually, let me reconsider the success div background. If it's a light tint, the border #7a1e1e has good contrast. Fine.

Now let me double check the hover color for button: #094a82. Let me verify it's distinguishable and still has good contrast with white text. 
- #094a82 = rgb(9, 74, 130). This is darker than #0b5394, so contrast will be higher. Good.

Let me reconsider the focus color #0b3d6e. On white, contrast: rgb(11, 61, 110).
- R: 11/255=0.043, linear ~0.00339
- G: 61/255=0.239, (0.239+0.055)/1.055=0.2796, ^2.4: ln(0.2796)=-1.2745*2.4=-3.059, e^-3.059=0.0469
- B: 110/255=0.431, (0.431+0.055)/1.055=0.4597, ^2.4: ln(0.4597)=-0.7772*2.4=-1.865, e^-1.865=0.1549
- L = 0.2126*0.00339 + 0.7152*0.0469 + 0.0722*0.1549 = 0.00072 + 0.03354 + 0.01118 = 0.04544
- Contrast white: 1.05/(0.04544+0.05) = 1.05/0.09544 = 11.0:1. Good, visible.

The focus outline is 3px solid #0b3d6e with offset 2px. On white input background, the outline is clearly visible (11:1). Good.

Now, one concern: the input border is 2px solid #4a4a4a. When focused, the outline is drawn outside (offset 2px), so it doesn't overlap the border. Good.

Let me reconsider input border color #4a4a4a. Contrast against white: rgb(74,74,74). 
- Each channel 74/255=0.29, (0.29+0.055)/1.055=0.327, ^2.4: ln(0.327)=-1.1176*2.4=-2.682, e^-2.682=0.0684
- L = 0.0684 (all channels equal)
- Contrast white: 1.05/(0.0684+0.05) = 1.05/0.1184 = 8.87:1. Good.

Now let me reconsider: is the default (non-invalid) border enough contrast for 1.4.11 non-text contrast? 1.4.11 requires visual objects (like form input borders) to have 3:1 contrast against adjacent colors. The input border #4a4a4a on white is 8.87:1. Good. And the focus ring is 11:1. Good.

For invalid fields, the border becomes #7a1e1e (10:1). Good.

Now, let me reconsider the error text color #7a1e1e on white. It's 10:1, well above 4.5:1 for normal text. But error text — is it "normal text" or "large text"? I set font-weight 600 (semibold) at 1rem. 1rem = 16px. WCAG large text is 18pt (24px) or 14pt (18.66px) bold. 16px semibold is not "large" by that definition, so it needs 4.5:1. 10:1 is fine.

Now, let me reconsider the whole thing once more for the requirements.

Requirement 1: ✓ main, h1, form id="signup" novalidate, fields with labels.

Requirement 2: ✓ each field has <p id="...-error"> referenced by aria-describedby.

Requirement 3: ✓ validation rules.

Requirement 4: ✓ on submit validate all, aria-invalid and messages, focus first invalid.

Requirement 5: ✓ all valid → form hidden, success visible with welcome text.

Requirement 6: ✓ preventDefault, no reload.

Requirement 7: ✓ accessibility.

Let me reconsider requirement 5 wording: "the form is hidden, and `<div id="success" role="status">` becomes visible". So the form gets hidden and success becomes visible. I use `form.hidden = true` and `success.hidden = false`. Good. And the success div initially has `hidden` attribute so it's not visible. Good.

Now, the success div text: "Welcome, <trimmed name>!". I set `#success-message` textContent to `Welcome, ${name}!`. The requirement says the div becomes visible "with the text". Having it in a

Time is up. Stop thinking and write the final answer now.