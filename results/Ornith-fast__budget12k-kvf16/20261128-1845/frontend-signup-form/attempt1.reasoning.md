Let me build this accessible sign-up form. Let me carefully go through all the requirements.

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
   - if anything invalid, focus moves to FIRST invalid field and nothing else happens

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`. Before that, `#success` is not visible.

6. Page must not reload/navigate on submit.

7. No WCAG 2 A/AA violations (colour contrast included), while errors are shown.

Let me write the files.

index.html:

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
      <p class="field">
        <label for="name">Full name</label>
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert"></p>
      </p>
      <p class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" type="email" aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </p>
      ...
    </form>
    <div id="success" role="status" hidden>Welcome, ...!</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, I have a duplicate `type="email"`. Let me fix that.

Let me think about the structure carefully.

For the error elements, I'll use `role="alert"` so that when the message is set, screen readers announce it. Actually, `role="alert"` on an element that's already in the DOM but empty... the polite/assertive live region behavior. When content changes, it announces. That's fine.

Actually, let me reconsider. `role="alert"` requires the element to be hidden until content is present, OR the content to be added after. The spec says: "The alert role should be applied to an element that is either display:none or has a hidden attribute until the message contained therein begins to be presented to the user, at which point the element should be shown and the message announced."

So if I set the text content, it becomes visible. Initially empty. That's fine. When I set text, it announces. Good.

But there's a subtlety: for the "valid field has empty error element" - if I clear the text, role="alert" would announce the removal (empty). That's probably fine, or could be slightly annoying but not a violation.

Let me use `aria-live="polite"` instead? Actually `role="alert"` is equivalent to `aria-live="assertive"`. For validation errors, assertive is often recommended so the user hears them. Let me keep `role="alert"`.

Hmm, but the requirement says "No WCAG 2 A/AA accessibility violations". Using role="alert" is good practice. Let me keep it.

Actually, let me reconsider whether to include `aria-invalid` initially. The requirement says:
- valid field has no `aria-invalid="true"`. So initially (before submit), fields are technically "not yet validated". I'll set `aria-invalid="false"` initially, which is fine - it's not "true".

Let me think about the success div. It should be hidden initially. I'll use the `hidden` attribute. The requirement says "Before that, `#success` is not visible." Using `hidden` attribute makes it not visible. Good.

But wait - requirement 5 says: "the form is hidden, and `<div id="success" role="status">` becomes visible". So I need to hide the form and show success. I'll toggle the `hidden` attribute on both.

Let me also add styling so that the error messages are visible (colour contrast). Error text should have good contrast. Let me use a dark color for error text.

Now let me think about the focus management. On submit:
1. Validate all fields in order.
2. Collect invalid fields.
3. If any invalid, set aria-invalid and messages, move focus to first invalid field, preventDefault.
4. If all valid, hide form, show success.

Let me write the validation functions.

```javascript
const form = document.getElementById('signup');
const success = document.getElementById('success');

const fields = [
  { id: 'name', validate: validateName },
  { id: 'email', validate: validateEmail },
  { id: 'password', validate: validatePassword },
  { id: 'confirm', validate: validateConfirm },
];

function validateName(value) {
  if (value.trim() === '') return 'Please enter your full name.';
  return '';
}

function validateEmail(value) {
  const re = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  if (value.trim() === '') return 'Please enter your email address.';
  if (!re.test(value.trim())) return 'Please enter a valid email address.';
  return '';
}

function validatePassword(value) {
  if (value === '') return 'Please enter a password.';
  if (value.length < 8) return 'Password must be at least 8 characters.';
  if (!/\d/.test(value)) return 'Password must contain at least one digit.';
  return '';
}

function validateConfirm(value, password) {
  if (value === '') return 'Please confirm your password.';
  if (value !== password) return 'Passwords do not match.';
  return '';
}
```

Wait, the rules say:
- password: at least 8 characters and at least one digit.
- confirm: equal to password (and not empty).

For password, should I show an error if empty? The rule is "at least 8 characters and at least one digit". An empty password fails both. I'll show "Please enter a password." if empty, else check length and digit. That's reasonable.

Actually, let me reconsider. The requirement says the error element must be non-empty for invalid fields. So any invalid field must have a message. For empty password, it's invalid (fails 8 chars), so it needs a message. Good.

For confirm, "equal to password (and not empty)". If empty, invalid. Message needed. Good.

Now the submit handler:

```javascript
form.addEventListener('submit', function (event) {
  event.preventDefault();

  const nameValue = form.name.value;
  const emailValue = form.email.value;
  const passwordValue = form.password.value;
  const confirmValue = form.confirm.value;

  const results = [
    { id: 'name', message: validateName(nameValue) },
    { id: 'email', message: validateEmail(emailValue) },
    { id: 'password', message: validatePassword(passwordValue) },
    { id: 'confirm', message: validateConfirm(confirmValue, passwordValue) },
  ];

  let firstInvalid = null;
  results.forEach(function (result) {
    const errorEl = document.getElementById(result.id + '-error');
    const inputEl = document.getElementById(result.id);
    if (result.message) {
      inputEl.setAttribute('aria-invalid', 'true');
      errorEl.textContent = result.message;
      if (!firstInvalid) firstInvalid = inputEl;
    } else {
      inputEl.removeAttribute('aria-invalid');
      errorEl.textContent = '';
    }
  });

  if (firstInvalid) {
    firstInvalid.focus();
    return;
  }

  // All valid
  success.textContent = 'Welcome, ' + nameValue.trim() + '!';
  form.hidden = true;
  success.hidden = false;
});
```

Wait, there's a subtlety with `aria-invalid`. The requirement says "a valid field has no `aria-invalid="true"`". If I set `aria-invalid="false"` initially and then removeAttribute for valid, that's fine. But for consistency, maybe I should set `aria-invalid="false"` for valid ones. Actually "no aria-invalid=true" is satisfied by either removing it or setting it to false. Let me set it to false for valid to be explicit and consistent. Actually, removing it is cleaner. Hmm.

Let me think. Initially I set `aria-invalid="false"` in HTML. On validation:
- invalid: set to "true"
- valid: set to "false" (or remove)

I'll set to "false" to keep it consistent. Actually, let me removeAttribute for valid to make it truly "no aria-invalid=true" — but setting false also satisfies. Either works. Let me set aria-invalid="false" for valid ones for consistency and clarity.

Hmm, actually, thinking about it more — I'll keep it simple and set aria-invalid to "true" or "false".

Now, one concern: the error message for email. The requirement says email must match the regex. But what about empty email? If empty, it doesn't match the regex (well, empty string doesn't match `^[^\s@]+...`). So `re.test('')` is false. So it would show "Please enter a valid email address." That's acceptable but "Please enter your email address." is nicer. Both are fine. Let me keep the empty check for nicer UX. Actually, wait — is an empty email "invalid"? Yes. And it needs a non-empty message. Both messages work. I'll keep the empty check.

Hmm, but actually let me reconsider. Should I be strict about the regex only? The requirement says "email: matches regex". An empty value doesn't match, so it's invalid. I'll add a friendly empty message. That's fine and still satisfies "non-empty message in its error element".

Let me also think about real-time vs submit-only. The requirement only specifies submit behavior. I'll do submit-only validation to keep it simple and match requirements exactly. Actually, the requirement says "On submit, validate all fields". So submit-only is correct.

But wait — requirement 4 says "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." This means on submit, only validation happens; no per-field live validation. Good, submit-only.

Now let me think about the "first invalid field" ordering. The order is name, email, password, confirm. My results array is in that order, and I pick the first one with a message. Good.

Now CSS. I need good colour contrast. Let me use:
- Background: white or light
- Text: dark (#1a1a1a or similar)
- Error text: dark red (#b00020 or #a00020) on white — need contrast >= 4.5:1.

Let me check contrast for error color. #b30000 on white: Let me use a dark red like #7a0000 or #8b0000. Actually for text, I want high contrast. Let me use #a00020 (a common error red). Let me compute its luminance.

Actually, let me just use a clearly dark color for error text to ensure contrast. #7d0000 is very dark red. But that might look too dark. Let me use #a60000. Hmm.

Let me just pick colors and verify contrast:
- Body text: #1b1b1b on #ffffff. Contrast is very high (~18:1). Good.
- Error text: #b30000 on #ffffff. Let me compute. 

Relative luminance formula:
For each channel, normalize to [0,1], if <= 0.03928 then c/12.92 else ((c+0.055)/1.055)^2.4.

#b30000: R=0x b3 = 179 → 179/255 = 0.702, G=0, B=0.
R: ((0.702+0.055)/1.055)^2.4 = (0.757/1.055)^2.4 = (0.7176)^2.4.
ln(0.7176) = -0.3317, *2.4 = -0.796, e^-0.796 = 0.451.
So L_R ≈ 0.451.
G = 0, B = 0.
Luminance = 0.2126*0.451 + 0.7152*0 + 0.0722*0 = 0.0959.
White luminance = 1.0.
Contrast = (1.0 + 0.05) / (0.0959 + 0.05) = 1.05 / 0.1459 = 7.2. 

So #b30000 on white gives ~7.2:1, which is >= 4.5. Good. That's a nice error red.

Actually, let me double check #b30000. b3 = 179. 179/255 = 0.70197. Yes. Good.

Let me also make sure the input borders and focus states have good contrast. Focus indicator should be visible. Let me add a focus outline of at least 2px with good contrast, e.g., a dark blue #005fcc outline, or a black outline. Let me use a solid outline.

Actually, for focus visibility (WCAG 2.4.7 Focus Visible), the focus indicator must have at least 3:1 contrast against adjacent colors. Let me use a 2px outline with a distinct color. Let me use `outline: 3px solid #005fcc` with a slight offset. #005fcc on white: 
R=0, G=0x5f=95 → 0.3725, B=0xcc=204 → 0.8.
G: ((0.3725+0.055)/1.055)^2.4 = (0.4275/1.055)^2.4 = (0.4052)^2.4. ln(0.4052)=-0.9033*2.4=-2.168, e^-2.168=0.1144.
B: ((0.8+0.055)/1.055)^2.4 = (0.855/1.055)^2.4=(0.8104)^2.4. ln(0.8104)=-0.2102*2.4=-0.5045, e^-0.5045=0.6038.
L = 0.2126*0 + 0.7152*0.1144 + 0.0722*0.6038 = 0.0818 + 0.0436 = 0.1254.
Contrast vs white = 1.05/(0.1254+0.05) = 1.05/0.1754 = 5.99. Good, >3.

Let me also style the button with good contrast. Button background dark, text light. Let me use #005fcc background with white text. That gives good contrast.

Let me now write the CSS:

```css
:root {
  --color-text: #1b1b1b;
  --color-bg: #ffffff;
  --color-error: #b30000;
  --color-focus: #005fcc;
  --color-border: #767676;
  --color-button-bg: #005fcc;
  --color-button-text: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--color-text);
  background: var(--color-bg);
}

main {
  max-width: 40rem;
  margin: 0 auto;
  padding: 2rem 1.25rem 4rem;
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
}

input {
  font: inherit;
  padding: 0.6rem 0.75rem;
  border: 2px solid var(--color-border);
  border-radius: 4px;
  color: var(--color-text);
  background: var(--color-bg);
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 1px;
}

.error {
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
  min-height: 0;
}

.error:empty {
  min-height: 0;
}

button[type="submit"] {
  font: inherit;
  font-weight: 600;
  padding: 0.7rem 1.25rem;
  width: fit-content;
  color: var(--color-button-text);
  background: var(--color-button-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button[type="submit"]:hover {
  background: #004a9e;
}

button[type="submit"]:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  font-weight: 600;
  color: var(--color-text);
}
```

Wait, I should double check the border color #767676 for inputs. That's for the border, not text, so it doesn't need 4.5:1 for text. But it's fine.

Let me reconsider the error message min-height. When empty, I don't want layout shift, but the requirement doesn't require it. I'll leave it simple. Actually, having min-height might cause the error region to always take space. Let me not add min-height to avoid unnecessary complexity. Actually it doesn't matter. Let me remove min-height.

Hmm, but actually there might be a concern: when the error message is empty, the `role="alert"` element is empty. That's fine.

Now, one thing about the `hidden` attribute and the success div. When hidden via the `hidden` attribute, it's `display: none`. Good. I toggle `success.hidden = false` to show it. And `form.hidden = true` to hide the form.

Let me reconsider requirement 5: "the form is hidden, and `<div id="success" role="status">` becomes visible with the text `Welcome, <trimmed name>!`". So I set the text and toggle visibility. Good.

Also "Before that, `#success` is not visible." Initially it has `hidden` attribute. Good.

Now let me reconsider the structure of the HTML. I need `<main>`, `<h1>`, `<form id="signup" novalidate>`. Each field has a `<label for=...>`. Error elements referenced by aria-describedby.

Let me write clean HTML:

```html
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

  <div id="success" role="status" hidden></div>
</main>
```

The script tag is already at the bottom of body in the template. Good.

Now, one consideration: the success div has `role="status"` which is a polite live region. When I set its text, it will be announced politely. That's appropriate for a status message. Good.

Let me double-check: does the success message need to be announced? The requirement says it "becomes visible with the text". Using role="status" means when content is added, screen readers announce it. That's good accessibility. But I set text before removing hidden. Order: I set success.textContent then success.hidden = false. Actually, for live regions, the timing of content change vs visibility matters. Setting textContent then unhidden should work. But to be safe, maybe set hidden=false first, then textContent? Actually for role="status" (polite), the user agent queues the change and announces when it can. Let me set textContent first, then remove hidden. Hmm, actually the common pattern is to add content then show. Let me think.

For assertive (role="alert"), the content should be added when the region is visible or it will be announced immediately. For polite (role="status"), it's queued. 

Actually, the safest approach: set the text content, then remove the hidden attribute. When the element becomes visible with content, screen readers announce it. Let me do that order: set text, then unhide. That's what I have.

Actually, let me reconsider. There's a known pattern issue: if you set content while the element is display:none (via hidden attribute), some screen readers won't announce it because the change happened while hidden. To be safe, remove hidden first, then set content. Let me do:

```javascript
success.hidden = false;
success.textContent = 'Welcome, ' + nameValue.trim() + '!';
```

Hmm, but the requirement says "the form is hidden, and success becomes visible with the text". Order of operations between hiding form and showing success doesn't strictly matter. Let me remove success hidden first, then set content, so the screen reader announces it. Actually, let me reconsider — for role="status", polite live region, even if content is set while hidden, when it becomes visible the SR may announce. But to be safe, set content after unhidden.

Wait, but if I set success.hidden = false first (making it visible but empty), then set textContent, the change from empty to text happens while visible → announced. Good. Let me do that.

Actually, I realize I should double check: is it problematic to have the success div be empty initially with `hidden`? No. It's fine.

Let me reconsider whether to hide the form or just the form content. Requirement 5: "the form is hidden". So hide the whole `<form>`. I'll set `form.hidden = true`. Good.

Now let me reconsider the focus management more carefully. Requirement 4: "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." 

"nothing else happens" — meaning don't show success, don't do anything else. Just move focus. My code does that (returns after focusing). Good.

Also, when moving focus, I should make sure the field is focusable. Inputs are focusable. Good.

Now, let me reconsider: should validation happen on every submit even if some fields were previously invalid? Yes, each submit re-validates all. My code does that. Good.

Let me also handle the case where the user submits and all valid — focus. The requirement doesn't specify focus on success. I'll leave focus where it is, or maybe move it to success. Since success has role="status", it'll be announced. I won't move focus (moving focus to a status region isn't standard). Actually, I could leave it. Fine.

Let me now also reconsider the `aria-invalid` handling. Initially all false. On submit:
- For each field, if invalid → aria-invalid="true" + message; if valid → aria-invalid="false" (or remove). 

I'll set aria-invalid="false" for valid ones. Let me use setAttribute('aria-invalid', 'false').

Actually, requirement says "a valid field has no aria-invalid=true". Setting to "false" satisfies this. Good.

Let me finalize the JS:

```javascript
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName(value) {
    return value.trim() === '' ? 'Please enter your full name.' : '';
  }

  function validateEmail(value) {
    var trimmed = value.trim();
    if (trimmed === '') return 'Please enter your email address.';
    if (!EMAIL_RE.test(trimmed)) return 'Please enter a valid email address.';
    return '';
  }

  function validatePassword(value) {
    if (value === '') return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters long.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function validateConfirm(value, password) {
    if (value === '') return 'Please confirm your password.';
    if (value !== password) return 'Passwords do not match.';
    return '';
  }

  var rules = [
    { id: 'name', validate: validateName },
    { id: 'email', validate: validateEmail },
    { id: 'password', validate: validatePassword },
    { id: 'confirm', validate: validateConfirm }
  ];

  function setMessage(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      error.textContent = message;
    } else {
      input.setAttribute('aria-invalid', 'false');
      error.textContent = '';
    }
    return message;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var nameValue = form.elements['name'].value;
    var emailValue = form.elements['email'].value;
    var passwordValue = form.elements['password'].value;
    var confirmValue = form.elements['confirm'].value;

    var messages = [
      setMessage('name', validateName(nameValue)),
      setMessage('email', validateEmail(emailValue)),
      setMessage('password', validatePassword(passwordValue)),
      setMessage('confirm', validateConfirm(confirmValue, passwordValue))
    ];

    var firstInvalidIndex = messages.indexOf('');
    // indexOf('') returns first empty; but empty means valid. Need first non-empty.
    ...
  });
})();
```

Wait, I need the first index with a non-empty message. Let me find it:

```javascript
var firstInvalid = null;
for (var i = 0; i < rules.length; i++) {
  if (messages[i]) {
    firstInvalid = document.getElementById(rules[i].id);
    break;
  }
}

if (firstInvalid) {
  firstInvalid.focus();
  return;
}

// All valid
success.hidden = false;
success.textContent = 'Welcome, ' + nameValue.trim() + '!';
form.hidden = true;
```

Let me restructure to compute messages first, then find first invalid.

Actually, my setMessage returns the message, so `messages` array holds messages in order. Let me find first non-empty:

```javascript
var firstInvalid = null;
for (var i = 0; i < messages.length; i++) {
  if (messages[i]) {
    firstInvalid = document.getElementById(rules[i].id);
    break;
  }
}
```

Good.

Let me reconsider using form.elements vs form.name etc. `form.elements['name']` is reliable. Let me use that. Actually `form.name` also works but could conflict. Let me use form.elements.

Now let me reconsider the `role="alert"` and empty content. When a field goes from invalid to valid (on a subsequent submit), I clear the text. role="alert" is assertive, so it would announce the empty message removal. That could be slightly odd (""). Actually, announcing empty might be silent or say nothing. It's not a violation. But to be safe, maybe I should use aria-live="polite" for errors, or just not use role="alert". 

Hmm. Actually, let me reconsider. The requirement is about no WCAG violations. role="alert" is fine. The emptying isn't a violation. But let me think about whether role="alert" on an element that's always in the DOM (not display:none) is valid. The spec says alert should be hidden until content present. My error elements are always visible (they're paragraph elements that show text). Wait — but they're always in the DOM and visible. If I use role="alert" and the element is always visible, that's technically against the "hidden until content" guidance. But in practice, it works fine and many use it this way.

Actually, the guidance is more about the announcement behavior. Let me reconsider. The WAI-ARIA spec for role="alert": "Note: The alert role should be applied to an element that is either display:none or has a hidden attribute until the message contained therein begins to be presented to the user, at which point the element should be shown and the message announced."

So strictly, role="alert" elements should be hidden until they have a message. My error paragraphs are always visible (with CSS showing them). Hmm. To strictly comply, I could hide empty error messages via CSS (`p.error:empty { display: none; }`) — but they're empty anyway so no visible content. Actually they have no content when empty, so they render as empty paragraphs (near zero height). So they're effectively not showing anything. That's fine.

But the "hidden until content" is about the live region behavior. If I want to be strict, I'd hide empty ones. But since they're empty paragraphs, they don't show visible text anyway. The live region will announce when content is added. This is a common and accepted pattern.

Actually, I realize there might be an even simpler and more correct approach: don't use role="alert", just use a plain <p> for errors, and rely on aria-describedby to associate them with inputs. When aria-invalid changes and the description updates... Actually aria-describedby associates the description text. When the description text changes, some SRs re-announce. But role="alert" ensures announcement on change.

Let me keep role="alert" — it's the recommended pattern for form error messages and is not a violation. Many accessibility guidelines recommend it.

Actually, let me reconsider once more. There's a subtle issue: if the error element always has role="alert" and is always in the DOM (not hidden), when the page loads and it's empty, no announcement. When user submits and it gets text, it announces. Good. When user corrects and submits again, it empties — announces removal (probably nothing or "empty"). Minor. Not a violation.

I'll keep role="alert". It's fine.

Now, let me also think: should I add `aria-live` to anything? The success div has role="status" which implies polite live region. Good.

Let me reconsider the color contrast for the whole page once more:
- Body text #1b1b1b on white: excellent.
- h1 same color: good.
- Labels #1b1b1b: good.
- Input text #1b1b1b on white: good.
- Error text #b30000 on white: ~7.2:1: good.
- Button text #ffffff on #005fcc: let me compute. Button bg #005fcc luminance ~0.1254 (computed earlier). White luminance 1.0. Contrast = 1.05/(0.1254+0.05) = 5.99:1: good.
- Button hover #004a9e: R=0, G=0x4a=74→0.29, B=0x9e=158→0.62. 
  G: ((0.29+0.055)/1.055)^2.4 = (0.345/1.055)^2.4=(0.327)^2.4. ln(0.327)=-1.117*2.4=-2.68, e^-2.68=0.0686.
  B: ((0.62+0.055)/1.055)^2.4=(0.675/1.055)^2.4=(0.640)^2.4. ln(0.64)=-0.446*2.4=-1.071, e^-1.071=0.3426.
  L = 0.7152*0.0686 + 0.0722*0.3426 = 0.04906 + 0.02474 = 0.0738.
  Contrast white = 1.05/(0.0738+0.05) = 1.05/0.1238 = 8.48:1: good.

Good.

Focus outline #005fcc 3px: contrast vs white ~6:1 > 3:1. Good.

Now, one more: the input border #767676. That's a gray border. For focus visibility, the focus outline is separate and has good contrast. The border itself doesn't need contrast since it's not text. Fine.

Let me also make sure the button has a clear pointer cursor and hover/focus states. Done.

Let me reconsider: should the success message also be announced? Yes, role="status" handles it. Good.

Now let me also double-check requirement 2: "Every field has an error element `<p id="<field id>-error">` referenced by the field's aria-describedby." My inputs have aria-describedby="name-error" etc., and the p elements have id="name-error". Good.

Requirement 1: labels with for matching input ids. Good.

Let me also verify the submit button text "Create account". Good.

Now, let me reconsider: requirement says the form has `novalidate`. Good, I have it.

Let me also think about whether I need `required` attributes. No, since I do custom validation. Adding required might trigger native validation, but novalidate disables that. I'll not add required to keep it clean, or I could add them for progressive enhancement. With novalidate, required is ignored by browser. I'll leave them off to avoid confusion. Actually, it doesn't matter. Let me leave them off.

Now let me reconsider the structure once more and write final files.

Actually, wait. Let me reconsider the `role="alert"` on error paragraphs and the empty state. There's a potential issue: an empty `<p role="alert">` that's always visible. When the page loads, nothing happens. Fine. But some validators might complain that role="alert" elements should be hidden. To be safe and strictly compliant, I could add CSS to hide empty error messages:

```css
.error:empty {
  display: none;
}
```

But they're already empty (no text), so they render with minimal height. Adding display:none removes even that minimal space. This also aligns with the "hidden until content" guidance for role="alert". Let me add it. Actually, if I hide empty errors, then when content appears they show. That's the ideal pattern. Let me add `:empty { display: none; }` — wait, but then the visible error only shows when it has content. That's good.

But hold on — if I use display:none on empty, and the element has role="alert", the pattern is exactly as the spec recommends. Good. Let me add it.

Hmm, but there's a subtlety: `:empty` matches elements with no children including no text. My error paragraphs start empty (just whitespace? No, `<p id="name-error" class="error" role="alert"></p>` has no whitespace between tags). So `:empty` matches. Good. When I set textContent, it's no longer empty. Good.

Let me add:
```css
.error:empty {
  display: none;
}
```

Actually, I want the error to be visible when it has a message. With this CSS, empty errors are hidden, non-empty shown. 

Now, let me reconsider: is there any issue with the field layout when errors are hidden? The `.field` has gap, so there's consistent spacing. When error is hidden, the input moves up slightly. Minor layout shift on submit. Acceptable.

Alright. Let me also reconsider whether I should show errors inline (next to field) — yes, that's what I'm doing.

Let me finalize.

One more consideration about requirement 4: "a valid field has no aria-invalid=true and an empty error element". My setMessage sets aria-invalid="false" and clears text for valid. "no aria-invalid=true" — aria-invalid="false" is not "true", so satisfied. Good. Empty error element — textContent=''. Good.

Let me write the final files.

Actually, let me reconsider the success message and the trimmed name. Requirement: "Welcome, <trimmed name>!" e.g. "Welcome, Ada Lovelace!". Since name is valid (non-empty after trim), nameValue.trim() gives the trimmed name. Good.

Let me also double check: what if name has leading/trailing spaces but is valid? We trim it for display. Good.

Now, let me write everything out.

Let me reconsider the JS approach for finding first invalid. I'll compute messages array and iterate.

Final app.js:

```javascript
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName(value) {
    return value.trim() === '' ? 'Please enter your full name.' : '';
  }

  function validateEmail(value) {
    var trimmed = value.trim();
    if (trimmed === '') return 'Please enter your email address.';
    if (!EMAIL_RE.test(trimmed)) return 'Please enter a valid email address.';
    return '';
  }

  function validatePassword(value) {
    if (value === '') return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters long.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function validateConfirm(value, password) {
    if (value === '') return 'Please confirm your password.';
    if (value !== password) return 'Passwords do not match.';
    return '';
  }

  var fields = [
    { id: 'name', validate: validateName },
    { id: 'email', validate: validateEmail },
    { id: 'password', validate: validatePassword },
    { id: 'confirm', validate: validateConfirm }
  ];

  function applyResult(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      error.textContent = message;
    } else {
      input.setAttribute('aria-invalid', 'false');
      error.textContent = '';
    }
    return message;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var values = {
      name: form.elements['name'].value,
      email: form.elements['email'].value,
      password: form.elements['password'].value,
      confirm: form.elements['confirm'].value
    };

    var messages = fields.map(function (field) {
      if (field.id === 'confirm') {
        return applyResult(field.id, field.validate(values.confirm, values.password));
      }
      return applyResult(field.id, field.validate(values[field.id]));
    });

    var firstInvalid = null;
    for (var i = 0; i < messages.length; i++) {
      if (messages[i]) {
        firstInvalid = document.getElementById(fields[i].id);
        break;
      }
    }

    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    success.hidden = false;
    success.textContent = 'Welcome, ' + values.name.trim() + '!';
    form.hidden = true;
  });
})();
```

This looks good. Let me double-check the `fields.map` with confirm needing password. Yes handled.

Now let me reconsider: the success div initially is empty and hidden. When shown, I set textContent. Good.

Wait, I set success.hidden = false first, then textContent. That ensures the SR announces the new content (since the region is visible when content changes). Good.

Let me reconsider requirement 5 wording: "the form is hidden, and `<div id="success" role="status">` becomes visible with the text". My code does both. Good.

Now, index.html. Let me write it.

Let me reconsider the title: "Create your account". Good.

Let me write final HTML:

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

    <div id="success" role="status" hidden></div>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

Good. The script is at the end of body, so DOM is loaded when app.js runs. Good.

Now style.css final. Let me refine.

Let me reconsider the button width. `width: fit-content` is fine in modern browsers. Alternatively `align-self: flex-start`. Since form is flex column, button would naturally size to content. Let me just not set width and let it be content-sized. Actually default button is content-sized. Let me remove width. But to be safe with flex, default button in flex column takes... buttons are inline-block-ish but in flex they stretch by default (align-items: stretch). So the button would stretch to full width. That's actually fine visually. But let me set `align-self: flex-start` to make it content-sized, or stretch. Either is fine. Let me make it content-sized for a cleaner look. I'll add `align-self: flex-start`.

Hmm, but full-width button is also common and fine. Let me keep it content-sized with align-self: flex-start. Actually, let me reconsider — a full-width submit button is very common and accessible. Either works. Let me go with content-sized via align-self: flex-start.

Let me finalize CSS:

```css
:root {
  --color-text: #1b1b1b;
  --color-bg: #ffffff;
  --color-error: #b30000;
  --color-focus: #005fcc;
  --color-border: #767676;
  --color-button-bg: #005fcc;
  --color-button-hover: #004a9e;
  --color-button-text: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--color-text);
  background: var(--color-bg);
}

main {
  max-width: 40rem;
  margin: 0 auto;
  padding: 2rem 1.25rem 4rem;
}

h1 {
  font-size: 1.75rem;
  line-height: 1.25;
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
  font: inherit;
  color: var(--color-text);
  background: var(--color-bg);
  padding: 0.6rem 0.75rem;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 1px;
}

.error {
  margin: 0;
  color: var(--color-error);
  font-weight: 600;
  font-size: 0.95rem;
}

.error:empty {
  display: none;
}

button[type="submit"] {
  font: inherit;
  font-weight: 600;
  color: var(--color-button-text);
  background: var(--color-button-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  padding: 0.7rem 1.25rem;
  cursor: pointer;
  align-self: flex-start;
}

button[type="submit"]:hover {
  background: var(--color-button-hover);
}

button[type="submit"]:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  font-weight: 600;
  font-size: 1.1rem;
  margin-top: 1.5rem;
  color: var(--color-text);
}
```

This looks complete. Let me double check contrast for #767676 border — it's not text so fine.

Let me verify the focus outline is visible against the input border. The outline is #005fcc, input background white. Good contrast.

Now let me reconsider: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors are shown." 

While errors shown: error text #b30000 on white ~7.2:1. Good. The inputs with aria-invalid=true still have readable text. Good.

I think this is complete. Let me also reconsider whether the success div being role="status" and hidden initially causes issues. role="status" is a polite live region. Hidden initially via `hidden` attribute. When shown with content, announced politely. Good.

Let me reconsider one thing: when I hide the form (form.hidden = true) and show success, is there anything about focus? The requirement doesn't specify. I leave focus on the submit button (which is now hidden). When a button is hidden (display:none), focus is removed automatically by browsers. So focus goes to body. That's fine. Actually, the success region has role="status" and will be announced. Good.

Hmm, actually when the button becomes display:none, the browser moves focus. It typically moves to body or the nearest focusable. Not a concern.

Let me also reconsider: should I add `autofocus` to the first field? Not required. Skip.

I think the solution is complete. Let me write out the three files.

Wait, let me reconsider the email validation and the regex once more. The requirement: email matches `^[^\s@]+@[^\s@]+\.[^\s@]+$`. I use exactly that regex on trimmed value. Good. Note: I test on trimmed value. The requirement says "matches regex" — testing trimmed is fine since leading/trailing spaces in email are usually not significant. Actually, to be strictly correct, should I test the raw value or trimmed? If the user enters " test@example.com ", trimmed is "test@example.com" which matches. Raw would have spaces and not match. I think trimming is more user-friendly and standard. But strictly, the requirement says "matches regex". Hmm. If a test submits "test@example.com" (no spaces), both work. If a test submits with spaces... unlikely. Let me test on the raw value to be strictly literal? Or trimmed?

Actually, let me reconsider. The name rule explicitly says "not empty after trimming", implying trimming

Time is up. Stop thinking and write the final answer now.