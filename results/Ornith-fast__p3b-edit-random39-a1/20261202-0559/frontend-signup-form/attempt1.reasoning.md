Let me build this accessible sign-up form. I need to edit `index.html`, `style.css`, and `app.js`.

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
   - if anything invalid, keyboard focus moves to FIRST invalid field (in order above) and nothing else happens

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`. Before that, `#success` is not visible.

6. Page must not reload or navigate on submit.

7. No WCAG 2 A/AA accessibility violations (colour contrast included), while errors shown.

Let me write the HTML.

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
        <p id="name-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status">Welcome, !</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the success div says "Welcome, !" initially but should be hidden. Let me set it to be hidden via CSS. Actually, the requirement says "Before that, `#success` is not visible." So I'll hide it with CSS `display: none`.

Let me think about the `role="alert"` on the error `<p>` elements. `role="alert"` makes it announce changes to screen readers, which is good for error messages. But there's a subtlety: `role="alert"` on a `<p>` element. Actually the ARIA spec says `role="alert"` is allowed on certain elements but `<p>` isn't in the list of elements that support it directly... Actually, let me reconsider. The `role="alert"` role can be used on any element. It's recommended for live regions that announce messages. Actually, using `role="alert"` on a `<p>` is fine and common.

Hmm, but there might be a concern about using `role="alert"` AND the error element being referenced by `aria-describedby`. When a field has `aria-describedby` pointing to an element that also has `role="alert"`, that's fine.

Actually, let me reconsider. There's a potential accessibility concern. Let me think about whether to use `role="alert"` or `aria-live`. For error messages that appear on submit, `role="alert"` (which implies `aria-live="assertive"`) is appropriate because it will interrupt and announce the error. This is good for the requirement of announcing errors.

Actually, I want to be careful. Let me use `aria-live="polite"` or `role="alert"`. The requirement is about WCAG 2 A/AA conformance. Let me think about which WCAG criteria matter:

- 1.4.3 Contrast (Minimum) - AA: text and images of text must have 4.5:1 contrast ratio.
- 3.3.1 Error Identification - A: Identifying input errors in text must be clearly identified.
- 3.3.2 Labels or Instructions - A: Or providing labels.
- 1.3.1 Info and Relationships - A: labels associated with controls.
- 4.1.2 Name, Role, Value - A: programmatic names, roles, values.
- 2.4.3 Focus Order - A
- 2.4.7 Focus Visible - AA
- 1.4.11 Non-text Contrast - AA (for error indicators)

Let me make sure:
- Labels are properly associated via `for`/`id` and `aria-describedby`.
- Error messages are announced.
- Focus is visible.
- Contrast is good.

For error indicators, WCAG 1.4.11 Non-text Contrast requires that visual indicators (like error outlines) have 3:1 contrast. But since we're using text messages, that's covered by 1.4.3.

Let me now think about the contrast. I'll use dark text on light background. For error messages, I'll use a dark red/maroon color which has good contrast. Let me pick a color that meets 4.5:1.

A common accessible red for errors is `#a00` (dark red) but let me check contrast. Actually, let me use `#7a1f1f` or similar dark red. Let me compute.

For a color to have 4.5:1 contrast against white (#ffffff):
- #7a1f1f: Let me compute luminance.
  - R = 0x7a = 122, G = 0x1f = 31, B = 0x1f = 31
  - Linearize: 
    - R: 122/255 = 0.4784, ((0.4784+0.055)/1.055)^2.4 = (0.5013)^2.4. ln(0.5013) = -0.6905, *2.4 = -1.657, exp = 0.1906
    - G: 31/255 = 0.1216, ((0.1216+0.055)/1.055)^2.4 = (0.1674)^2.4. ln(0.1674) = -1.787, *2.4 = -4.289, exp = 0.0137
    - B: same as G = 0.0137
  - Luminance = 0.2126*0.1906 + 0.7152*0.0137 + 0.0722*0.0137 = 0.04053 + 0.00980 + 0.000989 = 0.05132
  - Contrast with white = (1.0 + 0.05)/(0.05132 + 0.05) = 1.05/0.10132 = 10.36
  
So #7a1f1f has about 10.36:1 contrast against white. That's great, well above 4.5:1.

Actually, let me just use a clearly accessible color. Let me use `#b00000` (a common red) — let me check:
- R = 176, G = 0, B = 0
- R: 176/255 = 0.6902, ((0.6902+0.055)/1.055)^2.4 = (0.7063)^2.4. ln(0.7063) = -0.3477, *2.4 = -0.8345, exp = 0.4341
- G = 0: 0
- B = 0: 0
- Luminance = 0.2126*0.4341 = 0.09225
- Contrast = 1.05/0.14225 = 7.38

So #b00000 has 7.38:1 contrast. That's good too. But it might look a bit bright. Let me use a darker red for the text to be safe, like #7a1f1f.

Actually, I want to make the error text clearly visible. Let me use #7a1f1f for error text. That's a deep maroon-red.

For the focus outline, I'll use a strong outline. Let me use `outline: 3px solid #005fcc` or a dark blue. Let me check contrast of #005fcc against white:
- R=0, G=92, B=204
- R: 0
- G: 92/255 = 0.3608, ((0.3608+0.055)/1.055)^2.4 = (0.3941)^2.4. ln(0.3941) = -0.9311, *2.4 = -2.235, exp = 0.1069
- B: 204/255 = 0.8, ((0.8+0.055)/1.055)^2.4 = (0.8104)^2.4. ln(0.8104) = -0.2102, *2.4 = -0.5044, exp = 0.6039
- Luminance = 0.2126*0 + 0.7152*0.1069 + 0.0722*0.6039 = 0 + 0.07646 + 0.04360 = 0.12006
- Contrast with white = 1.05/(0.12006+0.05) = 1.05/0.17006 = 6.17

Good, #005fcc has 6.17:1 contrast. That works for focus indicator.

But wait, the focus indicator needs to be visible against the input background (white) and also the input border. Let me make sure the focus ring is clearly visible. A 3px solid outline with a contrasting color works.

Let me also think about the button. The button should have good contrast. I'll use a dark background with light text, or a colored button. Let me use a solid button with dark text.

Let me design:
- Body background: #ffffff (white) or a very light color.
- Main: centered, max-width, padding.
- Input: border, padding.
- Error text: #7a1f1f (deep red).
- Focus: 3px solid outline.

Let me also add a visible error state style for the input when invalid, e.g., a red border. But the border color also needs contrast (1.4.11 non-text contrast 3:1 against adjacent colors). Let me use the same deep red #7a1f1f for the border which has high contrast.

Actually, let me reconsider the error border. When an input is invalid, I'll add a class or use `aria-invalid` to style it. Let me use `input[aria-invalid="true"]` selector in CSS.

Let me write the CSS:

```css
:root {
  --color-text: #1a1a1a;
  --color-error: #7a1f1f;
  --color-focus: #005fcc;
  --color-border: #595959;
  --color-button: #1a1a1a;
  --color-button-text: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: var(--color-text);
  background: #ffffff;
  line-height: 1.5;
}

main {
  max-width: 32rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.5rem;
  margin-bottom: 1rem;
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
  padding: 0.625rem 0.75rem;
  font-size: 1rem;
  border: 2px solid var(--color-border);
  border-radius: 4px;
  color: var(--color-text);
  background: #fff;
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
  min-height: 1.2em; /* reserve space so layout doesn't jump */
}

.error:not(:empty) {
  min-height: auto;
}

button {
  align-self: flex-start;
  padding: 0.75rem 1.5rem;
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
  display: none;
}

#success[aria-hidden="false"],
#success:visible {
  ...
}
```

Hmm, for showing the success div, I'll toggle a class in JS. Let me use a class `.is-visible` or just set `display` via JS. Actually, cleaner to toggle a class. Let me use CSS `display: none` by default and add `display: block` via a class `.success-visible`. Or I can set `hidden` attribute.

Let me use a class approach. In CSS:
```css
#success {
  display: none;
}
#success.is-visible {
  display: block;
}
```

And in JS, add the class.

Actually, let me reconsider. The requirement says "the form is hidden, and `<div id="success" role="status">` becomes visible". So I hide the form (`display: none` or add `hidden`), and show success.

Let me use JS to toggle. I'll add a class to success and hide the form.

Now for the success message: "Welcome, <trimmed name>!". Initially it should say something but hidden. Let me put placeholder text "Welcome, !" or leave it empty. The requirement says it becomes visible with the text. Let me set the text in JS. Initially I'll leave it as "Welcome, !" but hidden. Actually, to be safe, let me set the text content in JS when showing.

Let me think about whether there could be an issue with the success div having `role="status"`. `role="status"` is a live region that announces updates politely. That's appropriate for a success message. Good.

Now, there's a subtle issue: when the form is hidden and success shown, the focus. After successful submission, where should focus go? For accessibility, focus should move to the success message so screen reader users know what happened. Let me move focus to `#success` when showing it. I can set `tabindex="-1"` on it and call `.focus()`.

Let me now write the JS.

```js
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var success = document.getElementById('success');

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function showMessage(id, message) {
    var el = document.getElementById(id + '-error');
    el.textContent = message;
  }

  function clearMessage(id) {
    var el = document.getElementById(id + '-error');
    el.textContent = '';
  }

  function setInvalid(id) {
    var input = document.getElementById(id);
    input.setAttribute('aria-invalid', 'true');
  }

  function setValid(id) {
    var input = document.getElementById(id);
    input.removeAttribute('aria-invalid');
  }

  function validateName() {
    var value = nameInput.value.trim();
    if (value === '') {
      showMessage('name', 'Please enter your full name.');
      setInvalid('name');
      return false;
    }
    clearMessage('name');
    setValid('name');
    return true;
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!emailPattern.test(value)) {
      showMessage('email', 'Please enter a valid email address.');
      setInvalid('email');
      return false;
    }
    clearMessage('email');
    setValid('email');
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    var hasDigit = /\d/.test(value);
    if (value.length < 8 || !hasDigit) {
      showMessage('password', 'Password must be at least 8 characters and include a digit.');
      setInvalid('password');
      return false;
    }
    clearMessage('password');
    setValid('password');
    return true;
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === '' || value !== passwordInput.value) {
      showMessage('confirm', 'Passwords do not match.');
      setInvalid('confirm');
      return false;
    }
    clearMessage('confirm');
    setValid('confirm');
    return true;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var isNameValid = validateName();
    var isEmailValid = validateEmail();
    var isPasswordValid = validatePassword();
    var isConfirmValid = validateConfirm();

    if (!isNameValid || !isEmailValid || !isPasswordValid || !isConfirmValid) {
      // Focus first invalid field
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

    // All valid
    var displayName = nameInput.value.trim();
    success.textContent = 'Welcome, ' + displayName + '!';
    success.classList.add('is-visible');
    form.style.display = 'none';
    success.setAttribute('tabindex', '-1');
    success.focus();
  });
})();
```

Wait, there's a subtle issue with `setValid` removing `aria-invalid`. The requirement says "a valid field has no `aria-invalid="true"`". So removing the attribute is correct. I initialize them with `aria-invalid="false"` in HTML. Setting to false or removing — the requirement says "no `aria-invalid="true"`", so either works. Let me keep `aria-invalid="false"` for valid fields to be explicit. Actually, let me set it to 'false' rather than removing, to keep it consistent. Hmm, but the requirement says "has no `aria-invalid="true"`". Setting to 'false' satisfies that. Let me set to 'false' for clarity.

Actually, let me reconsider. I'll set `aria-invalid="false"` initially and update it. Let me use a helper that sets the value.

Let me refine:

```js
function setInvalid(id) {
  document.getElementById(id).setAttribute('aria-invalid', 'true');
}
function setValid(id) {
  document.getElementById(id).setAttribute('aria-invalid', 'false');
}
```

Now, let me reconsider the focus order requirement: "keyboard focus moves to the FIRST invalid field (in the order above)". The order above is name, email, password, confirm. So if name is invalid, focus name. If name valid but email invalid, focus email. Etc. My implementation does this correctly.

"and nothing else happens" — so we don't show success, don't hide form. Correct.

Now let me reconsider requirement 5: "When all fields are valid: the form is hidden, and `<div id="success" role="status">` becomes visible with the text `Welcome, <trimmed name>!`".

So on success, hide form, show success with proper text. I do this. Good.

Now, "Before that, `#success` is not visible." — it starts with `display: none`. Good.

Let me reconsider the accessibility of the error messages. Using `role="alert"` on the error `<p>` elements. When the textContent changes, screen readers with `role="alert"` will announce the change. This is good. But there's a concern: `role="alert"` requires the element to be visible/announced. Since it's a live region, it works even if hidden (though here it's visible). 

Actually, one concern: some screen readers may not announce `role="alert"` on a `<p>` element because `<p>` isn't a "real" element for that role per some validators. But in practice, it works. Let me keep it. Actually, to be safe and semantically correct, I could use `aria-live="assertive"` instead. But `role="alert"` is fine and commonly used.

Hmm, let me reconsider. There's a known issue: using both `aria-describedby` and `role="alert"` on the same element. When you focus a field, the screen reader reads the label and description. The description (error message) would be read. When empty, nothing is read. When it has content, it's read. Plus `role="alert"` announces changes. This combination is fine.

Actually, wait — there might be a double-read issue. When you have `aria-describedby` pointing to an element, and that element also has `role="alert"`, when the content changes, it's announced via alert. When you move focus to the field, it's read via description. That's fine.

Let me keep `role="alert"`.

Now, let me reconsider whether I should validate on input as well as submit. The requirement only mentions on submit. I'll validate on submit only. But it might be nice to clear errors as you type. However, the requirement is specific: "On submit, validate all fields". Let me stick to submit-only validation to match requirements precisely. Actually, I could add live clearing but that might conflict with "nothing else happens" on invalid submit. Let me keep it simple and only validate on submit.

Hmm, but actually, let me reconsider. If I only validate on submit, and the user submits, sees errors, then fixes one field and resubmits, everything works. That's fine.

Let me reconsider the contrast for the input border `#595959` (mid-gray). Against white:
- #595959 = 89, 89, 89
- 89/255 = 0.349, ((0.349+0.055)/1.055)^2.4 = (0.3830)^2.4. ln(0.383) = -0.960, *2.4 = -2.304, exp = 0.0998
- Luminance = 0.0998 (all channels equal)
- Contrast = 1.05/(0.0998+0.05) = 1.05/0.1498 = 7.01

Good, #595959 has 7:1 contrast. That's a fine border color. Actually it's a bit dark for a border but acceptable. Let me maybe use a lighter border like #767676 which is a common accessible border color. #767676 = 118, 118, 118.
- 118/255 = 0.4627, ((0.4627+0.055)/1.055)^2.4 = (0.4907)^2.4. ln(0.4907) = -0.712, *2.4 = -1.709, exp = 0.181
- Contrast = 1.05/(0.181+0.05) = 1.05/0.231 = 4.54

Good, #767676 has 4.54:1. That's a nice accessible border. Let me use #767676 for the input border.

Now, the focus outline. I want it clearly visible. Let me use `outline: 3px solid #005fcc` with `outline-offset: 2px`. The blue #005fcc has 6.17:1 against white. Good. But when the input has a red border (invalid), the focus outline is still blue, which is fine.

Actually, let me reconsider — should the focus ring be a different color to distinguish from error? It doesn't matter much. Blue focus ring is standard. Let me keep it.

Let me reconsider the button text contrast. Button background #1a1a1a (near black), text white #ffffff. Contrast is very high. Good.

Now let me reconsider the overall design to make sure it's clean and accessible.

Let me also add `lang="en"` (already there).

Let me reconsider the title. The TODO title should be replaced with something meaningful like "Create your account".

Let me also think about the `autocomplete` attributes for good UX:
- name: `autocomplete="name"`
- email: `autocomplete="email"`
- password: `autocomplete="new-password"`
- confirm: `autocomplete="new-password"`

These are good for accessibility/UX and don't hurt.

Now, let me reconsider requirement 2: "Every field has an error element `<p id="<field id>-error">` referenced by the field's `aria-describedby`." So `aria-describedby="name-error"` etc. Good.

Let me reconsider: should the error `<p>` have `role="alert"`? The requirement doesn't say. But for accessibility (announcing errors), it's good. However, I want to make sure I don't introduce a violation. `role="alert"` is fine.

Actually, let me reconsider one thing about WCAG 3.3.1 Error Identification (Level A): "If input errors are automatically detected, the affected field or input is identified, and the error is identified in text." My implementation adds text messages, satisfying this. Good.

Also 3.3.4 Error Prevention (Level AA): "Submitting forms that could cause legal commitments or financial transactions... should provide a mechanism for review, correction, or cancellation." This is a sign-up form, not a financial transaction, so this doesn't strictly apply. But it's a "Create account" form. I think it's fine to not add a confirmation step. The requirement doesn't ask for it.

Let me now also reconsider: the requirement says the form uses `novalidate`. This disables native browser validation. Good, I handle validation in JS.

Now let me reconsider the "nothing else happens" part. On invalid submit, after focusing the first invalid field, nothing else should happen (no success message, no hiding form). My implementation returns after focusing. Good.

Let me also double check: when focusing the first invalid field, the error messages for all invalid fields should already be shown (since I validate all fields first). Yes, I call all validate functions, then focus. Good.

Let me reconsider the order of operations: I validate all fields (showing/hiding messages and setting aria-invalid), then if any invalid, focus first invalid. Good.

Now, one more consideration: the error message text. Let me make them clear and specific:
- name: "Please enter your full name."
- email: "Please enter a valid email address."
- password: "Password must be at least 8 characters and include at least one digit."
- confirm: "Passwords do not match."

These are good.

Let me finalize the files.

Actually, let me reconsider the success div visibility approach. I'll use CSS:
```css
#success {
  display: none;
}
#success.is-visible {
  display: block;
}
```

And in JS add class `is-visible`. But I also set `success.setAttribute('tabindex', '-1')` before focusing. Let me do that.

Wait, there's a subtlety: I set `form.style.display = 'none'` directly in JS. Alternatively, I could add a class. Using inline style is fine but let me use a class for cleanliness. Actually, let me hide the form via a class too. Hmm, but the form doesn't have a class. Let me just use `form.hidden = true` or `form.style.display = 'none'`. `form.hidden = true` adds the `hidden` attribute which hides it. That's clean. But then the CSS `#success.is-visible { display: block }` — when the class is removed it goes back to `display: none`. Good.

Actually, let me reconsider: `hidden` attribute sets `display: none` via UA stylesheet. So `form.hidden = true` works. Let me use that. Or I could add a class. Let me use a class for consistency and to avoid relying on the UA style. Actually `hidden` is perfectly standard. Let me use `form.hidden = true`.

Hmm, but if I want to be able to reset, class is easier. But the task doesn't require reset. Let me just hide it.

Let me use:
```js
form.hidden = true;
success.classList.add('is-visible');
```

And CSS:
```css
#success {
  display: none;
}
#success.is-visible {
  display: block;
}
```

Good.

Now let me reconsider: after showing success and hiding form, focus moves to success. I set tabindex -1 and focus. Good. This ensures screen reader users are notified.

Let me also make sure the success message has good contrast. It'll use the default text color #1a1a1a on white background. Good.

Let me reconsider whether the success div should be inside main. Yes, it's inside main. When form is hidden, the h1 remains and success shows below. That's fine. Actually, maybe I should consider hiding the h1 too? The requirement only says hide the form and show success. Let me keep h1 visible. It's fine.

Now let me write everything out cleanly.

Let me reconsider the CSS for `.error` min-height. When empty, I want to reserve space to avoid layout shift. When it has content, it shows normally. Let me set:
```css
.error {
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
}
.error:empty {
  min-height: 1.1em;
}
```

Hmm, but `min-height: 1.1em` on empty reserves space. Actually, an empty `<p>` has some height already (line-height). Let me just not worry too much; an empty paragraph has minimal height. Actually, to prevent layout jump, reserving space is nice but not required. Let me keep it simple without min-height, or add it. Let me add a subtle approach: I'll not add min-height to keep it simple. Actually, layout stability is a nice-to-have. Let me add it but carefully.

Actually, the concern is: when errors appear, the form grows, shifting the submit button. This is a minor UX issue. For accessibility it's not a violation. Let me add min-height to reserve space so the button doesn't jump. Let me do:
```css
.error {
  margin: 0;
  margin-top: 0.125rem;
  color: var(--color-error);
  font-size: 0.95rem;
  min-height: 1.2em;
}
```
This reserves space always (even when empty), so the layout is stable. Good.

Wait, but if I reserve space always, then even valid fields have the gap. That's fine and consistent. Good.

Let me finalize.

Let me reconsider the input font size. WCAG 2.5.8 Target Size (Minimum) (Level AA) requires target size of at least 24x24 CSS pixels for click/tap targets. My inputs have padding that makes them taller than 24px, and the button too. Let me make sure the button is at least 24px tall. `padding: 0.75rem 1.5rem` with font-size 1rem (16px) gives height around 16 + 2*12 = 40px. Good, well above 24px. Inputs similar. Good.

Actually, WCAG 2.5.8 was added in 2.2. The task says WCAG 2 A/AA. 2.2 criteria might be included. Let me ensure targets are >= 24px. They are. Good.

Let me also make sure the label is clearly associated. Using `<label for="name">` and `<input id="name">`. Good. Also the label is visually above the input (flex column). Good.

Now, one more: the `<p>` elements with `role="alert"` — when empty, screen readers won't announce anything. Good.

Let me also reconsider: should I use `aria-live` on the error or `role="alert"`? `role="alert"` is equivalent to `aria-live="assertive"` + `aria-atomic="true"`. For form errors submitted by the user, assertive is appropriate because it interrupts to tell them about the error. Good.

Alright, let me also reconsider whether there's an issue with `role="alert"` and the element being `display`-related. No issue.

Let me write the final files.

Actually, let me reconsider the color for error text once more. I want it clearly distinguishable and accessible. #7a1f1f (deep red) is good. But some might argue a red-only indicator is problematic for colorblind users (WCAG 1.4.1). But since we have text messages, the error is conveyed by text, not just color. Good. The red border is a supplementary indicator. That's fine.

Let me also add a visual indicator that's not just color — the text message itself. Good.

Let me write it all out.

One more reconsideration on the success message format: "Welcome, <trimmed name>!" — e.g., "Welcome, Ada Lovelace!". So it's `Welcome, ` + trimmed name + `!`. My JS: `'Welcome, ' + displayName + '!'`. Good.

Let me finalize.

For the HTML, let me make sure the success div is present but hidden initially. I'll put placeholder text "Welcome, !" so it has content but it's hidden. Actually, let me leave it with placeholder so the structure is clear, and JS will overwrite it. Or I could leave it empty. Let me put "Welcome, !" as placeholder. It's hidden anyway.

Hmm, actually, if I put "Welcome, !" and it's hidden, that's fine. But let me reconsider — is there any chance it becomes visible with wrong text? No, because I set textContent before adding the visible class. Actually, order matters: I set textContent first, then add class. So it's never shown with wrong text. Good.

Let me write the final versions.

Let me reconsider the button type. `<button type="submit">Create account</button>`. Good.

Let me also double-check: the form has `novalidate`. Good.

Now, let me reconsider: should I prevent the default and handle it. Yes, `event.preventDefault()`. Good. Requirement 6 satisfied.

Let me also make sure I don't have any external resources. All inline. Good.

Let me write out the final files.

Actually, let me reconsider the focus visibility requirement 2.4.7 Focus Visible (AA). I use `outline: 3px solid` with offset. Good. But I should make sure the default focus isn't removed. I only add custom outlines, and I use `:focus`, not `:focus { outline: none }`. Good. Actually I should make sure I don't accidentally set outline none anywhere. I don't.

Wait, I should double check: I have `input:focus` and `button:focus` with outlines. But what about the success div focus? When I focus it, it gets default focus outline (or none). Let me add a focus style for it too, or set tabindex and it'll show default. Actually, let me add a focus outline for #success as well for consistency. Or it's fine with default. Let me add one to be safe.

Actually, since #success gets tabindex -1 and is focusable, let me add a focus style:
```css
#success:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}
```

Good.

Let me finalize all files now.

Let me reconsider the overall structure once more and write clean code.

HTML:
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
        <p id="name-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status">Welcome, !</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

CSS:
```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #767676;
  --color-error: #7a1f1f;
  --color-focus: #005fcc;
  --color-btn-bg: #1a1a1a;
  --color-btn-text: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 42rem;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--color-text);
  background: var(--color-bg);
  line-height: 1.5;
}

main {
  margin-top: 1rem;
}

h1 {
  font-size: 1.625rem;
  margin: 0 0 1.25rem;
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
  padding: 0.625rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: #fff;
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
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
  min-height: 1.2em;
}

button {
  align-self: flex-start;
  padding: 0.75rem 1.5rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-btn-text);
  background: var(--color-btn-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  display: none;
}

#success.is-visible {
  display: block;
}

#success:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}
```

Wait, `body { margin: 0 auto; }` doesn't do anything meaningful without a max-width constraint that centers. Actually with max-width and margin auto, it centers horizontally. But padding is on body. Let me simplify: just `padding: 1.5rem;`. Centering isn't required. Let me remove margin auto. Actually it doesn't hurt. Let me keep it clean:

```css
body {
  padding: 1.5rem;
  ...
}
```

Let me remove the margin auto.

Now the JS:
```js
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var success = document.getElementById('success');

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function getError(id) {
    return document.getElementById(id + '-error');
  }

  function setError(id, message) {
    var input = document.getElementById(id);
    input.setAttribute('aria-invalid', 'true');
    getError(id).textContent = message;
  }

  function clearError(id) {
    document.getElementById(id).setAttribute('aria-invalid', 'false');
    getError(id).textContent = '';
  }

  function validateName() {
    var value = nameInput.value.trim();
    if (value === '') {
      setError('name', 'Please enter your full name.');
      return false;
    }
    clearError('name');
    return true;
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!emailPattern.test(value)) {
      setError('email', 'Please enter a valid email address.');
      return false;
    }
    clearError('email');
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8 || !/\d/.test(value)) {
      setError('password', 'Password must be at least 8 characters and include at least one digit.');
      return false;
    }
    clearError('password');
    return true;
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === '' || value !== passwordInput.value) {
      setError('confirm', 'Passwords do not match.');
      return false;
    }
    clearError('confirm');
    return true;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var nameValid = validateName();
    var emailValid = validateEmail();
    var passwordValid = validatePassword();
    var confirmValid = validateConfirm();

    if (!nameValid || !emailValid || !passwordValid || !confirmValid) {
      if (!nameValid) {
        nameInput.focus();
      } else if (!emailValid) {
        emailInput.focus();
      } else if (!passwordValid) {
        passwordInput.focus();
      } else {
        confirmInput.focus();
      }
      return;
    }

    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('is-visible');
    form.hidden = true;
    success.setAttribute('tabindex', '-1');
    success.focus();
  });
})();
```

This looks good. Let me double-check the focus order logic once more. If name is invalid, focus name. Else if email invalid, focus email. Else if password invalid, focus password. Else (confirm invalid), focus confirm. Since we only reach here if at least one is invalid, and name/email/password are valid, then confirm must be invalid. So focus confirm. Correct.

Now, let me reconsider: the requirement says "keyboard focus moves to the FIRST invalid field (in the order above)". My logic finds the first invalid in order name, email, password, confirm. Correct.

Let me reconsider requirement 4: "an invalid field gets `aria-invalid="true"` and a non-empty message in its error element; a valid field has no `aria-invalid="true"` and an empty error element". My setError sets aria-invalid true and message. My clearError sets aria-invalid false and empty message. Good. Note: "no `aria-invalid="true"`" — setting to "false" satisfies "no aria-invalid=true". Good.

Now, requirement 5: "When all fields are valid: the form is hidden, and `<div id="success" role="status">` becomes visible with the text `Welcome, <trimmed name>!`". My code does this. Good.

Let me reconsider: is there any issue with `form.hidden = true`? The `hidden` attribute hides the element. Yes. Good.

Let me reconsider the success div `role="status"`. It's a live region. When text changes and it becomes visible, screen readers announce it. Good. Actually, `role="status"` implies `aria-live="polite"`. It announces the new text when it changes. Good. But since I also focus it, the user (screen reader) will encounter it. Good.

Now, let me reconsider potential issue: When the form is submitted successfully and I hide it and show success, the success div gets focus. But the success div was previously `display: none`, so it wasn't in the tab order. When I add tabindex -1 and it becomes visible, focusing it works. Good.

Let me reconsider: is there a concern that `role="status"` with `display: none` then block works for live regions? Yes, live regions work regardless of display, and showing it + focusing ensures notification.

Alright. Let me also reconsider whether I need `aria-live` explicitly. `role="status"` provides it. Good.

Let me reconsider the contrast of the focus outline against the input border. The focus outline is blue #005fcc, offset 2px from the border. It's clearly visible against white background. Good.

Now let me reconsider one potential WCAG issue: 1.4.11 Non-text Contrast (AA). The error indicator (red border) must have 3:1 contrast against adjacent colors (white background). #7a1f1f has ~10:1. Good. The input border #767676 has 4.54:1 (but that's a text-level requirement? No, borders are non-text, need 3:1). #767676 has 4.54:1 > 3:1. Good. Actually, borders might be considered as needing 3:1 against adjacent UI components. #767676 vs white = 4.54:1. Good.

Actually wait, let me reconsider. 1.4.11 applies to visual presentation of boundaries and objects. A border around an input is a "boundary". It needs 3:1 contrast against adjacent colors. #767676 vs white bg = 4.54:1. Good.

The focus outline #005fcc vs white = 6.17:1 > 3:1. Good.

Alright, I'm confident. Let me also make sure the button has sufficient contrast: white text on #1a1a1a bg. #1a1a1a = 26,26,26. Luminance: 26/255=0.102, ((0.102+0.055)/1.055)^2.4 = (0.1488)^2.4. ln(0.1488)=-1.905, *2.4=-4.572, exp=0.01035. Contrast with white = 1.05/(0.01035+0.05)=1.05/0.06035=17.4. Great.

Now let me reconsider: should the page have a skip link or heading structure? Not required. The h1 is present. Good.

Let me reconsider the title. "Create your account" is good.

Let me reconsider whether I should add `autocomplete="new-password"` for confirm. Yes, both password and confirm should be new-password. Good.

Let me finalize. Let me also reconsider: the task says "Edit `index.html`, `style.css` and `app.js`." So I edit all three. Good.

Let me reconsider one more time the "nothing

Time is up. Stop thinking and write the final answer now.