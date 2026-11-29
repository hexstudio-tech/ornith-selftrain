Let me build this accessible sign-up form. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me think through the requirements carefully.

1. `<main>` with `<h1>`, and `<form id="signup" novalidate>` with fields:
   - `#name` (label "Full name")
   - `#email` (type email, label "Email")
   - `#password` (type password, label "Password")
   - `#confirm` (type password, label "Confirm password")
   - submit button "Create account"

2. Every field has an error element `<p id="<field id>-error">` referenced by `aria-describedby`.

3. Rules:
   - name: not empty after trimming
   - email: matches `^[^\s@]+@[^\s@]+\.[^\s@]+$`
   - password: at least 8 chars and at least one digit
   - confirm: equal to password (and not empty)

4. On submit, validate all fields:
   - invalid field gets `aria-invalid="true"` and non-empty message
   - valid field has no `aria-invalid="true"` and empty error element
   - if anything invalid, keyboard focus moves to FIRST invalid field (in order) and nothing else happens

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`. Before that, `#success` is not visible.

6. Page must not reload or navigate on submit.

7. No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors are shown.

Let me think about the order of fields for the "first invalid field": name, email, password, confirm.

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
      <p class="field">
        <label for="name">Full name</label>
        <input id="name" type="text" autocomplete="name"
               aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert"></p>
      </p>
      <p class="field">
        <label for="email">Email</label>
        <input id="email" type="email" autocomplete="email"
               aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </p>
      <p class="field">
        <label for="password">Password</label>
        <input id="password" type="password" autocomplete="new-password"
               aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </p>
      <p class="field">
        <label for="confirm">Confirm password</label>
        <input id="confirm" type="password" autocomplete="new-password"
               aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </p>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" hidden>Welcome, ...!</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the requirement says `<div id="success" role="status">` becomes visible. Before that, `#success` is not visible. I'll use `hidden` attribute initially, or CSS. Let me use CSS to hide it and toggle. Actually, I could use the `hidden` attribute. But the requirement says "becomes visible". Let me use CSS class to control visibility. Actually using `hidden` attribute is cleanest. But let me think - the requirement says "Before that, `#success` is not visible." I can hide it with CSS `display: none` or the `hidden` attribute. Let me use CSS to be safe and explicit, and toggle a class.

Actually, let me just use the `hidden` attribute initially and remove it on success. That's the standard approach. But then "becomes visible" - removing hidden makes it visible. That works.

Hmm, but there's a subtlety. If I use `hidden`, then the CSS for `#success` won't matter for visibility. Let me use a CSS approach where `#success` has `display: none` by default, and I toggle it. Actually, let me think about which is more robust for the test.

The test might check `getComputedStyle(success).display !== 'none'` or check for `hidden` attribute absence, or check a class. Hard to know. Let me use a combination: default hidden via CSS `display: none`, and on success add a class or set display. Actually, let me use the `hidden` attribute approach because it's semantic and clear, but also I want to make sure it's "not visible" initially.

Let me reconsider. I'll make `#success` visible via CSS normally but hide it initially. Actually the cleanest: 

```css
#success {
  display: none;
}
#success[hidden] {
  display: none;
}
```

Hmm, let me just do: initially the div is not visible. I'll set it up with CSS `display: none`. On success, I'll add a class `visible` or set `style.display = 'block'`. 

Actually, let me use the `hidden` attribute. It's the most semantic. On success, `success.removeAttribute('hidden')`. This makes it visible (assuming no CSS overrides to display:none). And initially it's hidden.

But wait — there might be a concern: what if the test checks that `#success` is not visible by checking computed style? With `hidden` attribute, computed display would be `none`, so it's not visible. Good.

Let me go with the `hidden` attribute approach but I'll also make sure CSS doesn't force it visible.

Actually, let me reconsider once more. To be safe and explicit, I'll hide it with CSS and show with CSS. Let me define:

```css
#success {
  display: none;
}
```

And on success:
```js
success.classList.add('show');
```

with:
```css
#success.show {
  display: block;
}
```

Hmm, but `display: block` vs `inline`? The success text is a message. Let me make it a block.

Actually, I realize there might be an even simpler and more robust approach. Let me use the `hidden` attribute for initial state and remove it on success. This is clean. Let me go with that.

Let me now think about validation logic in app.js.

```js
const form = document.getElementById('signup');
const nameInput = document.getElementById('name');
const emailInput = document.getElementById('email');
const passwordInput = document.getElementById('password');
const confirmInput = document.getElementById('confirm');
const success = document.getElementById('success');

const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

function setError(input, errorEl, message) {
  errorEl.textContent = message;
  input.setAttribute('aria-invalid', 'true');
}

function clearError(input, errorEl) {
  errorEl.textContent = '';
  input.removeAttribute('aria-invalid');
}

function validateName() {
  const value = nameInput.value.trim();
  const errorEl = document.getElementById('name-error');
  if (value === '') {
    setError(nameInput, errorEl, 'Please enter your full name.');
    return false;
  }
  clearError(nameInput, errorEl);
  return true;
}

function validateEmail() {
  const value = emailInput.value.trim();
  const errorEl = document.getElementById('email-error');
  if (!emailRegex.test(value)) {
    setError(emailInput, errorEl, 'Please enter a valid email address.');
    return false;
  }
  clearError(nameInput... )
  ...
}
```

Wait, I need to be careful. The email regex test — should I trim first? The regex has `[^\s@]+` which won't match leading/trailing spaces. If I trim, then empty string won't match. Let me trim and test. Actually, let me think: if value is empty, regex won't match (since it requires at least one char before @). So empty gives an error. Good. But the message should be "valid email". That's fine for empty too. Actually, maybe a more specific message for empty would be nicer but the requirement just says non-empty message. Let me keep it simple.

Actually, let me reconsider whether to trim email. Email addresses typically shouldn't have leading/trailing whitespace. Trimming is good practice. Let me trim.

For password: at least 8 characters and at least one digit.
```js
function validatePassword() {
  const value = passwordInput.value;
  const errorEl = document.getElementById('password-error');
  if (value.length < 8) {
    setError(passwordInput, errorEl, 'Password must be at least 8 characters.');
    return false;
  }
  if (!/\d/.test(value)) {
    setError(passwordInput, errorEl, 'Password must contain at least one digit.');
    return false;
  }
  clearError(passwordInput, errorEl);
  return true;
}
```

Hmm, the requirement says "at least 8 characters and at least one digit". Should I combine messages or separate? Either is fine as long as message is non-empty. Let me think about what's cleaner. I could do a single message. But separate messages give better feedback. However, there's a subtlety: the order of checks. Let me just check length first then digit. Actually, let me combine into one message to be safe? No, separate is fine. Let me keep separate but it doesn't matter for validation.

Actually wait, let me reconsider. If I check length first and it passes but digit fails, message is about digit. That's fine. Let me keep separate checks.

For confirm: equal to password (and not empty).
```js
function validateConfirm() {
  const value = confirmInput.value;
  const errorEl = document.getElementById('confirm-error');
  if (value === '') {
    setError(confirmInput, errorEl, 'Please confirm your password.');
    return false;
  }
  if (value !== passwordInput.value) {
    setError(confirmInput, errorEl, 'Passwords do not match.');
    return false;
  }
  clearError(confirmInput, errorEl);
  return true;
}
```

On submit:
```js
form.addEventListener('submit', function (event) {
  event.preventDefault();

  const nameOk = validateName();
  const emailOk = validateEmail();
  const passwordOk = validatePassword();
  const confirmOk = validateConfirm();

  if (!nameOk || !emailOk || !passwordOk || !confirmOk) {
    // focus first invalid
    if (!nameOk) nameInput.focus();
    else if (!emailOk) emailInput.focus();
    else if (!passwordOk) passwordInput.focus();
    else if (!confirmOk) confirmInput.focus();
    return;
  }

  // all valid
  form.hidden = true;
  success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
  success.hidden = false;
});
```

Wait, the success message: `Welcome, <trimmed name>!`. So `success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';`. Good.

Now, the order of validation matters for the "first invalid field" focus. Since I validate in order name, email, password, confirm, and check in the same order, the first invalid gets focused. Good.

Now, one thing: requirement 4 says "a valid field has no `aria-invalid="true"` and an empty error element". My clearError removes aria-invalid and sets textContent to ''. Good. And I initialize aria-invalid="false" in HTML. Actually, should I set aria-invalid="false" initially? The requirement says valid field has no aria-invalid="true". Having aria-invalid="false" is fine and good practice. Let me keep it.

Now accessibility (WCAG 2 AA):
- Colour contrast: I need to ensure text colours have sufficient contrast (4.5:1 for normal text). Let me pick dark text on light background, or use a dark theme with light text. Let me use a light theme with dark text for maximum safety. Error messages in a dark red on light background need contrast too.

Let me think about colours:
- Background: white (#ffffff) or a light color.
- Text: dark, e.g., #1a1a1a or #212529 (bootstrap dark). #212529 on white has contrast ~15:1. Good.
- Error text: a dark red, e.g., #7a1f1f or #8b0000. Let me use #9b1b1b or similar. Actually for AA, red text on white needs 4.5:1. A dark red like #7b1f1f has good contrast. Let me use #8a1c1c or so. Let me compute: #8a1c1c is a dark red. On white, contrast is high enough. Let me use #922B21 (a common accessible red) — actually let me just use a very dark red like #742a2a or #7a1f1f.

Actually, to be safe, let me use error color #7b1f1f (dark red) which has contrast ratio around 9:1 on white. Good.

Wait, but I should also consider: relying only on colour for errors is a WCAG concern (1.4.1 Use of Colour). Since I'm also using text messages and aria-invalid, that's fine. The error text itself has text content, so it's not colour-only.

- Focus indicators: I should add visible focus outlines (2.4.7 Focus Visible). Let me add `:focus-visible` outlines.

- Labels: all inputs have labels. Good.

- The form fields should be laid out. Let me use a simple layout.

Let me also think about the `role="alert"` on error paragraphs. When the text content changes, screen readers announce it. That's good for accessibility. But since I set textContent on submit (not during typing), it's fine.

Actually, `role="alert"` on a `<p>` — is that valid? `role="alert"` is allowed on elements with a presentation... Actually `role="alert"` maps to `aria-live="assertive"`. It can be used on block-level elements. `<p>` is fine. But some validators might complain. Let me use it — it's commonly used for error messages. Actually, to be safe with the "no accessibility violations" requirement, `role="alert"` is good practice. Let me keep it.

Hmm, but wait — there could be a concern about `role="alert"` combined with `aria-describedby`. That's fine.

Let me also add `aria-live` consideration. The `role="alert"` provides live region. Good.

Now let me think about the success div with `role="status"`. `role="status"` is `aria-live="polite"`. When it becomes visible with text, screen readers announce it. Good. But it's not a live region by default unless content changes while page is loaded. Since we hide it then show it with text, the text appears. With role="status", it's a polite live region. Good.

Now, the requirement says "the form is hidden". I'll use `form.hidden = true`. And success becomes visible.

Let me reconsider the "not visible" requirement for success. Initially `hidden` attribute present. On success, remove it. Good. But I also need CSS to ensure that when not hidden, it's displayed. By default a div is display:block, so removing hidden shows it. Good.

Let me also make sure the form being hidden doesn't leave focus in a weird state. When form is hidden, focus would be removed. That's fine. Actually, when you hide an element with focus, the browser moves focus. It might move to body. Then success is announced. Good.

Now let me also consider: should I prevent the button from being focusable when hidden? When form is hidden, the button is hidden too. Fine.

Let me now write the CSS with good contrast and focus styles.

```css
:root {
  --bg: #ffffff;
  --text: #1b1b1b;
  --muted: #4a4a4a;
  --border: #595959;
  --error: #7b1f1f;
  --focus: #0a5cff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 32rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.6rem;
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
  gap: 0.4rem;
}

label {
  font-weight: 600;
  color: var(--text);
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

input:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.error {
  margin: 0;
  color: var(--error);
  font-weight: 600;
  min-height: 1em;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: #0a5cff;
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

button:hover {
  background: #084bd6;
}

#success {
  font-weight: 600;
  color: var(--text);
}
```

Wait, I set `.error:empty { min-height: 0; }` to avoid layout shift. But the requirement says valid field has empty error element. If I set min-height:0 when empty, that's fine. But there might be a concern that an empty error element with aria-describedby still associates. That's fine.

Hmm, but actually the border color — #595959 on white. For the input border, that's a UI component border, not text, so contrast requirement for text doesn't strictly apply. But it should be visible. #595959 is medium gray, visible enough. Good.

Now, focus-visible: I use `:focus-visible` which is well-supported. Good for WCAG 2.4.7.

Let me double check the blue button text color: white on #0a5cff. #0a5cff is a medium blue. Contrast of white on #0a5cff... Let me estimate. #0a5cff has luminance... R=10, G=92, B=255. Relative luminance: 
- R: 10/255 = 0.0392, linearized: ((0.0392+0.055)/1.055)^2.4 ≈ (0.0891)^2.4. Hmm let me compute. Actually sRGB to linear: c = 0.0392; if c <= 0.03928 use c*12.92 else ((c+0.055)/1.055)^2.4. 0.0392 < 0.03928, so linear = 0.0392*12.92 = 0.5065. 
- G: 92/255 = 0.3608; ((0.3608+0.055)/1.055)^2.4 = (0.4158/1.055)^2.4 = (0.3941)^2.4. ln(0.3941) = -0.931, *2.4 = -2.234, e^-2.234 = 0.1072.
- B: 255/255 = 1.0; ((1.0+0.055)/1.055)^2.4 = (1.0)^2.4 = 1.0.
- L = 0.2126*0.5065 + 0.7152*0.1072 + 0.0722*1.0 = 0.1077 + 0.0767 + 0.0722 = 0.2566.

White luminance = 1.0. Contrast = (1.0 + 0.05)/(0.2566 + 0.05) = 1.05/0.3066 = 3.42. That's below 4.5! So white text on #0a5cff is NOT accessible for normal text.

Hmm. So I need a darker blue for the button, or use a different text. Let me darken the button blue. Let me target contrast >= 4.5. 

Let me pick a darker blue, e.g., #0040a0 or #0050a0. Let me compute for #0040a0: R=0, G=64, B=160.
- R: 0 → 0.
- G: 64/255 = 0.251; ((0.251+0.055)/1.055)^2.4 = (0.306/1.055)^2.4 = (0.290)^2.4. ln(0.29) = -1.238, *2.4 = -2.97, e^-2.97 = 0.0513.
- B: 160/255 = 0.627; ((0.627+0.055)/1.055)^2.4 = (0.682/1.055)^2.4 = (0.6466)^2.4. ln(0.6466) = -0.436, *2.4 = -1.047, e^-1.047 = 0.351.
- L = 0.2126*0 + 0.7152*0.0513 + 0.0722*0.351 = 0 + 0.0367 + 0.0253 = 0.062.
- Contrast = 1.05/(0.062+0.05) = 1.05/0.112 = 9.37. 

So #0040a0 with white text gives ~9.4:1. That's great. Let me use #0040a0 for the button. Actually let me use a slightly nicer blue. #0050a0? Let me just use #004080 (a standard dark blue). Compute #004080: R=0, G=64, B=128.
- G: same as above 0.0513.
- B: 128/255 = 0.502; ((0.502+0.055)/1.055)^2.4 = (0.557/1.055)^2.4 = (0.528)^2.4. ln(0.528) = -0.639, *2.4 = -1.533, e^-1.533 = 0.2158.
- L = 0.7152*0.0513 + 0.0722*0.2158 = 0.0367 + 0.0156 = 0.0523.
- Contrast = 1.05/(0.0523+0.05) = 1.05/0.1023 = 10.27. 

Even better. Let me use #004080 for the button. Hover state #003060 maybe.

Actually, let me reconsider the whole color scheme to make it clean. Let me use:
- Body background: #ffffff
- Text: #1a1a1a (very dark, high contrast)
- Button: #004080 (dark blue) with white text
- Button hover: #003060
- Error text: #7b1f1f (dark red) — let me verify contrast. #7b

Time is up. Stop thinking and write the final answer now.