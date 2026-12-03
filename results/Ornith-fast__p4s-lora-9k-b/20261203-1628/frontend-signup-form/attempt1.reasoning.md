Let me build this accessible sign-up form. I need to edit three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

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
   - if anything invalid, keyboard focus moves to FIRST invalid field (in order) and nothing else happens

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`
   - Before that, `#success` is not visible

6. Page must not reload or navigate on submit

7. No WCAG 2 A/AA accessibility violations (colour contrast included), while errors shown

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
  <main>
    <h1>Create your account</h1>
    <form id="signup" novalidate>
      <div class="field">
        <label for="name">Full name</label>
        <input type="text" id="name" name="name" aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" hidden>Welcome, ...!</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, for the success div, I need it to be not visible before. I can use `hidden` attribute or CSS. Let me use CSS to hide it and toggle a class. Actually, the requirement says "Before that, `#success` is not visible." So I'll hide it with CSS by default and show it with a class.

Let me think about the `role="alert"` vs `role="status"`. The error messages — I'll use `role="alert"` so they're announced. Actually, the requirement says error elements are `<p>`. Using `role="alert"` makes them announce when content changes. That's good for accessibility.

For the success div, `role="status"` is specified. Since it's a status region, it updates asynchronously. I could use `aria-live="polite"`. Let me add that.

Now for the CSS. I need good colour contrast. Let me use a dark text on light background.

Let me think about contrast requirements:
- Normal text: 4.5:1
- Large text (18pt or 14pt bold): 3:1
- UI component boundaries: 3:1
- Focus indicators: 3:1

Let me use a dark grey like #1a1a1a or #212529 on white. That gives high contrast.

For error messages, I should use a colour that has good contrast. Let me use #b30000 or #a00000 on white. Actually let me use a dark red like #7a0000 for text which has good contrast. Hmm, let me check. #7a0000 on white... Let me compute contrast.

Actually, let me use a colour that's clearly an error but accessible. A common accessible error red is #b30000 or darker. Let me use #8a0a0a or similar.

Let me compute contrast ratio for #8a0a0a on white (#ffffff):
- #8a0a0a: R=138, G=10, B=10
- Relative luminance: 
  - R: 138/255 = 0.541, linearized: ((0.541+0.055)/1.055)^2.4 = (0.596/1.055)^2.4 = (0.565)^2.4
    - 0.565^2.4: ln(0.565) = -0.571, *2.4 = -1.370, e^-1.370 = 0.254
  - G: 10/255 = 0.039, linearized: ((0.039+0.055)/1.055)^2.4 = (0.094/1.055)^2.4 = (0.089)^2.4
    - ln(0.089) = -2.419, *2.4 = -5.805, e^-5.805 = 0.003
  - B: same as G = 0.003
  - L = 0.2126*0.254 + 0.7152*0.003 + 0.0722*0.003 = 0.054 + 0.0021 + 0.0002 = 0.0563
- White luminance = 1.0
- Contrast = (1.0 + 0.05) / (0.0563 + 0.05) = 1.05 / 0.1063 = 9.88:1

That's good contrast. Let me use #8a0a0a for error text. Actually, let me use a slightly more standard one. Let me use #a00000.

Actually, let me just use a dark red. Let me use #7d0a0a or #8a0a0a. I'll go with #8a0a0a.

Hmm, but I also want the error to be perceivable for colour-blind users. I should add an icon or text indicator, not just colour. Let me add a prefix like "⚠" or use a border on the input. Actually, adding an error class that also adds a border and maybe an icon is good practice. Let me add a red border to invalid inputs and a red error message. That way it's not just colour.

Let me also make sure the focus indicator is visible. I'll add a focus outline.

Let me write the CSS:

```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #4a4a4a;
  --color-error: #8a0a0a;
  --color-focus: #0056b3;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  margin: 0;
  padding: 0;
  background: var(--color-bg);
  color: var(--color-text);
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  padding: 2rem 1.5rem;
}

h1 {
  font-size: 1.75rem;
  margin-bottom: 1.5rem;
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
  border: 2px solid var(--color-border);
  border-radius: 4px;
  color: var(--color-text);
  background: var(--color-bg);
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--color-error);
  min-height: 1.2em; /* reserve space */
}

.error:not(:empty)::before {
  content: "⚠ ";
}

button {
  font-size: 1rem;
  font-weight: 600;
  padding: 0.75rem 1rem;
  color: #ffffff;
  background: #0056b3;
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: #004494;
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  display: none;
}

#success[hidden] {
  display: none;
}

#success {
  padding: 1rem;
  background: #e6f0ea;
  border: 2px solid #1a7a3a;
  border-radius: 4px;
  color: #0f4a24;
  font-weight: 600;
}
```

Wait, I have a conflict. Let me define `#success` visibility. I want it hidden by default. Let me use the `hidden` attribute approach OR a CSS class. 

The requirement says: "the form is hidden, and `<div id="success" role="status">` becomes visible". And "Before that, `#success` is not visible."

I'll hide it with CSS `display: none` by default and show it when I add a class or remove the hidden attribute. Let me use the `hidden` attribute. When hidden attribute is present, it's not displayed. I'll remove it in JS.

Actually, let me use CSS to control it. Let me set `#success { display: none; }` and then in JS add `#success.style.display = 'block'` or add a class `.visible`. 

Hmm, but the `hidden` attribute is cleaner and works without JS. But since we're toggling with JS, let me just use a class.

Let me reconsider. I'll make `#success` hidden via CSS by default:

```css
#success {
  display: none;
  ...
}

#success.show {
  display: block;
}
```

And in JS, add the `show` class.

Actually, to be safe and simple, let me use the `hidden` attribute. The `hidden` attribute means the element is not rendered. I'll start with `hidden` on the div, and remove it in JS. But I need CSS to not override. The default UA style for `[hidden]` is `display: none`. So:

```html
<div id="success" role="status" hidden aria-live="polite">...</div>
```

And in JS: `successEl.hidden = false;`

That works. But wait, I want to make sure the styling applies. The `[hidden]` selector has `display: none` from UA stylesheet. When I set `hidden = false`, it displays normally. Good.

Let me use the `hidden` attribute approach. It's semantic and works.

Actually, let me reconsider using a class instead, because sometimes the `hidden` attribute combined with my own display rules can be tricky. Let me just use a class `.hidden` that I toggle. Hmm, but `hidden` attribute is cleaner. Let me go with the `hidden` attribute.

Let me reconsider the whole approach for clarity.

For the error messages, I'll use `role="alert"` on the `<p>` elements. This makes them live regions that announce changes. But actually, `role="alert"` on a `<p>` — is that valid? Yes, `alert` is a valid role for a paragraph. Actually, the `alert` role is meant for elements that contain important, time-sensitive info that's not focused. It's fine.

Actually, let me reconsider. `role="alert"` requires the element to have ARIA supported. A `<p role="alert">` is valid. Good.

But there's a subtlety: if I set the text content of an alert region, it announces. If I clear it, it might announce the clearing. That's fine.

Let me now write the JavaScript.

```javascript
(function () {
  const form = document.getElementById('signup');
  const nameInput = document.getElementById('name');
  const emailInput = document.getElementById('email');
  const passwordInput = document.getElementById('password');
  const confirmInput = document.getElementById('confirm');
  const successEl = document.getElementById('success');

  const emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName() {
    const value = nameInput.value.trim();
    if (value === '') {
      return 'Please enter your full name.';
    }
    return '';
  }

  function validateEmail() {
    const value = emailInput.value.trim();
    if (value === '') {
      return 'Please enter your email address.';
    }
    if (!emailPattern.test(value)) {
      return 'Please enter a valid email address.';
    }
    return '';
  }

  function validatePassword() {
    const value = passwordInput.value;
    if (value === '') {
      return 'Please enter a password.';
    }
    if (value.length < 8) {
      return 'Password must be at least 8 characters.';
    }
    if (!/\d/.test(value)) {
      return 'Password must include at least one digit.';
    }
    return '';
  }

  function validateConfirm() {
    const value = confirmInput.value;
    if (value === '') {
      return 'Please confirm your password.';
    }
    if (value !== passwordInput.value) {
      return 'Passwords do not match.';
    }
    return '';
  }

  function setFieldError(input, errorEl, message) {
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      errorEl.textContent = '';
    }
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    const nameError = validateName();
    const emailError = validateEmail();
    const passwordError = validatePassword();
    const confirmError = validateConfirm();

    setFieldError(nameInput, document.getElementById('name-error'), nameError);
    setFieldError(emailInput, document.getElementById('email-error'), emailError);
    setFieldError(passwordInput, document.getElementById('password-error'), passwordError);
    setFieldError(confirmInput, document.getElementById('confirm-error'), confirmError);

    const firstInvalid = findFirstInvalid();
    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    // All valid
    form.hidden = true;
    successEl.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    successEl.hidden = false;
    successEl.focus();
  });

  function findFirstInvalid() {
    if (nameInput.getAttribute('aria-invalid') === 'true') return nameInput;
    if (emailInput.getAttribute('aria-invalid') === 'true') return emailInput;
    if (passwordInput.getAttribute('aria-invalid') === 'true') return passwordInput;
    if (confirmInput.getAttribute('aria-invalid') === 'true') return confirmInput;
    return null;
  }
})();
```

Wait, there's a subtlety with the order of validation and focus. The requirement says "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So I validate all, set errors, then move focus to first invalid. That's what I do. Good.

But "nothing else happens" — so I shouldn't show success. Correct, I return early.

Now, one issue: when I clear errors on re-validation. The requirement says a valid field has an empty error element. My `setFieldError` handles that. Good.

Let me reconsider the `aria-invalid` initial state. I set it to "false" in HTML. That's fine. Actually, should I set it at all initially? Setting `aria-invalid="false"` is fine and good practice. When valid, I remove the attribute (which is equivalent to false). The requirement says "a valid field has no `aria-invalid="true"`". So removing it or setting to false both satisfy "no aria-invalid=true". Let me keep it simple and remove the attribute when valid. Actually, let me set it to "false" to be explicit and consistent. Hmm, either works. Let me remove it when valid to keep clean, but actually keeping `aria-invalid="false"` is more standard. Let me set to "false".

Actually, let me reconsider. The requirement: "a valid field has no `aria-invalid="true"`". So as long as it's not "true", it's fine. I'll set "false" when valid for clarity.

Let me update setFieldError:

```javascript
function setFieldError(input, errorEl, message) {
  if (message) {
    input.setAttribute('aria-invalid', 'true');
    errorEl.textContent = message;
  } else {
    input.setAttribute('aria-invalid', 'false');
    errorEl.textContent = '';
  }
}
```

And findFirstInvalid checks for 'true'.

Now, about focusing the success element. The requirement doesn't explicitly say to focus it, but it's good for accessibility to move focus to the success message. However, `role="status"` with `aria-live="polite"` will announce it. Focusing it is optional. Let me focus it to be safe, but I need it to be focusable. A `<div>` is not focusable by default. I could add `tabindex="-1"` to make it programmatically focusable. Let me add `tabindex="-1"` and focus it.

Actually, with `role="status"` and `aria-live="polite"`, the screen reader will announce the content when it changes. Focusing helps sighted users. Let me add `tabindex="-1"` and focus it.

Hmm, but is focusing necessary? The requirement doesn't mention it. But it's good practice. Let me add it but keep it minimal. Actually, let me focus it to ensure the announcement happens and the user is directed there.

Let me reconsider: if I focus the success div, and it's a status region, the live region announcement plus focus should work well.

Let me add `tabindex="-1"` to success.

Now let me double check the colour contrast for the success message. Background #e6f0ea, text #0f4a24. Let me compute.
- #0f4a24: R=15, G=74, B=36
- R: 15/255 = 0.0588, linear: 0.0588/12.92 = 0.00455
- G: 74/255 = 0.290, linear: ((0.290+0.055)/1.055)^2.4 = (0.345/1.055)^2.4 = (0.327)^2.4
  - ln(0.327) = -1.117, *2.4 = -2.681, e^-2.681 = 0.0685
- B: 36/255 = 0.141, linear: ((0.141+0.055)/1.055)^2.4 = (0.196/1.055)^2.4 = (0.186)^2.4
  - ln(0.186) = -1.682, *2.4 = -4.037, e^-4.037 = 0.0177
- L = 0.2126*0.00455 + 0.7152*0.0685 + 0.0722*0.0177 = 0.000967 + 0.0490 + 0.00128 = 0.0512
- #e6f0ea: R=230, G=240, B=234
  - R: 230/255 = 0.902, linear: ((0.902+0.055)/1.055)^2.4 = (0.957/1.055)^2.4 = (0.907)^2.4
    - ln(0.907) = -0.0976, *2.4 = -0.234, e^-0.234 = 0.791
  - G: 240/255 = 0.941, linear: ((0.941+0.055)/1.055)^2.4 = (0.996/1.055)^2.4 = (0.944)^2.4
    - ln(0.944) = -0.0576, *2.4 = -0.138, e^-0.138 = 0.871
  - B: 234/255 = 0.918, linear: ((0.918+0.055)/1.055)^2.4 = (0.973/1.055)^2.4 = (0.922)^2.4
    - ln(0.922) = -0.0812, *2.4 = -0.195, e^-0.195 = 0.823
  - L = 0.2126*0.791 + 0.7152*0.871 + 0.0722*0.823 = 0.168 + 0.623 + 0.0594 = 0.850
- Contrast = (0.850 + 0.05) / (0.0512 + 0.05) = 0.900 / 0.1012 = 8.9:1

Good, that's above 4.5:1.

Now the button: white text on #0056b3. Let me compute.
- #0056b3: R=0, G=86, B=179
- R: 0 → 0
- G: 86/255 = 0.337, linear: ((0.337+0.055)/1.055)^2.4 = (0.392/1.055)^2.4 = (0.372)^2.4
  - ln(0.372) = -0.989, *2.4 = -2.374, e^-2.374 = 0.0931
- B: 179/255 = 0.702, linear: ((0.702+0.055)/1.055)^2.4 = (0.757/1.055)^2.4 = (0.718)^2.4
  - ln(0.718) = -0.331, *2.4 = -0.795, e^-0.795 = 0.451
- L = 0.2126*0 + 0.7152*0.0931 + 0.0722*0.451 = 0 + 0.0666 + 0.0326 = 0.0992
- White L = 1.0
- Contrast = (1.0 + 0.05) / (0.0992 + 0.05) = 1.05 / 0.1492 = 7.04:1

Good, above 4.5:1.

Hover state #004494: R=0, G=68, B=148
- G: 68/255 = 0.267, linear: ((0.267+0.055)/1.055)^2.4 = (0.322/1.055)^2.4 = (0.305)^2.4
  - ln(0.305) = -1.187, *2.4 = -2.849, e^-2.849 = 0.0579
- B: 148/255 = 0.580, linear: ((0.580+0.055)/1.055)^2.4 = (0.635/1.055)^2.4 = (0.602)^2.4
  - ln(0.602) = -0.508, *2.4 = -1.218, e^-1.218 = 0.296
- L = 0 + 0.7152*0.0579 + 0.0722*0.296 = 0 + 0.0414 + 0.0214 = 0.0628
- Contrast = 1.05 / (0.0628 + 0.05) = 1.05 / 0.1128 = 9.3:1

Good.

Now the error text #8a0a0a on white — I computed ~9.88:1 earlier. Good.

The border colour #4a4a4a for inputs — this is a UI component boundary. For focus rings, need 3:1 against adjacent colours. The focus outline is #0056b3 (blue). Let me check contrast of #0056b3 against white background: computed above 7.04:1. Good, well above 3:1.

Actually, the focus outline needs 3:1 contrast against the background it's drawn on. Since it's drawn over the input which is on white, 7.04:1 is fine.

Let me reconsider the input border. When not focused and not invalid, border is #4a4a4a. That's fine for normal text contrast (it's a border, not text). 

Now, let me reconsider whether I need a visible focus indicator that's at least 3:1. The outline #0056b3 on white is 7:1. Good.

Let me also make sure the labels have good contrast. #1a1a1a on white is very high contrast. Good.

Now let me reconsider the error message icon. I added `⚠ ` before non-empty errors. That's fine and adds a non-colour cue. Good.

Let me reconsider: the requirement says error elements are `<p id="<field id>-error">`. I have those. And they're referenced by `aria-describedby`. Good.

Let me also double-check: "each with a visible `<label for=...>`". My labels are visible (not visually hidden). Good.

Now, one thing about the submit button. It's inside the form, type submit. When clicked, form submits, JS prevents default. Good.

Let me also handle the case where the form might submit on Enter key press. Since it's a single form with a submit button, pressing Enter in a text field triggers submit. That's handled by the submit event. Good.

Now let me reconsider the `role="alert"` on error paragraphs. Actually, there might be an issue: if I use `role="alert"` and the element is empty initially, then gets content, it announces. Good. But when the form is submitted and errors are cleared (on subsequent valid entries), it might announce clearing. That's acceptable.

Actually, wait. Let me reconsider whether to use `role="alert"`. The concern: `role="alert"` on a `<p>` — some screen readers might not handle it well, but it's valid ARIA. Alternatively, I could rely on `aria-describedby` linking the input to the error, so when the input is invalid, the screen reader reads the error. But `aria-describedby` only announces when the field is focused. Since we move focus to the first invalid field, the error will be announced via `aria-describedby`. That's actually a good approach!

Hmm, but `aria-describedby` announces the error text when the field gains focus. Since we focus the first invalid field, its error will be announced. Good. But should I also use `role="alert"`? Using both might cause double announcement. Let me think.

Actually, the cleanest approach: use `aria-describedby` to link errors, and move focus to first invalid field. When focus moves, screen reader announces the label + error. This satisfies accessibility.

But `role="alert"` provides an automatic announcement even without focus. Since we do move focus, `aria-describedby` should suffice. But to be safe and follow best practices, let me use `role="alert"` on the error messages so they announce when content changes. This is a common pattern.

Actually, let me reconsider. If I use `role="alert"` AND `aria-describedby`, there could be redundant announcements. Let me use just `aria-describedby` for linking (so the error is associated with the field) and move focus. That's clean.

Hmm, but actually many accessibility guidelines recommend `role="alert"` or `aria-live` for error messages that appear on submit. Let me use `role="alert"` for the error messages. And keep `aria-describedby` for association. The potential double-announcement is minor and acceptable. Actually, let me avoid double announcement.

Let me think about what's cleanest and most correct:

Option A: `aria-describedby` only + focus first invalid. Screen reader announces error on focus.

Option B: `role="alert"` only. Screen reader announces when error text is set. But no association.

Option C: Both. Possible double announcement.

I'll go with Option A primarily but also add `role="alert"` since it's the recommended pattern for form error validation. Actually, let me reconsider.

The WCAG 2.4.7 (Focus Visible) and 3.3.1 (Error Identification) and 3.3.2 (Labels or Instructions) are relevant.

For 3.3.1 Error Identification: "If input omission can be incorrectly interpreted, the item for which the omission of the value is possible is identified to the user, OR methods to reset the form to allow the omission to be corrected are available." Not directly relevant.

For error messages, the common recommendation is to use `aria-live` regions or `role="alert"`.

Let me use `role="alert"` on the error `<p>` elements. This ensures they're announced. And I'll keep `aria-describedby` for the association (which also helps when focused). The double announcement concern: actually, when you set text on an `role="alert"` region, screen readers announce it. When you focus a field with `aria-describedby`, they announce the describedby text. If both happen, it's a minor redundancy. 

Hmm, to avoid confusion, let me use `role="alert"` for errors and NOT rely solely on aria-describedby for announcement, but keep aria-describedby for association. Actually, I'll keep both. The redundancy is acceptable and many real-world forms do this.

Wait, actually, let me reconsider. Let me just use `aria-describedby` and move focus. This is the simplest and most robust. When focus moves to the first invalid field, the screen reader reads the label and the describedby error text. This satisfies error identification and focus requirements.

But there's a subtlety: `aria-describedby` is announced when the element receives focus. If the field already has some describedby content... it should announce. Let me go with this approach but ALSO add `role="alert"` to be safe. You know what, let me just add `role="alert"`. It's the most standard for this use case.

Let me finalize: error `<p>` elements get `role="alert"`. Inputs get `aria-describedby` pointing to error IDs. Focus moves to first invalid. This is comprehensive.

Actually, I realize there might be an issue with `role="alert"` and empty content. Initially empty, then we set content. The announcement happens when content is set. Good. When we clear content (set to ''), it might announce the clearing as "blank" or nothing. That's fine.

OK let me also reconsider: should the success message use `aria-live`? The requirement says `role="status"`. A status region is for updating the status of an object, like a counter. For a success message, `role="status"` with `aria-live="polite"` is appropriate. It announces politely (not interrupting). Let me add `aria-live="polite"`.

Now, let me also think: after showing success, should I move focus? With `role="status"` and `aria-live="polite"`, the announcement happens automatically. Focusing the div (with tabindex="-1") also helps. Let me focus it.

Let me now also reconsider the "form is hidden" requirement. "the form is hidden" — I'll set `form.hidden = true`. That hides it. Good.

Let me write the final files.

Actually, let me reconsider the initial `aria-invalid` attribute. I'll set `aria-invalid="false"` on inputs. And in setFieldError, set to "false" when valid. Good.

Let me also reconsider: the requirement says "a valid field has no `aria-invalid="true"`". Setting to "false" satisfies this. Good.

Let me also make sure I handle the email field. The input type is "email". With `novalidate` on the form, the browser won't do native validation. Good, we do our own.

Now, one more consideration: the email pattern. `^[^\s@]+@[^\s@]+\.[^\s@]+$`. I'll use exactly this. Good.

Let me also think about whether empty email should show an error. The requirement rules for email only mention the pattern. But if email is empty, it won't match the pattern, so it'll show "Please enter a valid email address." That's acceptable, though a more specific message would be nicer. Let me keep it simple but add a specific empty message. Actually, the requirement says "email: matches pattern". If empty, it doesn't match, so error. I'll show "Please enter a valid email address." for both empty and invalid. Or I could distinguish. Let me distinguish for better UX: empty → "Please enter your email address.", invalid → "Please enter a valid email address." This is fine and still satisfies the rule (empty email is invalid).

Hmm, but the rule is specifically about matching the pattern. Let me keep the empty check separate for better messages. It's fine.

Actually, let me reconsider. To strictly follow rules, email invalid = doesn't match pattern. Empty doesn't match pattern, so it's invalid. The message can be anything non-empty. So I can just check the pattern and show one message. But distinguishing empty is nicer UX. Let me distinguish. It doesn't violate anything.

Let me finalize the JS.

Let me also add input event listeners to clear errors as the user types? The requirement doesn't require it, but it's good UX. However, it might complicate the "nothing else happens" on submit. Let me keep it minimal and only validate on submit. Actually, clearing errors on input is nice but not required. Let me not over-engineer. I'll just validate on submit.

Wait, but there's a subtle issue. If a field was marked invalid and the user fixes it, the error should clear. The requirement says "a valid field has ... an empty error element". This is checked on submit. So on submit, I re-validate all and clear valid ones. Good. I don't need live clearing.

But actually, for good UX and to satisfy "a valid field has no aria-invalid=true", the submit handler clears all valid fields. Good.

Let me finalize.

Let me reconsider the focus on success. Actually, focusing a div with tabindex="-1" — when I call `.focus()`, it works. Good.

Let me also reconsider: after hiding the form and showing success, the success div should be focusable. I add `tabindex="-1"`. Good.

Now let me write everything out.

One more thing about accessibility: the `<main>` element provides a landmark. The `<h1>` provides a heading. Good. The form has a visible title (h1). Good.

Let me also add `aria-labelledby` or just rely on h1. The h1 is "Create your account". That's the page title. Good.

Let me write the final HTML.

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


Time is up. Stop thinking and write the final answer now.