Let me build the complete solution for this accessible sign-up form.

I need to create three files:
1. `index.html` - the HTML structure
2. `style.css` - the styling
3. `app.js` - the JavaScript validation logic

Let me think through each carefully.

### index.html

Requirements:
- `<main>` with `<h1>`
- `<form id="signup" novalidate>`
- Fields: `#name` (label "Full name"), `#email` (type email, label "Email"), `#password` (type password, label "Password"), `#confirm` (type password, label "Confirm password"), submit button "Create account"
- Each field has error element `<p id="<field id>-error">` referenced by `aria-describedby`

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
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error" />
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error" />
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error" />
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error" />
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>

    <div id="success" role="status" hidden>Welcome, Ada Lovelace!</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, I shouldn't hardcode "Welcome, Ada Lovelace!". The text should be `Welcome, <trimmed name>!`. Let me set it up so the JS fills it in. I'll leave the div with hidden and empty, then JS fills the text.

Actually, let me put the success div with the placeholder that gets filled. Let me keep it hidden initially.

### style.css

Requirements:
- No WCAG 2 A/AA violations, colour contrast included, including while errors are shown.

Let me use good contrast colors. I'll use a dark text on light background. For errors, use a dark red.

Let me think about contrast:
- Body background: white (#ffffff)
- Text: dark (#1a1a1a) - contrast ratio with white is very high
- Labels: dark
- Inputs: white background, dark border
- Error text: dark red (#b00020 or similar) on white - need good contrast. #b00020 on white has contrast ~6.5:1 which passes AA for normal text.

Actually let me use a very dark red like #a30000 or #9d0000 for good contrast. Let me compute.

#9d0000 = rgb(157, 0, 0). 
- R: 157/255 = 0.6157 → relative luminance
- Actually let me just pick a color that's known to have good contrast.

Dark red #8b0000 (rgb 139, 0, 0):
Luminance calculation:
- R: 139/255 = 0.5451
- G: 0
- B: 0

Linearize:
- R: ((0.5451 + 0.055)/1.055)^2.4 = (0.6001/1.055)^2.4 = (0.5688)^2.4
  ln(0.5688) = -0.5643, ×2.4 = -1.354, e^-1.354 = 0.2582
- G: 0
- B: 0

L = 0.2126 × 0.2582 + 0.7152 × 0 + 0.0722 × 0 = 0.0549

Contrast with white (L=1.0):
(1.0 + 0.05) / (0.0549 + 0.05) = 1.05 / 0.1049 = 10.0

So #8b0000 gives contrast ~10:1. 

Let me use #8b0000 for error text.

For the aria-invalid styling, I'll add a border color. Let me use a border that also has good contrast. A border of #8b0000 works.

Let me also make sure focus states are visible.

Let me write the CSS.

```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #4a4a4a;
  --color-border-focus: #1a1a1a;
  --color-error: #8b0000;
  --color-success-bg: #f0f8f0;
  --color-success-text: #12331a;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--color-bg);
  color: var(--color-text);
  font-size: 1.125rem;
  line-height: 1.5;
}

main {
  max-width: 40rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.75rem;
  margin-bottom: 1.5rem;
}

form {
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

label {
  font-weight: 600;
  color: var(--color-text);
}

input {
  padding: 0.75rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: var(--color-bg);
  border: 2px solid var(--color-border);
  border-radius: 6px;
}

input:focus {
  outline: 3px solid var(--color-border-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
  min-height: 1.2em;
}

.error:empty {
  min-height: 0;
  margin: 0;
}

button {
  padding: 0.875rem 1.25rem;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--color-bg);
  background: var(--color-error);
  border: 2px solid var(--color-error);
  border-radius: 6px;
  cursor: pointer;
}

button:hover {
  background: #700000;
  border-color: #700000;
}

button:focus {
  outline: 3px solid var(--color-border-focus);
  outline-offset: 2px;
}

#success {
  padding: 1.25rem;
  background: var(--color-success-bg);
  color: var(--color-success-text);
  border: 2px solid var(--color-success-text);
  border-radius: 8px;
  font-size: 1.25rem;
  font-weight: 600;
}

#success[hidden] {
  display: none;
}
```

Wait, I'm using `hidden` attribute on #success. The `hidden` attribute sets display:none by default in browsers. But I also have `#success[hidden] { display: none; }`. Actually the `hidden` attribute already does display:none. But to be safe and explicit, I'll keep it. Actually, the requirement says "Before that, #success is not visible." Using the `hidden` attribute achieves this.

But wait - the button color. #8b0000 is dark red. White text on #8b0000:
White L = 1.0, #8b0000 L = 0.0549 (computed above).
Contrast = 1.05 / 0.1049 = 10.0. Good, passes AA.

Hover color #700000 = rgb(112, 0, 0):
- R: 112/255 = 0.4392
- Linearize: ((0.4392+0.055)/1.055)^2.4 = (0.4942/1.055)^2.4 = (0.4685)^2.4
  ln(0.4685) = -0.7581, ×2.4 = -1.819, e^-1.819 = 0.1622
- L = 0.2126 × 0.1622 = 0.0345
Contrast with white = 1.05/(0.0345+0.05) = 1.05/0.0845 = 12.4. Good.

Success text #12331a on #f0f8f0:
#12331a = rgb(18, 51, 26)
- R: 18/255 = 0.0706 → linearize: ((0.0706+0.055)/1.055)^2.4 = (0.1256/1.055)^2.4 = (0.119)^2.4
  ln(0.119) = -2.128, ×2.4 = -5.108, e^-5.108 = 0.00605
- G: 51/255 = 0.2 → ((0.2+0.055)/1.055)^2.4 = (0.255/1.055)^2.4 = (0.2417)^2.4
  ln(0.2417) = -1.420, ×2.4 = -3.408, e^-3.408 = 0.0331
- B: 26/255 = 0.102 → ((0.102+0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4
  ln(0.1488) = -1.905, ×2.4 = -4.571, e^-4.571 = 0.01036
L = 0.2126×0.00605 + 0.7152×0.0331 + 0.0722×0.01036
  = 0.001286 + 0.02367 + 0.000748 = 0.0257

Background #f0f8f0 = rgb(240, 248, 240)
- R: 240/255 = 0.941 → ((0.941+0.055)/1.055)^2.4 = (0.996/1.055)^2.4 = (0.9441)^2.4
  ln(0.9441) = -0.0575, ×2.4 = -0.138, e^-0.138 = 0.871
- G: 248/255 = 0.9726 → ((0.9726+0.055)/1.055)^2.4 = (1.0276/1.055)^2.4 = (0.974)^2.4
  ln(0.974) = -0.0263, ×2.4 = -0.0632, e^-0.0632 = 0.9388
- B: 240/255 = 0.941 → 0.871
L = 0.2126×0.871 + 0.7152×0.9388 + 0.0722×0.871
  = 0.1852 + 0.6714 + 0.0629 = 0.9195

Contrast = (0.9195+0.05)/(0.0257+0.05) = 0.9695/0.0757 = 12.8. 

Now let me reconsider the success message. The requirement says the text should be `Welcome, <trimmed name>!`. I'll construct it in JS. Let me not hardcode the name.

Actually, I need to think about whether to use the `hidden` attribute or a CSS class to hide/show. Using `hidden` attribute is cleanest and accessible (it removes from accessibility tree when hidden). Let me use that.

### app.js

```js
const form = document.getElementById('signup');
const nameInput = document.getElementById('name');
const emailInput = document.getElementById('email');
const passwordInput = document.getElementById('password');
const confirmInput = document.getElementById('confirm');
const successDiv = document.getElementById('success');

const emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

function setError(fieldId, message) {
  const errorEl = document.getElementById(fieldId + '-error');
  const input = document.getElementById(fieldId);
  if (message) {
    errorEl.textContent = message;
    input.setAttribute('aria-invalid', 'true');
  } else {
    errorEl.textContent = '';
    input.removeAttribute('aria-invalid');
  }
}

function validateName() {
  const value = nameInput.value.trim();
  if (!value) {
    setError('name', 'Please enter your full name.');
    return false;
  }
  setError('name', '');
  return true;
}

function validateEmail() {
  const value = emailInput.value.trim();
  if (!emailPattern.test(value)) {
    setError('email', 'Please enter a valid email address.');
    return false;
  }
  setError('email', '');
  return true;
}

function validatePassword() {
  const value = passwordInput.value;
  const hasDigit = /\d/.test(value);
  if (value.length < 8 || !hasDigit) {
    setError('password', 'Password must be at least 8 characters and include at least one digit.');
    return false;
  }
  setError('password', '');
  return true;
}

function validateConfirm() {
  const value = confirmInput.value;
  if (!value || value !== passwordInput.value) {
    setError('confirm', 'Passwords must match.');
    return false;
  }
  setError('confirm', '');
  return true;
}

form.addEventListener('submit', function (event) {
  event.preventDefault();

  const isNameValid = validateName();
  const isEmailValid = validateEmail();
  const isPasswordValid = validatePassword();
  const isConfirmValid = validateConfirm();

  if (!isNameValid || !isEmailValid || !isPasswordValid || !isConfirmValid) {
    // Move focus to first invalid field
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
  successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
  successDiv.hidden = false;
  form.hidden = true;
});
```

Wait, I need to double check the requirement: "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens."

"nothing else happens" - meaning we don't show the success message. My code returns before showing success. Good.

Let me reconsider the order of validation. The requirement says fields in order: name, email, password, confirm. Validation order doesn't strictly matter for correctness but focus should go to first invalid in that order. My focus logic checks in order. Good.

Now, one consideration: the requirement says "a valid field has no aria-invalid='true' and an empty error element". My setError handles this.

Let me also think about whether the error elements should have `role="alert"`. Using role="alert" with aria-live makes screen readers announce the errors. This is good for accessibility. But I need to make sure the error elements exist. They do.

Actually, there's a subtlety. When using role="alert", the element should be in the DOM when errors are set for the alert to fire. Since they're always in the DOM (just empty), this works.

Let me also reconsider: should I add `aria-required`? The requirement doesn't explicitly ask for it, but it's good for accessibility. Let me add `aria-required="true"` to each input since they're all required.

Let me also think about the `<title>`. I'll set it to "Create your account".

Now let me reconsider the accessibility of the success message. `role="status"` with the `hidden` attribute. When shown, it should announce. I could add aria-live="polite". Let me add that.

Actually, for role="status", aria-live="polite" is appropriate. Let me add it.

Let me reconsider the error message role. role="alert" implies aria-live="assertive". That's fine for errors.

Let me also double-check: the requirement says "The page must not reload or navigate on submit." preventDefault handles this.

Let me also verify the input types:
- name: type text ✓
- email: type email ✓
- password: type password ✓
- confirm: type password ✓

Now, let me reconsider the CSS for the error min-height. When empty, I set min-height: 0. But there might be a slight jump. That's acceptable. Actually, to avoid layout shift, I could keep a min-height always. But the requirement says "empty error element" for valid fields. Having min-height:0 when empty is fine. Actually, let me keep a small min-height to reduce shift, but it's optional. I'll set min-height: 1.2em always for consistent layout, and when empty it just has no visible text but keeps space. Hmm, but that leaves empty space. Let me use the conditional approach.

Actually, let me reconsider. I'll keep min-height so there's no big jump, but it's a minor detail. Let me set:

```css
.error {
  margin: 0;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
}
```

And not worry too much about min-height. Actually, having consistent spacing is nicer UX. Let me keep min-height for the error area but reset when empty. I'll go with the conditional.

Let me reconsider whether I should show inline validation or only on submit. The requirement only asks for submit behavior. I'll keep it simple and only validate on submit. That satisfies all requirements.

Actually, let me reconsider one thing about focus management. The requirement says focus moves to the first invalid field. I've done that.

Let me also make sure I'm not leaving the success div visible initially. I use `hidden` attribute. Good.

Let me also think about the button - it's type="submit". Good.

One more thing: the requirement says "each with a visible `<label for=...>`". My labels are visible. Good.

Let me also verify aria-describedby points to the error element ids. Yes.

Let me finalize.

Actually, let me reconsider the heading. The requirement says a `<main>` with an `<h1>`. I have `<h1>Create your account</h1>`. Good.

Let me also add lang and proper structure.

Let me reconsider the color for input borders. #4a4a4a on white:
#4a4a4a = rgb(74, 74, 74)
- Each channel: 74/255 = 0.2902
- Linearize: ((0.2902+0.055)/1.055)^2.4 = (0.3452/1.055)^2.4 = (0.3272)^2.4
  ln(0.3272) = -1.117, ×2.4 = -2.681, e^-2.681 = 0.0685
- L = 0.0685 (all channels same)
Contrast with white = (1.0+0.05)/(0.0685+0.05) = 1.05/0.1185 = 8.86. Good for borders (though border contrast isn't strictly required for text, it's fine).

Focus outline: #1a1a1a, 3px solid. Good contrast.

Let me write the final files.

Actually, let me reconsider the success div initial state. I'll write:
```html
<div id="success" role="status" aria-live="polite" hidden></div>
```
And JS fills text and removes hidden.

Hmm, but there's a subtle issue: if I set textContent then hidden=false, the screen reader announces. Good.

Let me also think: should the success message include a period? The example is "Welcome, Ada Lovelace!" with exclamation. I'll match: `Welcome, ${name}!`.

Let me finalize all files.

Let me reconsider the CSS once more for completeness and make it clean.

I'll also add a small note: the `.error:empty` to hide spacing when empty.

Let me write it all out.

Actually, I realize I should double check: the requirement says confirm "equal to password (and not empty)". My validateConfirm checks `!value || value !== passwordInput.value`. Good.

Also password: "at least 8 characters and at least one digit". My check: `value.length < 8 || !hasDigit`. Good.

Let me also make sure email uses the exact pattern: `/^[^\s@]+@[^\s@]+\.[^\s@]+$/`. Good.

Now, final code.

Let me reconsider whether to include `autocomplete` attributes - they're good for accessibility/usability and not prohibited. I'll include them.

Let me write the final answer.

I want to double-check the contrast of label text and body text - both #1a1a1a on white, which is ~18:1. Excellent.

Let me also ensure the input text color has good contrast: #1a1a1a on white input. Good.

Let me finalize.

One more consideration: I should make sure the form fields have proper spacing and the page is responsive. My CSS uses max-width and flex column. Good.

Let me write everything.