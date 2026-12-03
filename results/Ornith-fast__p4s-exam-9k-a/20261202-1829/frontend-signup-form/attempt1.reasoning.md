Let me build a complete accessible sign-up form. Let me carefully go through all the requirements.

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
   - if anything invalid, keyboard focus moves to FIRST invalid field in order, nothing else happens

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`

6. Page must not reload or navigate on submit.

7. No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors are shown.

Let me write the HTML.

For accessibility:
- Labels associated with fields via `for`/`id`
- `aria-describedby` on each field pointing to error element
- `aria-live` on error messages? The error elements are `<p>` with roles. Actually for the messages to be announced, they should have appropriate live region or be associated. Since they're referenced by aria-describedby, they're part of the field's accessible description. But when we set the text dynamically, screen readers may announce it. Let me add `aria-live` appropriately. Actually, let me think.

The requirement says each field has an error element referenced by `aria-describedby`. That's the main requirement. Let me make sure the error messages are announced. Since `aria-describedby` references the element, when the content changes, it's part of the description. Some screen readers announce changes to aria-describedby. To be safe, I could add `aria-live="polite"` to error elements, but that might cause double announcement since they're also described. Let me keep it simple but accessible.

Actually, for WCAG, the key things:
- Language of page (`lang="en"` - already there)
- Form inputs have labels (done via `for`/`id`)
- Error identification: WCAG 3.3.1 Error Identification - if an input fails validation, the input that failed is identified in text. We do this with the error message.
- Error suggestion: WCAG 3.3.3 Error Suggestion - for email (which is a defined format), provide suggestions. Our message could suggest a valid format.
- Focus management: WCAG 2.4.3 Focus Order - fields in logical order. And when submitting, focus to first invalid. Actually moving focus on submit is good UX.
- Colour contrast: error messages must have sufficient contrast. I'll use a dark color on light background.

Let me design the colours. I'll use a high-contrast palette. Text color dark, error colour dark red.

Let me pick:
- Background: #ffffff (white)
- Text: #1a1a1a (near black) - contrast ratio very high
- Error colour: #b00020 (dark red) on white - contrast ratio ~ 7:1, good. Actually let me check. #b00020 has luminance... Let me just use a clearly accessible dark red like #a4000f or #8b0000. #8b0000 (darkred) on white has contrast ~ 9:1. Good.
- Actually for text, let me use #a4000f which is a common accessible error red. Let me compute contrast of #a4000f on white.

Let me just use sufficiently dark colors. I'll use error text color #8b1a1a or similar. Let me be careful.

Let me use:
- Error message text: #7a0000 on white. 

Actually, let me compute. WCAG AA requires 4.5:1 for normal text.

#7a0000: R=0x7a=122, G=0, B=0.
Relative luminance: 
For each channel, normalize to [0,1], apply inverse companding.
R: 122/255 = 0.4784. Since > 0.03928, ((0.4784+0.055)/1.055)^2.4 = (0.5065)^2.4. 
ln(0.5065) = -0.6802, *2.4 = -1.6325, exp = 0.1955.
G: 0 → 0.
B: 0 → 0.
L = 0.2126*0.1955 + 0.7152*0 + 0.0722*0 = 0.04156.
White L = 1.0.
Contrast = (1.0 + 0.05)/(0.04156 + 0.05) = 1.05/0.09156 = 11.47. 

So #7a0000 on white is fine. Even #a4000f would be fine. Let me use #a4000f maybe for the border and #7a0000 for text. Actually let me keep it simple: use one color for error text and borders. I'll use #a4000f for borders and #7a0000 for text, or just use #8b0000 for both. Let me use #8b0000 (darkred) which has contrast ~11.

Let me verify #8b0000: R=0x8b=139. 139/255=0.5451. ((0.5451+0.055)/1.055)^2.4 = (0.5688)^2.4. ln(0.5688)=-0.5643, *2.4=-1.3543, exp=0.2581. L=0.2126*0.2581=0.05487. Contrast=(1.05)/(0.05487+0.05)=1.05/0.10487=10.01. Good.

I'll use #8b0000 for error text/borders.

Now let me think about the focus management. On submit:
1. Prevent default.
2. Validate all fields in order.
3. For each field, set aria-invalid and error message appropriately.
4. If any invalid, find first invalid field, focus it, return.
5. If all valid, hide form, show success.

Let me write the validation functions.

```js
const form = document.getElementById('signup');
const nameInput = document.getElementById('name');
const emailInput = document.getElementById('email');
const passwordInput = document.getElementById('password');
const confirmInput = document.getElementById('confirm');
const successDiv = document.getElementById('success');

const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

function showMessage(fieldId, message) {
  const el = document.getElementById(fieldId + '-error');
  el.textContent = message;
}

function clearMessage(fieldId) {
  const el = document.getElementById(fieldId + '-error');
  el.textContent = '';
}

function setInvalid(fieldId, message) {
  const input = document.getElementById(fieldId);
  input.setAttribute('aria-invalid', 'true');
  showMessage(fieldId, message);
}

function setValid(fieldId) {
  const input = document.getElementById(fieldId);
  input.removeAttribute('aria-invalid');
  clearMessage(fieldId);
}
```

Validation:

```js
function validateName() {
  const value = nameInput.value.trim();
  if (!value) {
    setInvalid('name', 'Please enter your full name.');
    return false;
  }
  setValid('name');
  return true;
}

function validateEmail() {
  const value = emailInput.value.trim();
  if (!emailRegex.test(value)) {
    setInvalid('email', 'Please enter a valid email address, e.g. name@example.com.');
    return false;
  }
  setValid('email');
  return true;
}

function validatePassword() {
  const value = passwordInput.value;
  if (value.length < 8) {
    setInvalid('password', 'Password must be at least 8 characters long.');
    return false;
  }
  if (!/\d/.test(value)) {
    setInvalid('password', 'Password must contain at least one digit.');
    return false;
  }
  setValid('password');
  return true;
}

function validateConfirm() {
  const value = confirmInput.value;
  if (!value) {
    setInvalid('confirm', 'Please confirm your password.');
    return false;
  }
  if (value !== passwordInput.value) {
    setInvalid('confirm', 'Passwords do not match.');
    return false;
  }
  setValid('confirm');
  return true;
}
```

Submit handler:

```js
form.addEventListener('submit', function(e) {
  e.preventDefault();
  const valid1 = validateName();
  const valid2 = validateEmail();
  const valid3 = validatePassword();
  const valid4 = validateConfirm();

  if (!valid1 || !valid2 || !valid3 || !valid4) {
    if (!valid1) nameInput.focus();
    else if (!valid2) emailInput.focus();
    else if (!valid3) passwordInput.focus();
    else confirmInput.focus();
    return;
  }

  // all valid
  form.hidden = true;
  successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
  successDiv.classList.add('is-visible');
});
```

Wait, requirement 5 says: "the form is hidden, and `<div id="success" role="status">` becomes visible". So I should hide the form. Using `form.hidden = true` sets the hidden attribute. That's fine. Or I could add a class. Let me use a class for CSS control, or the hidden attribute. Actually `hidden` attribute works with CSS `hidden { display: none }`. Let me use `form.hidden = true`.

For success visibility: "Before that, `#success` is not visible." So default CSS makes it hidden, and we add a class or remove hidden to show it. Let me use a class `.is-visible` that sets display. Or use the hidden attribute. Let me use `successDiv.hidden = false` and CSS. Actually, let me think about what's cleanest.

I'll make `#success` hidden by default via CSS (display: none) and show it with a class. Or use hidden attribute. Let me use the hidden attribute on success div and toggle it. But the requirement is that it "becomes visible". Let me use a class approach for clarity.

Actually, let me reconsider. The `role="status"` makes it a live region. When content changes, screen readers announce it. Good. So I should set the textContent which triggers the announcement.

Let me make success hidden by default:
```css
#success {
  display: none;
}
#success.is-visible {
  display: block;
}
```

And in JS: `successDiv.classList.add('is-visible')`.

Now, about the error messages being announced. Since they're referenced by aria-describedby, and we're changing their text. To ensure screen readers announce the change, I could add `aria-live="polite"` but that would double up with aria-describedby. Hmm. Actually, a common pattern is to use `aria-live` on the error element so that when the message updates, it's announced. But since it's also in aria-describedby, some browsers announce it via the description. 

Actually, let me reconsider. The requirement explicitly says error elements are referenced by aria-describedby. It doesn't say I can't add aria-live. But adding aria-live to an element that's part of aria-describedby can cause double announcement in some cases. However, many accessible form patterns do exactly this. Let me think about what's safest for "no WCAG violations".

WCAG doesn't require live announcement of errors necessarily, but good UX does. The key WCAG success criteria:
- 3.3.1 Error Identification (A): input that fails is identified in text. ✓ (error message text)
- 3.3.4 Error Suggestion (AA): for email, provide suggestion. ✓ (my email message includes example)
- 2.4.3 Focus Order (A): logical order. ✓
- 3.3.7 Redundant Explanation / 3.3.8 Accessible Authentication (AA) - not really applicable.

For focus management on error, it's not strictly a WCAG requirement to move focus, but it's good practice and the task requires it.

Let me add `aria-live="polite"` to error elements to ensure announcements. Actually, I'm worried about double announcement. Let me think...

Actually, the cleanest accessible approach that's commonly recommended:
- Each error `<p>` has `aria-live="polite"` (or the parent form has a live region).
- When validation runs, update the text.

But with aria-describedby pointing to the same element, NVDA/JAWS/ChromeVox behavior varies. In practice, aria-describedby text is read when the field gains focus, and aria-live reads it when it changes. This could double up.

Hmm, let me reconsider. Actually, I think the safest is to NOT add aria-live to the error elements (since they're in aria-describedby), and instead rely on focus management + the description. When focus moves to the first invalid field, the aria-describedby content is announced.

But wait, if the first invalid field is the name field and it already had focus... no, on submit the focus is on the submit button. When we move focus to the invalid field, the description is announced.

Actually, I realize there might be an issue: if I don't use aria-live, and the user submits, focus moves to first invalid field, and the aria-describedby is announced. That works. But other invalid fields' errors won't be announced until focus reaches them. That's acceptable.

However, to be safe and ensure errors are announced, many implementations add aria-live. Let me go with adding `aria-live="polite"` to error paragraphs. This is a very common and accepted pattern. The double-announcement concern is minor and not a WCAG violation.

Hmm, but actually, let me reconsider whether aria-live could cause issues. If an element is referenced by aria-describedby AND has aria-live, when its text changes:
- The aria-live region fires and announces the new text.
- The aria-describedby doesn't automatically re-announce on change (it's announced on focus/interaction).

So actually there's no double announcement from the live region. The double announcement risk is only if the user then interacts with the field. So adding aria-live="polite" is fine and helps announce errors immediately.

Wait, but there's subtlety: aria-describedby describes the field. When focus moves to the field, the screen reader announces the field's name + description. If the description was already announced via aria-live, it's redundant but not harmful.

I'll add aria-live="polite" to error paragraphs. Actually, let me reconsider once more. Let me keep it clean and accessible. I'll add aria-live to the error elements.

Hmm, actually, let me reconsider. There's a well-known recommended pattern from W3C:

```html
<p class="error" id="username-error" aria-live="polite"></p>
<input ... aria-describedby="username-error" aria-invalid="false">
```

Yes, this is the W3C ARIA Authoring Practices pattern for error handling. So aria-live="polite" is the recommended approach. Great, I'll use it.

But wait, in that pattern, aria-invalid is set to "false" initially. The requirement says valid field has no aria-invalid="true". So initially I can either omit aria-invalid or set it to "false". The requirement says "a valid field has no `aria-invalid="true"`". Setting aria-invalid="false" satisfies "no aria-invalid=true". Let me set it to "false" initially for clarity, or omit it. Let me omit it initially to be safe, or set to false. Actually the requirement says valid field has NO aria-invalid="true". Setting to "false" is fine. But to be really safe, let me just not set it initially, and only set "true" when invalid, remove when valid. That way there's never an aria-invalid="true" on valid fields.

Hmm, but if I remove the attribute when valid, and it was never set, that's fine. Let me use removeAttribute for the valid case.

Actually, let me reconsider. Setting aria-invalid="false" is more semantically correct (it's a boolean-ish attribute with values true/false/other). But the requirement is specifically about not having "true". Let me just manage it: set "true" on invalid, removeAttribute on valid. This guarantees no "true" on valid fields.

Let me also think about whether the error paragraphs should have an initial aria-invalid state. I'll leave aria-invalid off initially.

Now let me also handle the case where confirm depends on password. When password changes, confirm might become valid. But the requirement only asks for validation on submit. So I'll only validate on submit. That's fine per requirements.

Actually, requirement 4 says "On submit, validate all fields". So submit-only validation is what's required. I'll do that.

Let me now also think: the requirement says "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So I must focus the first invalid field and not do anything else (like not showing success). My code handles that.

Now, one concern: when I call setInvalid on all fields first, then focus. That's fine.

Let me also make sure the form doesn't reload: e.preventDefault(). ✓

Let me now write the CSS with good contrast and styling.

Let me design:
- Body: light background, dark text, system font.
- Container: centered, max-width, padding, maybe a card with border.
- Heading: dark.
- Labels: block, bold, dark.
- Inputs: padding, border, dark text, good contrast.
- Error messages: dark red, bold maybe, margin.
- Button: dark background, light text, good contrast, focus visible.
- Focus visible outline for accessibility.
- aria-invalid styling: red border on invalid inputs.
- Success: hidden by default, green or dark text when shown.

Let me pick button color. Button background dark, text light. Let me use background #1a1a1a, text #ffffff. Contrast of white on #1a1a1a: #1a1a1a R=26. 26/255=0.102. ((0.102+0.055)/1.055)^2.4 = (0.1488)^2.4. ln(0.1488)=-1.905, *2.4=-4.572, exp=0.01035. L=0.2126*0.01035=0.0022. Contrast=(1.05)/(0.0022+0.05)=1.05/0.0522=20.1. Good, white on #1a1a1a is excellent.

For invalid input border, use #8b0000 (darkred). Text inside input is dark #1a1a1a on white background — fine.

Let me write focus styles: `:focus-visible { outline: 3px solid #1a56db; outline-offset: 2px; }`. Blue #1a56db on white has good contrast. Let me verify: #1a56db R=26,G=86,B=219. This is a medium blue. For outline it just needs to be visible. It's fine.

Actually for the focus outline to be visible on the button (which is dark), the blue outline with offset will show against the button background and page. Good.

Let me now write everything.

Let me reconsider the success message format: `Welcome, <trimmed name>!`. So `Welcome, ` + name.trim() + `!`. Example "Welcome, Ada Lovelace!". ✓

Now let me write the HTML.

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
        <input type="text" id="name" name="name" autocomplete="name" required>
        <p id="name-error" class="error" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" required>
        <p id="email-error" class="error" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" required>
        <p id="password-error" class="error" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" required>
        <p id="confirm-error" class="error" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" aria-live="polite"></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, requirement says error element referenced by aria-describedby. I need to add aria-describedby to each input. Let me add `aria-describedby="name-error"` etc.

Also, I added `required` attribute. That's fine, but since novalidate is set, required won't block. But required helps with basic accessibility. Actually, with novalidate, required is ignored by browser but still provides semantic info. It's fine to include. Actually, let me keep them since they don't hurt and add semantic meaning. But wait — does having `required` cause any issue with my validation? No. My validation handles empty anyway.

Hmm, but one thing: the requirement says confirm must be "equal to password (and not empty)". My validateConfirm handles both.

Let me add aria-describedby. Let me also add `aria-invalid` handling in JS.

Now, should the error `<p>` elements have a role? The `<p>` element is a generic container. Screen readers will read its content. For the aria-describedby to work, the referenced element needs to be accessible (have a name or be readable). A `<p>` with text is announced. Good. Some recommend adding `role="alert"` or `aria-live`, but I'm using aria-live="polite". Actually `role="alert"` implies aria-live=assertive. Let me not use role=alert since polite is better for validation errors. aria-live="polite" on the p is enough.

Wait, but there's a subtlety: for aria-describedby to include the text, the element must be in the DOM and not hidden. Since the error `<p>` is always in the DOM (just empty), it's described. When empty, it contributes nothing. Good.

Now let me write CSS.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --error: #8b0000;
  --error-text: #7a0000;
  --border: #666666;
  --focus: #1a56db;
  --button-bg: #1a1a1a;
  --button-text: #ffffff;
  --card-bg: #ffffff;
  --success-text: #143d14;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

.page {
  max-width: 32rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.6rem;
  margin: 0 0 1.5rem;
  color: var(--text);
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
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--bg);
  border: 2px solid var(--border);
  border-radius: 4px;
}

input:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0;
  color: var(--error-text);
  font-weight: 600;
  min-height: 1em;
}

.error:not(:empty)::before {
  content: "⚠ ";
}

button {
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--button-text);
  background: var(--button-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#success {
  display: none;
  padding: 1rem 1.25rem;
  color: var(--success-text);
  background: #e8f5e9;
  border: 2px solid var(--success-text);
  border-radius: 4px;
  font-weight: 600;
}

#success.is-visible {
  display: block;
}
```

Wait, I have `.error:not(:empty)::before { content: "⚠ "; }`. The ⚠ character — is it accessible? It's an icon. Adding it as content might be announced as "warning" or read as a symbol. This could add noise. Let me reconsider. Actually, using a visual warning icon via ::before is fine visually, but screen readers might announce it. To avoid issues, maybe I should not add the icon, or add aria-hidden. But ::before content can't easily be aria-hidden. 

Let me reconsider. The requirement doesn't ask for an icon. Let me remove the icon to keep it clean and avoid any accessibility concerns. Actually, a warning icon is a common pattern and not a violation. But to be safe and simple, let me remove it. Or I could keep it but it's fine. Let me remove it to avoid any screen reader weirdness.

Actually, let me keep it simple without the icon. The error text itself with red color and bold is clear.

Hmm, but let me reconsider — I want it to look nice. Let me keep the error styling simple: red, bold text. No icon.

Let me reconsider the contrast of `.error` text #7a0000 on white: computed earlier ~11.47. Good. And the input border #8b0000 is just a border, not text, so contrast for borders isn't strictly required by WCAG text criteria, but for the aria-invalid visual indicator, WCAG 1.4.1 (Use of Color) — we're not using color alone since we also have text message and aria-invalid. Good. Actually 1.4.1 says color is not used as the only visual means of indicating an action. We have text + border + aria. Fine.

Now, the success background #e8f5e9 (light green) with text #143d14 (dark green). Contrast of #143d14 on #e8f5e9: 
#143d14: R=20,G=61,B=20. 
R: 20/255=0.0784 → <=0.03928? No, 0.0784>0.03928. ((0.0784+0.055)/1.055)^2.4=(0.1265)^2.4. ln(0.1265)=-2.068,*2.4=-4.963,exp=0.00699.
G: 61/255=0.2392. ((0.2392+0.055)/1.055)^2.4=(0.279)^2.4. ln(0.279)=-1.2767,*2.4=-3.064,exp=0.04666.
B: same as R = 0.00699.
L = 0.2126*0.00699 + 0.7152*0.04666 + 0.0722*0.00699 = 0.001486 + 0.03337 + 0.000505 = 0.03536.
Background #e8f5e9: R=232,G=245,B=233.
R: 232/255=0.9098. ((0.9098+0.055)/1.055)^2.4=(0.9145)^2.4. ln(0.9145)=-0.0894,*2.4=-0.2146,exp=0.8069.
G: 245/255=0.9608. ((0.9608+0.055)/1.055)^2.4=(0.9629)^2.4. ln(0.9629)=-0.03783,*2.4=-0.0908,exp=0.9132.
B: 233/255=0.9137. similar to R ~0.8117.
L_bg = 0.2126*0.8069 + 0.7152*0.9132 + 0.0722*0.8117 = 0.17155 + 0.65312 + 0.05861 = 0.88328.
Contrast = (0.88328+0.05)/(0.03536+0.05) = 0.93328/0.08536 = 10.93. Good, dark green on light green is fine.

Actually, let me simplify the success to just dark text on white to be safe, but the green card looks nice. Let me keep the green but ensure contrast is good (it is, ~10.9).

Actually, let me reconsider — maybe simpler is better. Let me use dark text #143d14 on white background for success, no green bg. That's cleanest and guaranteed contrast. But a colored card is nicer UX. I'll keep the light green bg with dark green text since contrast is verified.

Hmm, wait. Let me reconsider the success border color #143d14 on the green bg — borders don't need contrast for text criteria. Fine.

Now let me double check the focus visibility. `:focus-visible` is good — it only shows focus on keyboard interaction, not mouse. This is the modern accessible approach. But some older test harnesses might check for `:focus`. The requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)". WCAG doesn't mandate a specific focus style, but visible focus is important for 2.4.7 (Focus Visible). `:focus-visible` satisfies this. Good.

But wait — will `:focus-visible` be detected by an automated contrast checker? Contrast checkers usually check element colors, not focus outlines. The focus outline color doesn't need a specific contrast as long as it's visible. Blue #1a56db is visible on white and on dark button (with offset). Fine.

Let me reconsider: on the button (dark bg), the focus outline is blue with offset 2px, so 2px of dark button shows around, then blue. Visible. Good.

Now, let me reconsider requirement 2: "Every field has an error element `<p id="<field id>-error">` referenced by the field's `aria-describedby`." So each input needs aria-describedby pointing to its error. Let me add that.

Let me also double check: the error element id must be `<field id>-error`. So name → name-error, email → email-error, password → password-error, confirm → confirm-error. ✓

Now let me finalize the JS. Let me also handle the aria-invalid initial state. I'll leave it unset initially. When validating:
- invalid: setAttribute('aria-invalid','true')
- valid: removeAttribute('aria-invalid')

Let me write the final JS.

```js
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var successDiv = document.getElementById('success');

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function errorEl(fieldId) {
    return document.getElementById(fieldId + '-error');
  }

  function markInvalid(fieldId, message) {
    var input = document.getElementById(fieldId);
    input.setAttribute('aria-invalid', 'true');
    errorEl(fieldId).textContent = message;
  }

  function markValid(fieldId) {
    var input = document.getElementById(fieldId);
    input.removeAttribute('aria-invalid');
    errorEl(fieldId).textContent = '';
  }

  function validateName() {
    var value = nameInput.value.trim();
    if (value === '') {
      markInvalid('name', 'Please enter your full name.');
      return false;
    }
    markValid('name');
    return true;
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!emailPattern.test(value)) {
      markInvalid('email', 'Please enter a valid email address, for example name@example.com.');
      return false;
    }
    markValid('email');
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8) {
      markInvalid('password', 'Password must be at least 8 characters long.');
      return false;
    }
    if (!/\d/.test(value)) {
      markInvalid('password', 'Password must contain at least one digit.');
      return false;
    }
    markValid('password');
    return true;
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === '') {
      markInvalid('confirm', 'Please confirm your password.');
      return false;
    }
    if (value !== passwordInput.value) {
      markInvalid('confirm', 'The two passwords do not match.');
      return false;
    }
    markValid('confirm');
    return true;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var nameOk = validateName();
    var emailOk = validateEmail();
    var passwordOk = validatePassword();
    var confirmOk = validateConfirm();

    if (!(nameOk && emailOk && passwordOk && confirmOk)) {
      if (!nameOk) {
        nameInput.focus();
      } else if (!emailOk) {
        emailInput.focus();
      } else if (!passwordOk) {
        passwordInput.focus();
      } else {
        confirmInput.focus();
      }
      return;
    }

    form.hidden = true;
    successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    successDiv.classList.add('is-visible');
  });
})();
```

Wait, there's a subtle issue with the focus logic. The requirement says "keyboard focus moves to the FIRST invalid field (in the order above)". My if/else chain checks name first, then email, etc. That correctly focuses the first invalid in order. Good.

But there's an edge: what if name is valid but email invalid? Then nameOk=true, and we go to else if (!emailOk) → focus email. Good.

Now, one concern: `form.hidden = true`. This sets the hidden content attribute. The CSS doesn't need to handle it since hidden attribute makes display:none automatically. Good. But let me make sure nothing overrides it. My CSS doesn't style `form[hidden]`. The default UA stylesheet handles `hidden { display: none }`. Good.

Actually, wait — there's a subtlety. `form.hidden = true` uses the IDL attribute which reflects the content attribute. Setting it to true adds the `hidden` attribute. Good.

Let me reconsider: should I hide via class or attribute? Both work. Attribute is simpler and semantic. Let me use `form.hidden = true`.

Hmm, but actually, one issue: if a test checks that the form is "hidden" by looking at `display: none` or the hidden attribute, either works. Let me use the hidden

Time is up. Stop thinking and write the final answer now.