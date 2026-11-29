Let me build this accessible sign-up form. I need to edit three files: index.html, style.css, and app.js.

Let me think through the requirements carefully.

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
   - if anything invalid, focus moves to FIRST invalid field (in order above) and nothing else happens

5. When all fields valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`. Before that, `#success` is not visible.

6. Page must not reload on submit.

7. No WCAG 2 A/AA violations (colour contrast included), while errors shown.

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

Wait, the requirement says `<div id="success" role="status">`. I should use `role="status"`. For role="status", aria-live semantics are implied (polite, polite). Actually role="status" has an implicit aria-live of "polite". That's fine.

For the success div, I need it to be hidden initially. I can use the `hidden` attribute or CSS. The requirement says "Before that, `#success` is not visible." I'll use CSS to hide it, or the hidden attribute. Let me use CSS class approach with a `.hidden` or just hide via CSS and show via JS. Actually, let me use the `hidden` attribute initially and remove it with JS. But the requirement says "becomes visible" — I could toggle visibility. Let me use CSS to control it. Actually simplest: use `hidden` attribute in HTML and remove it in JS. But then I need CSS to style it when visible.

Actually, let me think about whether to use `hidden` attribute or CSS. The requirement says "The page must not reload". Using `hidden` attribute is fine. Let me use a CSS approach where `#success` has `display: none` by default and JS removes a class. Hmm, but `hidden` is cleaner semantically.

Let me use `hidden` attribute for the initial state, and in JS I'll remove it. But wait — I want to make sure the styling works. Let me just do:

```html
<div id="success" role="status" hidden>Welcome, ...!</div>
```

And in CSS:
```css
#success { ... }
```

The `hidden` attribute makes it not display. When I remove it, it displays normally.

Actually, let me reconsider. Some might check that `#success` is "not visible" initially. Using `hidden` attribute ensures that. Good.

Now for the success text: `Welcome, <trimmed name>!`. So I'll set the text content in JS. Initially I could put placeholder but the requirement says it becomes visible with that text. Let me set it in JS. I'll leave a placeholder or empty. Let me set it in JS to be safe.

Now the JavaScript:

```js
const form = document.getElementById('signup');
const nameInput = document.getElementById('name');
const emailInput = document.getElementById('email');
const passwordInput = document.getElementById('password');
const confirmInput = document.getElementById('confirm');
const successDiv = document.getElementById('success');

const emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

function showMessage(id, message) {
  const el = document.getElementById(id + '-error');
  el.textContent = message;
  document.getElementById(id).setAttribute('aria-invalid', 'true');
}

function clearMessage(id) {
  const el = document.getElementById(id + '-error');
  el.textContent = '';
  document.getElementById(id).removeAttribute('aria-invalid');
}

function validateName() {
  const value = nameInput.value.trim();
  if (value === '') {
    showMessage('name', 'Please enter your full name.');
    return false;
  }
  clearMessage('name');
  return true;
}

function validateEmail() {
  const value = emailInput.value.trim();
  if (!emailPattern.test(value)) {
    showMessage('email', 'Please enter a valid email address.');
    return false;
  }
  clearMessage('email');
  return true;
}

function validatePassword() {
  const value = passwordInput.value;
  if (value.length < 8 || !/\d/.test(value)) {
    let msg = 'Password must be at least 8 characters';
    if (value.length < 8 && !/\d/.test(value)) {
      msg = 'Password must be at least 8 characters and include a digit.';
    } else if (value.length < 8) {
      msg = 'Password must be at least 8 characters.';
    } else {
      msg = 'Password must include at least one digit.';
    }
    showMessage('password', msg);
    return false;
  }
  clearMessage('password');
  return true;
}

function validateConfirm() {
  const value = confirmInput.value;
  if (value === '' || value !== passwordInput.value) {
    showMessage('confirm', 'Passwords do not match.');
    return false;
  }
  clearMessage('confirm');
  return true;
}

form.addEventListener('submit', function (e) {
  e.preventDefault();

  const isNameValid = validateName();
  const isEmailValid = validateEmail();
  const isPasswordValid = validatePassword();
  const isConfirmValid = validateConfirm();

  if (!isNameValid || !isEmailValid || !isPasswordValid || !isConfirmValid) {
    // focus first invalid
    if (!isNameValid) nameInput.focus();
    else if (!isEmailValid) emailInput.focus();
    else if (!isPasswordValid) passwordInput.focus();
    else if (!isConfirmValid) confirmInput.focus();
    return;
  }

  // all valid
  form.hidden = true;
  successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
  successDiv.hidden = false;
});
```

Wait, the requirement says "a valid field has no `aria-invalid="true"`". I set `aria-invalid="false"` initially in HTML. That's fine — it's not "true". But should I remove it entirely or set to false? The requirement says "no `aria-invalid="true"`". Setting to "false" is fine and arguably better. But let me be careful: when I clear, I removeAttribute. Let me keep it consistent. Actually, having `aria-invalid="false"` is good for accessibility. But when there's no error, some screen readers might announce "false". Hmm. Let me just removeAttribute to be safe, or set to "false". 

Actually, the requirement is specifically "a valid field has no `aria-invalid="true"`". So either removing the attribute or setting it to "false" satisfies this. Let me set it to "false" on valid (cleaner, consistent) — actually, let me removeAttribute for validity to avoid screen reader announcing "false". Hmm, but that's a design choice. Let me keep `aria-invalid="false"` initially and toggle. Actually I'll removeAttribute when valid to be clean. Wait, but then if I want to reset... Let me just use removeAttribute for the valid case. That satisfies "no aria-invalid=true".

Hmm, let me reconsider. Actually keeping aria-invalid="false" is the more accessible pattern per WAI-ARIA. But the requirement explicitly says "no aria-invalid=true". Both work. I'll go with setting to "false" on valid since I initialize it to false. Actually, let me just remove the attribute to be safe and simple. Let me use removeAttribute.

Wait, actually, let me reconsider the initial state. If I initialize with `aria-invalid="false"` and the field is empty (not yet validated), that's technically claiming it's valid. But that's fine because nothing has been validated yet. It's a common pattern. I'll keep it.

Actually, to be safe with the requirement "a valid field has no aria-invalid=true", I'll removeAttribute when clearing. And I won't set aria-invalid initially at all, OR set to false. Let me set to false initially and removeAttribute on clear. Either is fine.

Let me simplify: On showMessage, set aria-invalid="true". On clearMessage, removeAttribute('aria-invalid'). Initial HTML: I'll include `aria-invalid="false"` for good measure. Actually, let me not include it and just rely on JS. Hmm, but then initial state has no aria-invalid which is fine.

Let me include aria-invalid="false" in HTML for clarity, and in clearMessage I'll set it to "false" rather than remove, to keep it consistent. Actually no — the requirement says valid field has NO aria-invalid="true". Setting to "false" is fine. Let me set to "false".

Hmm, I'm overthinking. Let me just do: showMessage sets "true", clearMessage sets "false". This keeps aria-invalid always present and correct.

Now, one concern: the focus order. The requirement says focus moves to FIRST invalid field in order: name, email, password, confirm. My if/else chain handles that correctly.

Now "nothing else happens" — so I return after focusing. Good.

Now let me think about the submit button. When form is submitted and invalid, focus moves to first invalid. Good. When valid, form hidden, success shown. Good. preventDefault prevents reload. Good.

Now CSS. I need good colour contrast (WCAG 2 AA requires 4.5:1 for normal text, 3:1 for large text and UI components). Let me pick colours carefully.

Let me use a light background with dark text.

Let me design:
- Body background: #ffffff (white)
- Text color: #1a1a1a (very dark, good contrast)
- Main / card background: #ffffff
- Borders: #4a4a4a or darker for inputs to ensure 3:1 for UI component focus. Actually input borders need to meet contrast. Let me use #333 for borders.
- Error text color: #000000 or #7a0000? Red #b00020 on white has contrast ~5.9:1? Let me check. Actually a common accessible error red is #b31412 or #a30000. Let me use #8b0000 (dark red, #8B0000) which has high contrast. Actually for text error messages, I want them clearly readable. Let me use #7a0000 or just #000. Hmm, but errors are often red. Let me use a dark red like #9b0010? Let me compute contrast.

Actually, let me be careful and just use very dark colours for text to guarantee contrast. For error text, I'll use #7a0000 (dark red). Let me verify contrast of #7a0000 on white.

#7a0000 = rgb(122, 0, 0). Luminance: 
R = 122/255 = 0.478, G = 0, B = 0.
Linearize: 
R_lin = ((0.478+0.055)/1.055)^2.4 = (0.5005)^2.4. ln(0.5005) = -0.692, *2.4 = -1.66, exp = 0.190.
G_lin = 0.
B_lin = 0.
L = 0.2126*0.190 + 0.7152*0 + 0.0722*0 = 0.0406.
Contrast with white (L=1.0): (1.0+0.05)/(0.0406+0.05) = 1.05/0.0906 = 11.6. 

So #7a0000 has contrast ~11.6:1 on white. That's great, exceeds 4.5:1. Good for error text.

For the input border, I need 3:1 contrast (UI component). Let me use #333333 border. #333 = rgb(51,51,51). 
L: 51/255 = 0.2. Linearize: ((0.2+0.055)/1.055)^2.4 = (0.2417)^2.4. ln(0.2417) = -1.42, *2.4 = -3.41, exp = 0.033. L = 0.033.
Contrast with white: (1.05)/(0.033+0.05) = 1.05/0.083 = 12.6. Great.

But wait, for focus indicator, I need a visible focus ring. Let me use outline with a contrasting colour. Default browser focus outline might not meet 3:1. Let me set a custom outline: outline: 3px solid #005fcc or similar. Let me pick a colour with good contrast on white. #005fcc = rgb(0, 95, 204). 
L: 0/255=0 -> 0. 95/255=0.3725 -> ((0.3725+0.055)/1.055)^2.4 = (0.4052)^2.4. ln(0.4052)=-0.903, *2.4=-2.168, exp=0.1144. 204/255=0.8 -> ((0.8+0.055)/1.055)^2.4=(0.8104)^2.4. ln(0.8104)=-0.2102,*2.4=-0.5045,exp=0.6038.
L = 0.2126*0 + 0.7152*0.1144 + 0.0722*0.6038 = 0.0818 + 0.0436 = 0.1254.
Contrast with white: 1.05/(0.1254+0.05) = 1.05/0.1754 = 5.99. Good, >3:1.

Let me use #005fcc for focus outline. Actually, let me use a darker blue #004999 for even more contrast. Or I'll use the same. Let me use #005fcc.

Hmm, actually for the focus ring I want it to stand out. Let me use outline: 3px solid #005fcc with outline-offset: 1px. That should be visible.

Now let me also make sure labels are visible and large enough. Default text size ~16px. Contrast of #1a1a1a on white is huge.

Let me now think about the overall layout. I'll make a centered card.

Let me write CSS:

```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-surface: #f7f7f7;
  --color-border: #333333;
  --color-error: #7a0000;
  --color-focus: #005fcc;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 24px;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--color-text);
  background-color: var(--color-bg);
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--color-surface);
  padding: 32px;
  border: 1px solid var(--color-border);
  border-radius: 8px;
}

h1 {
  margin-top: 0;
  font-size: 1.5rem;
}

form .field {
  margin-bottom: 20px;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 6px;
}

input {
  width: 100%;
  padding: 10px 12px;
  font-size: 1rem;
  font-family: inherit;
  color: var(--color-text);
  background-color: #ffffff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 6px 0 0;
  font-weight: 600;
  color: var(--color-error);
  min-height: 1.2em; /* reserve space */
}

button {
  padding: 12px 20px;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #005fcc;
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background-color: #004494;
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  /* hidden by default via hidden attribute, but ensure */
}

/* Success message styling */
#success {
  font-weight: 600;
  color: var(--color-text);
  padding: 16px;
  background-color: #e8f5e9;
  border: 2px solid #2e7d32;
  border-radius: 4px;
}
```

Wait, I have two #success blocks. Let me combine.

For the success message background #e8f5e9 (light green) with text #1a1a1a — contrast fine. Border #2e7d32 is decorative.

Actually, let me reconsider the min-height for error messages. If I reserve space with min-height, the layout won't jump when errors appear. But actually, when an error message appears, it adds height below. Reserving space with min-height: 1.2em on empty error is good to prevent jump. But it might create extra space always. That's fine. Actually, let me not reserve; it's simpler. Hmm, but reserved space is nicer UX. Let me keep min-height small. Actually, let me just leave it without min-height to keep it simple and avoid layout shift confusion. It's fine either way. I'll add a small min-height to reduce shift. Let me keep it.

Now, the `hidden` attribute: elements with `hidden` have `display: none` by default in browsers. So `#success[hidden]` won't show. When I remove hidden, it shows with my styling. Good. But I should make sure my #success styles apply when not hidden. Since CSS `#success { }` applies regardless of hidden (hidden only sets display:none), the styles apply but display:none overrides. When hidden removed, display reverts to default (block for div). Good.

Let me double check: the `hidden` attribute sets `display: none` via UA stylesheet, but a stylesheet can override. My `#success` rules don't set display, so it stays default (block) when not hidden, and none when hidden. Good.

Now let me reconsider the success text. The requirement: text `Welcome, <trimmed name>!`. I set it in JS. Good. But should I also handle the initial content? Let me leave it empty in HTML and set in JS. Actually, let me put the text in JS only.

Wait, but the success div uses role="status". role="status" implies aria-live="polite". When I set textContent, screen readers will announce it. Good. But I also set form.hidden = true and successDiv.hidden = false. The order: set text then remove hidden, or remove hidden then set text? To ensure announcement, set text first, then remove hidden. Actually with role=status polite, it announces changes. Let me set textContent first, then set hidden=false. Good.

Now, one more consideration: the requirement says "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." My code does that.

But wait — there's a subtle issue. When the form is submitted via keyboard (Enter) or button click, focus is on the button. After validation fails, I move focus to first invalid field. Good.

Now let me also think: should I validate on input as well? The requirement only mentions on submit. I'll just do on submit to keep it simple and match requirements. Actually, doing live validation could be nice but the requirement says "On submit, validate all fields". Let me stick to submit-only to avoid complications. But I could add per-field validation on blur too. The requirement doesn't ask for it. Let me keep it submit-only.

Hmm, but actually, let me reconsider. The requirement point 4 says "On submit, validate all fields". So submit is the trigger. I'll do that.

Let me reconsider the aria-invalid handling. Initially I set aria-invalid="false" in HTML. On submit, for invalid I set "true", for valid I set "false" (or remove). Let me set "false" on valid to keep consistent. Actually the requirement says "a valid field has no aria-invalid=true". Setting to "false" satisfies. Let me set to "false".

Wait, but I want to make sure that after a successful submit, the fields are in valid state. Since I set them to "false" during validation, that's fine.

Let me also make sure the error elements are referenced by aria-describedby. Yes, each input has aria-describedby="<id>-error".

Let me now also think about `role="alert"` on the error paragraphs. role="alert" implies aria-live="assertive". When I set textContent, it announces. But for error messages, assertive might be too aggressive. role="status" (polite) is often preferred. But role="alert" is common for validation errors. Hmm. Actually, since I set aria-live="polite" is fine too. Let me use role="alert" — it's the standard for validation errors and ensures announcement. Actually, let me reconsider: role="alert" is assertive, which interrupts. For form errors shown on submit, assertive is arguably appropriate since the user just submitted. Many use role="alert". I'll use role="alert".

Actually, wait. If I set role="alert" AND aria-live="polite", the explicit aria-live overrides the implicit role behavior. Let me just use role="alert" without aria-live, or aria-live="assertive". Let me use role="alert" (which gives assertive). Or to be safe and polite, use aria-live="polite" without role. Hmm.

Let me think about what's most correct. For form validation errors that appear on submit, role="alert" (assertive) is recommended by WAI-ARIA Authoring Practices for errors. I'll use role="alert".

Actually, I realize there might be a concern: the task says "No WCAG 2 A/AA accessibility violations". role="alert" is not a violation. It's an enhancement. Fine.

Let me also make sure labels are associated via `for`. Yes.

Let me also add `autocomplete` attributes for good measure (name, email, new-password). These don't hurt.

Now, let me reconsider the success div visibility. The requirement: "Before that, #success is not visible." Using hidden attribute ensures it. Good.

Let me also double-check: "The page must not reload or navigate on submit." preventDefault handles it. Also, the button type is "submit" and form has no action, so even without preventDefault it wouldn't navigate (no action attribute = submits to same page, causing reload). preventDefault prevents that. Good.

Let me now also think about whether the form should have `novalidate`. Yes, requirement says `<form id="signup" novalidate>`. This disables native browser validation so our custom validation is the only one. Good.

Now let me write the final files.

Let me reconsider the contrast of the success text. #1a1a1a on #e8f5e9: very high contrast. Good.

Let me reconsider button hover colour #004494. rgb(0, 68, 148). Contrast with white: 
68/255 = 0.2667 -> ((0.2667+0.055)/1.055)^2.4 = (0.3049)^2.4. ln(0.3049) = -1.187, *2.4 = -2.849, exp = 0.0579.
L = 0.7152*0.0579 = 0.0414.
Contrast = 1.05/(0.0414+0.05) = 1.05/0.0914 = 11.5. Good.

Button text white on #005fcc: contrast 5.99 (computed earlier). >4.5. Good.

Now, let me reconsider the main container background #f7f7f7 with border. The text is on #f7f7f7. #1a1a1a on #f7f7f7: 
#f7f7f7 = 247/255 = 0.9686 -> linearize: ((0.9686+0.055)/1.055)^2.4 = (0.9702)^2.4. ln(0.9702)=-0.0302,*2.4=-0.0725,exp=0.930.
L=0.930. Contrast = 1.05/(0.930+0.05) = 1.05/0.98 = 1.07. That's the container bg contrast with white text? No wait, text is #1a1a1a on container #f7f7f7. Let me compute #1a1a1a on #f7f7f7.
#1a1a1a = 26/255 = 0.102 -> linearize: ((0.102+0.055)/1.055)^2.4 = (0.1488)^2.4. ln(0.1488)=-1.905,*2.4=-4.572,exp=0.01035.
L_text = 0.01035.
L_bg = 0.930.
Contrast = (0.930+0.05)/(0.01035+0.05) = 0.98/0.06035 = 16.2. 

So #1a1a1a on #f7f7f7 is 16.2:1. Excellent.

Now let me finalize. Let me also add a visually-hidden heading? No, h1 is fine.

Let me reconsider: should the form fields have visible focus that meets contrast? The focus outline is 3px solid #005fcc with offset 1px. The outline colour contrast with the input background (white) is 5.99:1 > 3:1. Good. And with the container (#f7f7f7) it's also fine.

Actually wait, the input border is #333 (dark) and focus outline is blue. When focused, the blue outline shows around. Good.

Let me also consider: the requirement says "also while errors are shown." So error states must maintain contrast. Error text #7a0000 on #f7f7f7:
#7a0000 = 122/255 = 0.478 -> L = 0.190 (computed earlier).
bg = 0.930.
Contrast = (0.930+0.05)/(0.190+0.05) = 0.98/0.24 = 4.08. Hmm, that's slightly below 4.5!

Wait, let me recompute. #7a0000 on #f7f7f7.
Actually earlier I computed #7a0000 on white = 11.6. On #f7f7f7 (lighter than... no, #f7f7f7 is lighter than white? No, #f7f7f7 is slightly darker than pure white #ffffff). 

Let me recompute. #f7f7f7 luminance: 
R=G=B=247. 247/255 = 0.9686. Linear: ((0.9686+0.055)/1.055)^2.4 = (0.9702)^2.4.
ln(0.9702) = -0.03026. *2.4 = -0.07263. exp(-0.07263) = 0.930.
So L_bg = 0.930.

#7a0000: R=122, G=0, B=0.
122/255 = 0.4784. Linearize: ((0.4784+0.055)/1.055)^2.4 = (0.5056)^2.4.
ln(0.5056) = -0.6821. *2.4 = -1.637. exp(-1.637) = 0.1946.
L_text = 0.2126*0.1946 = 0.04137.

Contrast = (L_lighter + 0.05)/(L_darker + 0.05) = (0.930+0.05)/(0.04137+0.05) = 0.98/0.09137 = 10.73.

Oh I made an error before. Let me redo. The error text luminance is 0.04137, not 0.190. I confused myself. 0.1946 was the red channel linear value, but total luminance is 0.2126 * 0.1946 = 0.04137. So contrast = 10.73:1. 

So #7a0000 on #f7f7f7 is 10.73:1. Great, well above 4.5.

I made an arithmetic error before but it's fine. #7a0000 is very dark red, high contrast.

OK so #7a0000 is good. Let me keep it.

Actually, let me reconsider — I'll use an even more standard error colour to be safe. Let me use #8b0000? That's darker, even higher contrast. Or #7a0000 is fine. Let me keep #7a0000.

Hmm, actually, let me reconsider using a colour that's clearly "red-ish" but accessible. #7a0000 is a dark red (maroon-ish). It reads as red error. Good.

Now, let me also ensure the input border when invalid (#7a0000) has contrast 3:1 with the input background white. #7a0000 on white = 11.6:1. Good. And with container #f7f7f7 = 10.73:1. Good.

Now let me write everything out.

Let me reconsider whether to set aria-live on error. I'll use role="alert". Actually, let me reconsider: role="alert" requires the element to be accessible (it is, it's a paragraph). When content changes, assertive announcement. Fine.

But there's a subtlety: role="alert" on an element that's always present in DOM — when you change its text, screen readers announce. Good. When it's empty initially, no announcement. Good.

Let me finalize the JS. Let me also handle the case where confirm depends on password — if password changes after being validated, confirm might become invalid. But since we only validate on submit, and submit validates everything fresh, that's fine. Each submit re-validates all.

Let me write clean JS.

```js
(function () {
  'use strict';

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var successDiv = document.getElementById('success');

  function setError(fieldId, message) {
    var input = document.getElementById(fieldId);
    var errorEl = document.getElementById(fieldId + '-error');
    errorEl.textContent = message;
    input.setAttribute('aria-invalid', 'true');
  }

  function clearError(fieldId) {
    var input = document.getElementById(fieldId);
    var errorEl = document.getElementById(fieldId + '-error');
    errorEl.textContent = '';
    input.setAttribute('aria-invalid', 'false');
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
    if (!EMAIL_RE.test(value)) {
      setError('email', 'Please enter a valid email address, e.g. name@example.com.');
      return false;
    }
    clearError('email');
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    var tooShort = value.length < 8;
    var noDigit = !/\d/.test(value);
    if (tooShort || noDigit) {
      if (tooShort && noDigit) {
        setError('password', 'Password must be at least 8 characters and include at least one digit.');
      } else if (tooShort) {
        setError('password', 'Password must be at least 8 characters.');
      } else {
        setError('password', 'Password must include at least one digit.');
      }
      return false;
    }
    clearError('password');
    return true;
  }

  function validateConfirm() {
    if (confirmInput.value === '' || confirmInput.value !== passwordInput.value) {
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

    if (!(nameValid && emailValid && passwordValid && confirmValid)) {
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

    form.hidden = true;
    successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    successDiv.hidden = false;
    successDiv.focus && successDiv.focus();
  });
})();
```

Wait, successDiv.focus() — div isn't focusable by default. I could add tabindex="-1" but it's role="status" so screen readers announce. Focus on it isn't necessary. Let me remove that line. Actually, for role="status", the announcement happens on content change regardless of focus. So I don't need to focus it. Let me remove.

Actually, let me reconsider: should I move focus to the success message for screen readers? role="status" is a polite live region; it announces when content changes even if not focused, as long as it's in the accessible DOM. Since it's hidden (display:none when hidden attribute present), does it still announce? Hmm. When an element has display:none, it's removed from the accessibility tree, so changes to it won't be announced until it becomes visible. But I set textContent BEFORE removing hidden? Let me check order: I set textContent first, then set hidden=false. At the moment I set textContent, the element still has hidden attribute (display:none), so it's not in a11y tree, so the change isn't announced. Then I remove hidden, making it visible — but the change already happened while hidden, so no announcement.

Hmm, this is a subtle issue. To ensure the success message is announced, I should make it visible FIRST, then set the text. Let me reorder:

```js
form.hidden = true;
successDiv.hidden = false;   // make visible (into a11y tree) first
successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';  // then announce
```

But wait, there might be a flash or layout issue. Actually, making it visible then setting text is the correct pattern for live regions. But there's a concern: setting textContent synchronously after making visible — does the screen reader detect the change? Yes, because now it's in the a11y tree and the change event fires.

Actually, for robustness, some implementations use a small timeout. But synchronous should work in most cases. Let me set hidden=false first, then textContent. That's the better pattern.

Hmm, but actually there's still a possible race: making visible and setting text in the same synchronous tick. Screen readers poll the accessibility tree. If both happen synchronously before the poll, the SR might just see the final state (visible with text) and announce it as a new region appearing. Either way, it should announce. Let me go with visible-first.

Actually, let me reconsider. The requirement doesn't explicitly require screen reader announcement of success, but it's good practice. Let me do visible-first to be safe.

Wait, but actually there's a subtlety with role="status" and the hidden attribute. When hidden attribute is present, display:none, not in a11y tree. When removed, it appears. The appearance of a new status region with content should be announced. Good.

Let me reorder.

Actually, I realize I should double check: does setting `hidden = false` correctly remove the attribute? Yes, `element.hidden = false` sets the `hidden` attribute to the empty string (removes it effectively / sets attribute value to ""). Actually, `.hidden = false` sets the contentAttribute... In the spec, the `hidden` IDL attribute's setter, when set to false, removes the content attribute. So it works. Good.

Now, let me reconsider the order of validation and focus. The requirement says focus moves to FIRST invalid in order name, email, password, confirm. My chain does that. Good.

Now let me also think: what if the user submits and everything is valid — form hidden, success shown. Good. The form is hidden via `form.hidden = true`. That sets display:none on the form. Good.

Now, one more: the requirement says "a valid field has no aria-invalid=true and an empty error element". My clearError sets textContent='' and aria-invalid=false. Good. Empty error element. Good.

Let me also reconsider: should error elements start empty? Yes, I'll leave them empty in HTML. Good.

Now let me write the final HTML. Let me include aria-invalid="false" on inputs initially. And aria-describedby pointing to error ids.

Let me write it all out now.

For the title, let me set "Create your account".

Let me also add a `<p>` or something? No, keep it minimal per requirements.

Let me reconsider the success div initial content. I'll leave it empty and set in JS. But an empty `<div id="success" role="status" hidden></div>` — when it becomes visible with text, good. Let me put a fallback text? No, set in JS. I'll leave it empty. Actually, let me put the text directly so it works even if JS fails? No, the requirement wants the trimmed name which requires JS. Leave empty.

Hmm, but if I leave it empty and it becomes visible momentarily... no, JS sets text before showing. Fine.

Let me finalize.

Actually, let me reconsider the `role="alert"` on error paragraphs combined with the fact that they're always visible (not hidden). When error text is set, role="alert" announces. Good. When cleared (text set to ''), it might announce the clearing too. That's fine.

Let me also double check the contrast of focus outline against the input's own border. Not required, just needs to be visible. Blue outline on white input bg = 5.99:1. Good.

Let me also make sure the button meets contrast: white text on #005fcc = 5.99:1 > 4.5. Good. And it's a large UI component (button) so 3:1 would suffice anyway, but 5.99 is fine.

Now, let me reconsider one thing about WCAG: link/button sizing, focus visibility. Focus visibility: my outline is 3px solid with offset, meets WCAG 2.4.7 (focus visible) — a 2px minimum perimeter of contrast. 3px outline with offset is good.

Let me also ensure I'm not relying on colour alone for errors. I have both text message and border colour change and aria-invalid. Good — not colour-only.

Alright, let me also reconsider: the requirement says each field has a visible label. My labels are `display:block` and visible. Good.

Let me write the final files.

One more: I should make sure the form fields have sufficient spacing and the layout is reasonable. Let me add margin-bottom on fields.

Let me also reconsider whether to include `required` attribute. The requirement says novalidate, and we do custom validation. Adding `required` is fine but redundant. I'll leave them out to keep custom validation authoritative, or add them for progressive enhancement. Since novalidate is set, required won't trigger native validation. I'll leave them off to avoid confusion. Actually, adding required doesn't hurt and provides placeholder text support. But it's redundant. Let me leave them off.

Let me write final.

Actually, let me reconsider the success div's role and the "not visible before" requirement. I'll use the `hidden` attribute. But let me also add CSS to ensure it's display:none when hidden (redundant with UA, but explicit). Actually UA handles it. I'll just rely on it. But to be safe against any override, I'll add `#success[hidden] { display: none; }` explicitly. Good.

Let me write everything.

Final HTML:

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
        <input type="text" id="name" name="name" autocomplete="name"
               aria-describedby="name-error" aria-invalid="false">
        <p id="name-error" class="error" role="alert"></p>
      </p>
      <p class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" aria-invalid="false">
        <p id="email-error" class="error" role="alert"></p>
      </p>
      <p class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" aria-invalid="false">
        <p id="password-error" class="error" role="alert"></p>
      </p>
      <p class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" aria-invalid="false">
        <p id="confirm-error" class="error" role="alert"></p>
      </p>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" hidden></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, I'm using `<p class="field">` to wrap. That's fine semantically (a paragraph containing a label, input, and error). Actually, wrapping form controls in a <p> is a bit unusual but valid HTML. Let me use a <div class="field"> instead for clarity. Div is fine.

Let me use div.field.

Now the CSS. Let me finalize.

```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-surface: #f7f7f7;
  --color-input-bg: #ffffff;
  --color-border: #333333;
  --color-error: #7a0000;
  --color-focus: #005fcc;
  --color-success-bg: #e8f5e9;
  --color-success-border: #2e7d32;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  padding: 24px;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--color-text);
  background-color: var(--color-bg);
}

main {
  max-width: 480px;
  margin: 0 auto;
  padding: 32px;
  background-color: var(--color-surface);
  border: 2px solid var(--color-border);
  border-radius: 8px;
}

h1 {
  margin: 0 0 24px;
  font-size: 1.625rem;
}

.field {
  margin-bottom: 20px;
}

label {
  display: block;
  margin-bottom: 6px;
  font-weight: 600;
}

input {
  display: block;
  width: 100%;
  padding: 10px 12px;
  font-size: 1rem;
  font-family: inherit;
  color: var(--color-text);
  background-color: var(--color-input-bg);
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 6px 0 0;
  font-weight: 600;
  color: var(--color-error);
  min-height: 1.2em;
}

button {
  padding: 12px 22px;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: var(--color-focus);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background-color: #004494;
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  margin-top: 24px;
  padding: 16px 18px;
  font-weight: 600;
  color: var(--color-text);
  background-color: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 4px;
}

#success[hidden] {
  display: none;
}
```

Wait, the `#success[hidden] { display: none; }` — the UA stylesheet already does this, but being explicit is fine and protects against any conflicts. Good.

Now, the input has `display: block` and width 100%. Good.

Let me double-check the focus outline for inputs: 3px solid #005fcc, offset 1px. On white input bg, contrast 5.99:1. Good.

Now let me reconsider: the button has border 2px solid transparent and background #005fcc. When focused, blue outline. When hovered, darker bg. Good.

Let me reconsider the success border #2e7d32 — it's decorative, not required to meet contrast since it's a border around a region, but let me check it's not the only indicator. The text #1a1a1a on #e8f5e9 is high contrast. Good.

Now app.js final:

```js
(function () {
  'use strict';

  var EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  var form = document.getElementById('signup');
  var nameInput = document.getElementById('name');
  var emailInput = document.getElementById('email');
  var passwordInput = document.getElementById('password');
  var confirmInput = document.getElementById('confirm');
  var successDiv = document.getElementById('success');

  function setError(fieldId, message) {
    var input = document.getElementById(fieldId);
    var errorEl = document.getElementById(fieldId + '-error');
    errorEl.textContent = message;
    input.setAttribute('aria-invalid', 'true');
  }

  function clearError(fieldId) {
    var input = document.getElementById(fieldId);
    var errorEl = document.getElementById(fieldId + '-error');
    errorEl.textContent = '';
    input.setAttribute('aria-invalid', 'false');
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
    if (!EMAIL_PATTERN.test(value)) {
      setError('email', 'Please enter a valid email address such as name@example.com.');
      return false;
    }
    clearError('email');
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    var tooShort = value.length < 8;
    var missingDigit = !/\d/.test(value);
    if (tooShort || missingDigit) {
      if (tooShort && missingDigit) {
        setError('password', 'Password must be at least 8 characters and include at least one digit.');
      } else if (tooShort) {
        setError('password', 'Password must be at least 8 characters.');
      } else {
        setError('password', 'Password must include at least one digit.');
      }
      return false;
    }
    clearError('password');
    return true;
  }

  function validateConfirm() {
    if (confirmInput.value === '' || confirmInput.value !== passwordInput.value) {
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

    if (!(nameValid && emailValid && passwordValid && confirmValid)) {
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

    form.hidden = true;
    successDiv.hidden = false;
    successDiv.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
  });
})();
```

This looks complete. Let me review against all requirements once more.

1. `<main>` with `<h1>`, `<form id="signup" novalidate>` with fields #name (label "Full name"), #email (type email, label "Email"), #password (type password, label "Password"), #confirm (type password, label "Confirm password"), submit button "Create account". ✓

2. Every field has error element `<p id="<id>-error">` referenced by aria-describedby. ✓ (name-error, email-error, password-error, confirm-error)

3. Rules: ✓

4. On submit validate all; invalid gets aria-invalid=true and non-empty message; valid has no aria-invalid=true and empty error; if invalid, focus first invalid in order, nothing else. ✓

5. All valid: form hidden, #success visible with "Welcome, <trimmed name>!". Before, not visible. ✓ (hidden attribute initially)

6. No reload. ✓ (preventDefault)

7. WCAG 2 AA, colour contrast, while errors shown. ✓ (checked contrasts)

Let me double-check the "first invalid field in the order above" — order is name, email, password, confirm. My if/else chain checks name first, then email, etc. ✓

One concern: requirement 4 says "a valid field has no aria-invalid=true". I set aria-invalid="false" for valid. That's "no aria-invalid=true". ✓. And initial state is aria-invalid="false". Good.

Actually, wait — should I be concerned that setting aria-invalid="false" initially (before any validation) is technically claiming validity? It's a common pattern and not a violation. The requirement explicitly allows valid fields to have no aria-invalid=true, and false is fine. I'll keep it.

Let me reconsider whether the error paragraphs with role="alert" but empty content cause issues. role="alert" with empty content — no announcement. Fine. When content added, assertive announcement. Fine.

Hmm, one potential WCAG concern: role="alert" is assertive live region. That's fine, not a violation.

Let me reconsider: Is there any issue with the `<p>` used as `.field` wrapper vs `<div>`? I switched to `<div class="field">`. Let me use div. Good.

Let me also verify the HTML doesn't have nested interactive issues. div > label + input + p. Fine.

Now, let me reconsider the success message visibility requirement more carefully: "the form is hidden, and `<div id="success" role="status">` becomes visible". I set form.hidden=true and successDiv.hidden=false. The form is hidden (display:none). Success becomes visible. ✓. "Before that, #success is not visible." Initially hidden attribute present → display:none → not visible. ✓.

I think this is complete. Let me also add a tiny bit: maybe set focus to success for SR? Not needed. role=status announces.

Actually, let me reconsider the ordering for the success announcement once more. I set:
```
form.hidden = true;
successDiv.hidden = false;
successDiv.textContent = 'Welcome, ...!';
```
Making successDiv visible first (removing hidden), then setting text. This ensures the change is announced. Good.

But wait, there's a subtle issue: when I set `successDiv.hidden = false`, the div becomes display:block and takes up space. Then I set textContent. Both synchronous. Screen readers should announce. Good.

Alternatively, some prefer to keep text first. But visible-first is the recommended pattern for live regions that start hidden. I'll keep visible-first.

Hmm, actually, let me reconsider. There's a known gotcha: if you set textContent while the element is display:none, the change is not announced. If you then make it visible, the SR sees it as newly appearing (it wasn't in the tree before). When a status region appears with content, SRs typically announce it. So visible-first then text → SR announces the new content. Good.

Actually, even text-first then visible: when made visible, it appears in tree with content already set → SR announces the region appearing with its content. Either way works. Visible-first is marginally safer. Keep it.

Let me finalize and write out the three files.

Let me reconsider the body margin. I set `margin: 0 auto;` on body but body has no width, so margin:auto centers nothing meaningful. Let me just use padding and let main be centered. Actually `margin: 0 auto` on body without width does nothing. Let me remove it. Body: padding: 24px. main: margin: 0 auto with max-width. Good.

Let me also make the body text centered? No. main is centered via margin auto. Good.

Let me write final files.

Actually, let me reconsider the font sizes for accessibility. h1 at 1.625rem (~26px) is good. Body 1rem. Labels 1rem bold. Inputs 1rem. Error 1rem bold. Button 1rem. All readable, contrast good.

Let me reconsider: WCAG 1.4.11 non-text contrast for the focus outline and borders. Input border #333 on white = 12.6:1. Focus outline #005fcc on white = 5.99:1. Error border #7a0000 on white = 11.6:1. Button bg #005fcc white text = 5.99:1. All good.

Alright, finalizing.

Let me reconsider one more: the requirement says "each with a visible `<label for=...>`". My labels use `for="name"` etc. and are visible (display block). ✓.

Also, I should make sure the inputs have `id` matching `for`. name→name, email→email, password→password, confirm→confirm. ✓.

And aria-describedby points to error ids: name-error, etc. ✓.

Alright. Let me also double check I'm not missing the submit button text "Create account". ✓.

Let me write the final answer.

Actually, let me reconsider whether to include `autocomplete`. It's good practice and not prohibited. I'll keep them. They don't affect validation.

Let me also reconsider: should the form have an `action`? No. Without action and with preventDefault, no navigation. Good.

Let me write out the three files now.

Wait, I want to reconsider the `min-height: 1.2em` on .error. This reserves space even when empty, preventing layout shift when errors appear. But it also means when empty, there's a 1.2em gap. That's acceptable and improves UX (no jump). However, some might argue it creates unnecessary whitespace. It's fine. Actually, let me keep it small. 1.2em is about one line. Good.

Hmm, but actually, if I reserve space always, the form is a bit taller than needed when no errors. That's fine and consistent. Keep it.

Let me finalize.

Let me reconsider the color for focus outline once more to ensure it's distinct from the input border. Input border is #333 (dark gray). Focus outline is #005fcc (blue). Distinct. Good. When focused, blue ring appears around input. Good.

Also for the button, focus outline is same blue. Button bg is blue, so blue outline on blue bg might be low contrast. Let me check: #005fcc outline on #005fcc bg — same colour, contrast 1:1! That's bad. But with outline-offset: 2px, there's a gap showing the bg behind. The offset gap shows the surface (#f7f7f7) behind, so the blue outline sits partly on white surface. Actually the outline is drawn outside the border box with offset 2px, and the gap between border and outline shows the background (#f7f7f7). So the blue outline is on #f7f7f7 background in the offset gap. Contrast of #005fcc on #f7f7f7 = 10.73:1. Good. And where the outline overlaps the button edge... the outline is outside the box, so it's over the surface, not the button. Good.

Wait, outline-offset moves the outline outward, so it's drawn entirely outside the border edge, over whatever is behind (the surface). So the outline is on the surface. Good contrast. 

Actually, let me reconsider: outline-offset: 2px means the outline is 2px away from the border, so it's over the surface. The 2px gap shows surface. The outline (3px blue) is over surface. Contrast good. 

For inputs, outline-offset: 1px, outline over the surface (#f7f7f7) or the main's surface. Input is inside main which has bg #f7f7f7. So outline over #f7f7f7. Contrast 10.73:1. Good.

Alright, everything checks out. Let me write final.

Let me reconsider: do I need `type="email"` to have the email input type? Yes, requirement says type email. ✓. And type password for password and confirm. ✓. name is type text (implied). ✓.

Final answer below.

Let me make sure the code blocks are properly fenced and each file path on its own line.

I'll write:
index.html
```
...
```
style.css
```
...
```
app.js
```
...
```

Let me finalize.