Let me build a complete accessible sign-up form. Let me carefully go through the requirements.

1. `<main>` with `<h1>`, and `<form id="signup" novalidate>` with fields:
   - `#name` (label "Full name")
   - `#email` (type email, label "Email")
   - `#password` (type password, label "Password")
   - `#confirm` (type password, label "Confirm password")
   - submit button "Create account"

2. Every field has `<p id="<field id>-error">` referenced by `aria-describedby`.

3. Rules:
   - name: not empty after trimming
   - email: matches `^[^\s@]+@[^\s@]+\.[^\s@]+$`
   - password: at least 8 chars and at least one digit
   - confirm: equal to password (and not empty)

4. On submit, validate all fields:
   - invalid field gets `aria-invalid="true"` and non-empty message
   - valid field has no `aria-invalid="true"` and empty error element
   - if anything invalid, keyboard focus moves to FIRST invalid field (in order above) and nothing else happens

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`. Before that, `#success` is not visible.

6. Page must not reload or navigate on submit.

7. No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors are shown.

Let me write the HTML.

For accessibility, I need to:
- Use proper labels
- Use aria-describedby
- Use aria-invalid
- The error messages should be associated. A common pattern is to use `aria-live` on the error message and set aria-describedby to point to the error element.
- Use `aria-errormessage` maybe. But the requirement says error element referenced by aria-describedby.

Let me think about the color contrast. I need to make sure:
- Text colors have sufficient contrast (4.5:1 for normal text)
- Error messages and focus indicators have sufficient contrast
- The error styling shouldn't rely on color alone (use text too)

Let me pick a color scheme:
- Background: white or very light
- Text: dark (#1a1a1a or similar)
- Primary color for button: dark blue or similar
- Error color: a dark red (#b00020 or #c62828) which has good contrast on white

Let me make sure the error message text has good contrast. A common accessible error red is #b30000 or #c62828. Let me use #b71c1c (dark red) which has contrast ratio about 6.7:1 on white. Actually let me compute.

Actually, let me use a simpler approach. I'll use dark text for everything and a distinct error color that passes contrast.

Let me use:
- Error text color: #a82020 or #b71c1c
- Focus outline: 3px solid with high contrast

Let me now think about the "nothing else happens" requirement. When submit is invalid, focus moves to first invalid field and nothing else happens. This means I should prevent default, validate, and if invalid set aria-invalid and error messages and focus. If valid, hide form and show success.

Let me also consider: the requirement says "a valid field has no aria-invalid="true" and an empty error element". So when validating, I should clear all error elements and aria-invalid first, then set them for invalid ones.

Let me write the JS.

```js
document.addEventListener('DOMContentLoaded', () => {
  const form = document.getElementById('signup');
  const name = document.getElementById('name');
  const email = document.getElementById('email');
  const password = document.getElementById('password');
  const confirm = document.getElementById('confirm');
  const success = document.getElementById('success');

  const emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function setError(field, message) {
    const errorEl = document.getElementById(field.id + '-error');
    if (message) {
      field.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
    } else {
      field.removeAttribute('aria-invalid');
      errorEl.textContent = '';
    }
  }

  function validateName() {
    if (name.value.trim() === '') {
      setError(name, 'Please enter your full name.');
      return false;
    }
    setError(name, '');
    return true;
  }

  function validateEmail() {
    if (!emailPattern.test(email.value.trim())) {
      setError(email, 'Please enter a valid email address.');
      return false;
    }
    setError(email, '');
    return true;
  }

  function validatePassword() {
    const value = password.value;
    if (value.length < 8) {
      setError(password, 'Password must be at least 8 characters.');
      return false;
    }
    if (!/\d/.test(value)) {
      setError(password, 'Password must contain at least one digit.');
      return false;
    }
    setError(password, '');
    return true;
  }

  function validateConfirm() {
    const value = confirm.value;
    if (value === '' || value !== password.value) {
      setError(confirm, 'Passwords do not match.');
      return false;
    }
    setError(confirm, '');
    return true;
  }

  form.addEventListener('submit', (e) => {
    e.preventDefault();

    const nameOk = validateName();
    const emailOk = validateEmail();
    const passwordOk = validatePassword();
    const confirmOk = validateConfirm();

    if (!nameOk || !emailOk || !passwordOk || !confirmOk) {
      if (!nameOk) name.focus();
      else if (!emailOk) email.focus();
      else if (!passwordOk) password.focus();
      else if (!confirmOk) confirm.focus();
      return;
    }

    // All valid
    form.hidden = true;
    success.textContent = 'Welcome, ' + name.value.trim() + '!';
    success.classList.add('is-visible');
  });
});
```

Wait, the order of validation matters for the "first invalid field" logic. The order above is: name, email, password, confirm. So I validate in that order and focus on the first invalid. My logic does that.

But wait, there's a subtlety. The confirm validation depends on password. If password is invalid, confirm would also be "invalid" in some sense. But per the rules, confirm must equal password. If password is empty and confirm is empty, they'd be equal, so confirm would pass... but the rule says "confirm: equal to password (and not empty)". So if both empty, confirm is empty which violates "not empty". Actually if password is empty and confirm is empty, they're equal but confirm is empty, so it should fail. Let me handle that: `value === '' || value !== password.value`. If both empty, value === '' so it fails. Good.

But actually, if password is invalid (say too short) and confirm matches, should confirm be considered valid? The requirement says validate all fields. If password is invalid, we focus on password (first invalid) and return. The confirm field's validity doesn't matter in that case because we return early after setting focus. But we still validate all fields and set their aria-invalid/error states. Hmm, "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So we validate all, mark them, but only focus on the first. The rest get their states set but no focus. That's fine.

Actually wait, let me reconsider. If password is invalid, and we validate confirm against password.value (which is the current input), confirm might match or not. That's fine, we just report it. The focus goes to password. Good.

Now for accessibility and the success div. The requirement says `<div id="success" role="status">`. role="status" is an aria-live region (polite by default). When it becomes visible with content, screen readers will announce it. Good. I should make sure it's hidden initially.

For hiding: The requirement says form is hidden and success becomes visible. I can use CSS. Let me have a class `.is-hidden` or use the `hidden` attribute. Actually, using the `hidden` attribute on the form and showing success via a class. But I want to control visibility with CSS for the success div.

Let me set up CSS:
- `#success` initially `display: none;`
- When `.is-visible` added, `display: block;`

For the form, I can set `form.hidden = true` which adds the hidden attribute (display:none). That works.

Actually, let me reconsider using `hidden` attribute vs a CSS class. The `hidden` attribute is fine and accessible. Let me use it for the form.

Now, let me think about whether the success message should be announced. role="status" implies aria-live="polite". When we set textContent and make it visible, the live region will announce. Good.

Let me also add `aria-live` explicitly? role="status" already sets polite live region. I'll keep role="status".

Now, let me think about the error association more. The requirement says each field's `aria-describedby` references the error element. So:

```html
<label for="name">Full name</label>
<input type="text" id="name" aria-describedby="name-error" ...>
<p id="name-error" ...></p>
```

For aria-describedby to work with the error message being announced, it's good practice. But an empty aria-describedby pointing to an empty element is fine.

Also, I should probably add `aria-live="polite"` to the error paragraphs so that when they get text, it's announced. But the requirement doesn't strictly ask. However, for good accessibility (WCAG), having the error messages announced when they appear is recommended. But the requirement says "On submit, validate all fields" - errors appear on submit, not on input. So aria-live on error would announce on submit. That's good.

Actually, let me reconsider. There's a common pattern to add inline validation on input. But the requirement specifically says "On submit, validate all fields". So I'll only validate on submit. I won't add live input validation. This keeps it simple and matches requirements.

Hmm, but should I add aria-live to error messages? If I do, when the user submits and an error appears, it'll be announced. That's good accessibility. Let me add `aria-live="polite"` to error paragraphs. Actually, wait - if the error element is referenced by aria-describedby AND has aria-live, that's fine.

Actually, there might be a subtle issue. Let me not overcomplicate. The key WCAG requirements:
- 1.1.1 Non-text Content - N/A
- 1.3.1 Info and Relationships - labels, structure
- 1.3.5 Identify Input Purpose - maybe autocomplete attributes
- 1.4.3 Contrast (Minimum) - 4.5:1 for text
- 1.4.11 Contrast (Non-text) - UI components, focus indicators
- 2.4.7 Focus Visible - focus indicator
- 3.3.1 Error Identification - error identified in text
- 3.3.2 Labels or Instructions - labels
- 4.1.2 Name, Role, Value - aria-invalid, aria-describedby

Let me add autocomplete attributes for good measure (1.3.5):
- name: autocomplete="name"
- email: autocomplete="email"
- password: autocomplete="new-password"
- confirm: autocomplete="new-password"

These are recommended by WCAG 2.1 1.3.5.

For 3.3.1 Error Identification: The error should be identified in text. My error messages are text. Good. Also using aria-invalid helps.

For 4.1.2 Name, Role, Value: aria-invalid is a valid state. aria-describedby associates. Good.

Let me make sure the focus indicator is visible. I'll add:
```css
:focus-visible {
  outline: 3px solid #005fcc;
  outline-offset: 2px;
}
```

Wait, but with novalidate and focus moving to first invalid field, the focus-visible will show. Good.

Now let me think about color contrast carefully.

Color scheme:
- Page background: #ffffff (white)
- Text color: #1b1b1b (very dark) - contrast on white is very high
- Heading: #1b1b1b
- Inputs: white background, border #767676 (dark gray, contrast ~7:1 on white) - actually borders need 3:1 for non-text. #767676 on white is 5.74:1. Good.
- Button: background #1b3a5b (dark blue), text white. Contrast of white on #1b3a5b? Let me compute roughly. #1b3a5b is dark. White on it should be > 4.5:1. Let me verify: #1b3a5b = rgb(27, 58, 91). Relative luminance... it's dark, so white text has high contrast. Good.
- Error color: Let me use #b30000 or #a82020. Let me use a color with good contrast. #b71c1c (dark red) on white: rgb(183, 28, 28). Relative luminance of (183,28,28)... Let me compute.

Actually, let me just pick safe colors. A widely-used accessible error red is #c62828 (Material Dark Red 800). White text on #c62828? But I'm using error red for text, not as background. Error red text on white background: #c62828 on white. Contrast ratio?

Let me compute luminance for #c62828:
- R=198, G=40, B=40
- Normalize: R=198/255=0.776, G=40/255=0.157, B=40/255=0.157
- Linearize:
  - R: ((0.776+0.055)/1.055)^2.4 = (0.831/1.055)^2.4 = (0.7877)^2.4. ln(0.7877)=-0.2387, *2.4=-0.5729, e^-0.5729=0.564
  - G: ((0.157+0.055)/1.055)^2.4 = (0.212/1.055)^2.4 = (0.201)^2.4. ln(0.201)=-1.605, *2.4=-3.852, e^-3.852=0.0212
  - B: same as G = 0.0212
- L = 0.2126*0.564 + 0.7152*0.0212 + 0.0722*0.0212
  = 0.1199 + 0.01516 + 0.00153
  = 0.1366
- White L = 1.0
- Contrast = (1.0 + 0.05)/(0.1366 + 0.05) = 1.05/0.1866 = 5.63:1

So #c62828 gives 5.63:1 on white. That passes AA for normal text (4.5:1). Good. But for the error message, I might want it a bit darker to be safe, especially at smaller sizes. Let me use #a82020 or #b71c1c.

Let me use #a82020:
- R=168, G=32, B=32
- R=168/255=0.659, G=32/255=0.1255, B=0.1255
- Linearize:
  - R: ((0.659+0.055)/1.055)^2.4 = (0.714/1.055)^2.4 = (0.6768)^2.4. ln(0.6768)=-0.3905, *2.4=-0.937, e^-0.937=0.392
  - G: ((0.1255+0.055)/1.055)^2.4=(0.1805/1.055)^2.4=(0.1711)^2.4. ln(0.1711)=-1.765,*2.4=-4.236,e^-4.236=0.0145
  - B: 0.0145
- L=0.2126*0.392+0.7152*0.0145+0.0722*0.0145=0.0833+0.01037+0.001047=0.0947
- Contrast=(1.05)/(0.0947+0.05)=1.05/0.1447=7.26:1

So #a82020 gives 7.26:1. Even better. Let me use #a82020 for error text.

Actually, let me reconsider the whole design. Let me make error messages in a dark red color with good contrast, and also use an icon or text prefix like "⚠" or just the message. Since WCAG 3.3.1 requires error in text, I'll just use text.

Let me also consider the input border for invalid fields. I'll change border color to the error red and add a visible indicator. But border color #a82020 on white input - that's non-text UI component, needs 3:1. #a82020 on white is 7.26:1, passes.

Actually, for focus, the focus-visible outline should be clearly visible. Let me use a strong outline.

Let me also think about whether I need to handle the case where the success message should be announced. role="status" is a live region. Good.

Let me also add a heading. The requirement: `<main>` with `<h1>`. Let me put a title like "Create your account".

Let me write the HTML:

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
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error" required>
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error" required>
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error" required>
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error" required>
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" aria-live="polite"></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, I used `role="alert"` on the error paragraphs. role="alert" implies aria-live="assertive" and also makes the current content announced. That's good for errors. But I also added aria-live="polite" which would be overridden by role="alert". Let me just use role="alert" and remove aria-live="polite" to avoid conflict. Actually role="alert" sets it to assertive and also announces on content change. Let me use role="alert".

Hmm, but there's a subtlety: role="alert" announces the initial content when the region is created if it has content, but since it starts empty, it won't. When we add text, it announces. Good.

Actually, let me reconsider. The requirement says the error element is referenced by aria-describedby. Using role="alert" alongside is fine and improves accessibility. Let me keep role="alert".

But wait - does role="alert" conflict with aria-describedby? No, they're independent. aria-describedby associates the description, role="alert" makes it a live region. Both fine.

Now, one concern: The requirement says "a non-empty message in its error element" for invalid and "an empty error element" for valid. My JS sets textContent to message or ''. Good.

Let me reconsider the success div visibility. Initially `#success` should not be visible. I'll use `display: none`. When valid, I set a class `is-visible` that does `display: block` (or flex). And I set form.hidden = true.

Actually, let me use the `hidden` attribute approach consistently. For success, I'll toggle a class. Let me use CSS.

Let me write CSS:

```css
:root {
  --color-bg: #ffffff;
  --color-text: #1a1a1a;
  --color-border: #6b6b6b;
  --color-error: #a82020;
  --color-primary: #143d5c;
  --color-primary-text: #ffffff;
  --color-focus: #0a5fff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--color-bg);
  color: var(--color-text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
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
  gap: 0.375rem;
}

label {
  font-weight: 600;
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: #fff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0;
  color: var(--color-error);
  font-weight: 600;
  min-height: 1.2em; /* reserve space so layout doesn't jump */
}

.error:not(:empty)::before {
  content: "⚠ ";
}

button {
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-primary-text);
  background: var(--color-primary);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: #0d2c42;
}

button:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  display: none;
  padding: 1.25rem;
  background: #eef4ee;
  border: 2px solid #3a6b3a;
  border-radius: 4px;
  color: #14391a;
  font-weight: 600;
}

#success.is-visible {
  display: block;
}
```

Wait, the success background #eef4ee with text #14391a - let me check contrast. #14391a is very dark green. On #eef4ee (very light). Contrast should be high. Let me verify roughly. #14391a = rgb(20, 57, 26). That's very dark. On light bg, contrast is high, > 4.5:1. Good. Actually let me just use dark text on light background for the success box to be safe.

The warning icon "⚠" - is that an image that needs alt? It's a text character (U+26A0). With role="alert" on the paragraph, the text is announced. But the ⚠ character might be announced as "warning symbol" or ignored by some screen readers. To be safe, I could add aria-hidden. But it's inside the paragraph which is role="alert". Hmm. Actually, let me not add the icon to keep it clean and avoid screen reader announcements of the symbol. Or I can make the label part of the message. Let me reconsider.

Actually, the requirement is just that the error element has a non-empty message. Let me keep it simple without the icon to avoid any screen reader issues. Or I could use a visually distinct approach. Let me drop the icon to keep it clean and accessible.

Actually, let me reconsider reserving space with min-height. That's a nice touch to prevent layout shift. But it might look odd with empty errors. It's fine—min-height just reserves space. Let me keep it but make it subtle. Actually, let me remove it to keep things simple, or keep a small one. I'll keep a small min-height to reduce layout shift when errors appear. Hmm, but the requirement doesn't mention layout shift. Let me keep it minimal—I'll remove min-height to avoid visual oddness. Actually, reserving space is good UX. Let me keep a small min-height.

Wait, actually there might be an issue with the "⚠ " prefix and aria-live. Let me just not use the prefix. Keep it clean.

Let me reconsider the focus outline color #0a5fff on white/gray. Contrast of blue outline on the input... focus outlines don't strictly need contrast against background in all interpretations, but WCAG 1.4.11 non-text contrast applies to UI components. A focus indicator should be visible. Let me use a darker, more visible focus color. #0a5fff is a medium blue. On white it might be ~2.8:1. Hmm. But focus indicators are often exempt from strict contrast if they have a "paint thickness" of at least 2px around the perimeter. My outline is 3px. Per WCAG 1.4.11, a focus indicator meets contrast if it has a 2px uniform outline OR 30% opacity. Actually the guideline says: "Visual presentation of a focused user interface component has a contrast ratio of at least 3:1 against adjacent colors, OR a focus indicator contains a 2 pixel (CSS pixels) outline region OR is contained within a region of at least 2px outline."

So with a 3px outline, it qualifies under the exception regardless of contrast. But to be safe and clear, let me use a darker focus color like #003d7a or use a black/dark outline. Let me use a focus color that's clearly visible: I'll use a 3px solid outline with a dark blue #004080 or even use a combination. Let me use `--color-focus: #005a9c` maybe. Actually, let me use a very visible one. I'll go with a dark outline: outline 3px solid #003d7a with offset. Or I could do a black outline. Let me use #004080.

Hmm, let me just make it clearly visible. I'll use a 3px solid outline in a dark blue #003366. That's very visible on white and gray.

Actually, let me reconsider. Many accessible designs use a 2px dark outline plus an outer glow. Let me keep it simple: 3px solid outline offset by 2px. Color: I'll pick #004080 (dark blue). Contrast on white ~ 6:1. Good.

Let me finalize focus color as #004080.

Hmm wait, but the button background is #143d5c (dark blue). A dark blue outline on dark blue button hover... but focus is separate from hover. When focused, the outline is offset by 2px so it sits outside the button against the page background (white). So it'll be visible. Good.

Now let me double check the button text contrast. White (#fff) on #143d5c. #143d5c = rgb(20, 61, 92). Luminance:
- R=20/255=0.0784, linearize: since <0.03928, R_lin=0.0784/12.92=0.00607
- G=61/255=0.239, linearize: ((0.239+0.055)/1.055)^2.4=(0.294/1.055)^2.4=(0.2787)^2.4. ln(0.2787)=-1.277,*2.4=-3.065,e^-3.065=0.0466
- B=92/255=0.3607, linearize: ((0.3607+0.055)/1.055)^2.4=(0.4157/1.055)^2.4=(0.394)^2.4. ln(0.394)=-0.931,*2.4=-2.235,e^-2.235=0.107
- L=0.2126*0.00607+0.7152*0.0466+0.0722*0.107=0.00129+0.03333+0.007725=0.04234
- Contrast=(1.05)/(0.04234+0.05)=1.05/0.09234=11.37:1

Great, white on #143d5c is 11.37:1. 

Button hover #0d2c42 is darker, even higher contrast. Good.

Now let me reconsider: should the button have a hover state that reduces contrast? #0d2c42 is darker than #143d5c, so contrast increases. Good.

Now, the input border #6b6b6b on white. That's non-text UI component, needs 3:1. #6b6b6b = rgb(107,107,107). Luminance: 107/255=0.4196, linearize: ((0.4196+0.055)/1.055)^2.4=(0.4746/1.055)^2.4=(0.4499)^2.4. ln(0.4499)=-0.7985,*2.4=-1.916,e^-1.916=0.147. L=0.147. Contrast=(1.05)/(0.147+0.05)=1.05/0.197=5.33:1. Passes 3:1. Good.

Now the error border #a82020 on white input: 7.26:1, passes. Good.

Let me double-check the success box. Background #eef4ee, text #14391a. 
#14391a = rgb(20,57,26). Very dark. Luminance low. Contrast with #eef4ee (very light, near white) will be high, >7:1. Good. Border #3a6b3a on #eef4ee: #3a6b3a=rgb(58,107,58). Luminance: 58/255=0.2275 linearize ((0.2275+0.055)/1.055)^2.4=(0.2825/1.055)^2.4=(0.2678)^2.4. ln(0.2678)=-1.318,*2.4=-3.163,e^-3.163=0.0423. R=58 same=0.0423. B=58 same=0.0423. L=0.0423 (all channels same since R=G=B? No, R=58,G=107,B=58). Let me redo: R=58/255=0.2275→0.0423, G=107/255=0.4196→0.147, B=58/255=0.2275→0.0423. L=0.2126*0.0423+0.7152*0.147+0.0722*0.0423=0.009+0.1051+0.00305=0.117. Contrast with #eef4ee... #eef4ee is very light. Let me compute its luminance. #eef4ee=rgb(238,244,238). All near 240. 240/255=0.941, linearize((0.941+0.055)/1.055)^2.4=(0.996/1.055)^2.4=(0.944)^2.4. ln(0.944)=-0.0576,*2.4=-0.138,e^-0.138=0.871. So L≈0.871. Contrast of border #3a6b3a on #eef4ee=(0.871+0.05)/(0.117+0.05)=0.921/0.167=5.51:1. Passes 3:1. Good.

Actually, the success border isn't critical, but good that it passes.

Now let me reconsider the label font-weight 600 and error font-weight 600. Labels need to be associated properly. Good.

Let me reconsider: The requirement says "each with a visible `<label for=...>`". My labels are visible. Good.

Now, one more accessibility consideration: The form fields have `required` attribute. But the form has `novalidate`, so required is ignored by the browser. That's fine; I'm doing custom validation. But should I keep `required`? It doesn't hurt. Actually with novalidate, the required attribute is not enforced. I'll keep it for semantic completeness but it's optional. Actually, let me keep it—no harm.

Hmm, wait. Actually there could be an issue: if I keep `required` but the field is empty and novalidate is set, the browser won't block. My JS handles it. Fine. Let me keep required for good measure.

Now let me reconsider the "nothing else happens" requirement. On invalid submit: preventDefault, validate all, set states, focus first invalid, return. Nothing else. Good. On valid: hide form, show success. Good.

Let me also make sure that when the form is hidden, the success div is shown. And that the success div is not visible before. Initially `#success` has display:none. Good.

Let me also consider: should I focus the success region or the h1 after success? The requirement doesn't say. role="status" live region will announce. I could optionally move focus, but it's not required. I'll leave it. Actually, to be safe for accessibility, the live region announcement handles it. But some might want focus moved. The requirement says nothing about it, so I'll leave focus where it is (on the submit button). That's fine.

Hmm, actually, let me reconsider. When form is hidden while button is focused, the button is no longer in the tab order, but focus... when you hide an element with the hidden attribute, the browser moves focus to the body. That's fine. The live region announces. Good.

Now let me also think: the requirement says the success div has role="status". role="status" is a polite live region. Good. I'll keep aria-live implicit via role. I could also add aria-live="polite" explicitly but role="status" implies it. Let me just use role="status".

Let me now also double-check: "Before that, `#success` is not visible." So initially display:none. Good. And after success, display:block (via is-visible class). Good.

Let me reconsider whether to use `form.hidden = true` or a CSS class. Using the `hidden` property/attribute is clean and semantic. Let me use `form.hidden = true`. Actually, in the HTML the form is visible. After success, set form.hidden = true. Good.

Wait, but there's a subtlety: if I set form.hidden=true, the form disappears. Good. And success shows. Good.

Let me also think about whether the success message should be set before or after showing. I'll set textContent then add is-visible class. Order doesn't matter much. Let me set text first, then class.

Actually, for the live region to announce properly, setting textContent triggers the announcement. Let me set text then add class. Fine.

Now, let me reconsider the validation order and the "first invalid field" logic once more. The order is name, email, password, confirm. I validate in that order. If name invalid → focus name. Else if email invalid → focus email. Else if password invalid → focus password. Else if confirm invalid → focus confirm. This correctly focuses the first invalid field in order. Good.

But wait, there's a subtle issue with password and confirm. If password is invalid (e.g., too short) and confirm is also invalid (doesn't match or empty), the first invalid in order is password, so focus password. Correct.

If password is valid but confirm invalid, focus confirm. Correct.

Now, what if password is valid and confirm is empty? Then confirm is invalid (empty rule), focus confirm. Correct.

Let me also handle: what if password is empty (invalid) and confirm is empty? Both invalid. First invalid in order is name→email→password. Password invalid → focus password. Good.

Alright.

Let me also reconsider: the requirement says confirm must be "equal to password (and not empty)". So:
```js
function validateConfirm() {
  if (confirm.value === '' || confirm.value !== password.value) {
    setError(confirm, 'Passwords do not match.');
    return false;
  }
  setError(confirm, '');
  return true;
}
```
If confirm is empty, it fails with "Passwords do not match." That's a reasonable message. Alternatively "Please confirm your password." Let me use a message that covers both. "Passwords do not match." is fine when they differ. When empty, "Please confirm your password." might be better. But to keep it simple, I'll use "Passwords do not match." Actually, if confirm is empty and password is non-empty, they don't match, so "Passwords do not match." is accurate. If both empty, "do not match" is a bit odd but acceptable. Let me use "Please confirm your password." Hmm. Let me just use "Passwords do not match." for simplicity, or a combined message. I'll use "Passwords do not match." Actually let me make it clearer: "Passwords do not match." works for both cases reasonably. I'll keep it.

Hmm, let me reconsider. When confirm is empty and password is non-empty, "Passwords do not match." is accurate. When both empty, it's a bit misleading but the user can infer. I'll keep "Passwords do not match."

Actually, let me use "Please confirm your password." as it's more accurate for the empty case and still understandable. But for the mismatch case, "Please confirm your password." is also fine. Let me use "Passwords do not match." — it's the most common. I'll go with that.

Now let me finalize all files.

Let me reconsider the error message prefix icon. I decided to remove it. But I had CSS `.error:not(:empty)::before { content: "⚠ "; }`. Let me remove that to avoid screen reader issues. Actually, let me keep the design clean without it.

Wait, but I want the error to be visually distinct even for colorblind users. The error is in red AND in the error paragraph below the field, AND the input border turns red. So it's not color-only. Good. The text message itself is the primary indicator. Good for WCAG 1.4.1 and 3.3.1.

Let me also make sure the error paragraph has enough contrast as text. #a82020 on white: 7.26:1. Good.

Now, let me reconsider the `role="alert"` on error paragraphs. When the paragraph is empty initially and referenced by aria-describedby, screen readers won't announce anything. When we add text via JS, role="alert" announces it. Good. But there's a subtlety: role="alert" + aria-describedby. The aria-describedby is read when the field gets focus. The role="alert" announces when content changes. Both fine.

Actually, wait. There's a potential double-announcement concern: when the field has aria-describedby pointing to an element that also is role="alert" with the message... When the user focuses the field, the description is announced. But at submit time, the field isn't necessarily focused (only the first invalid is). For the first invalid field, focus moves to it, and its aria-describedby (the error) is announced. Plus role="alert" announces the error text. Could be a slight redundancy but not harmful. Actually, it might announce twice. Hmm. Let me think.

When focus moves to the first invalid field, the screen reader reads the label and the aria-describedby content. Since aria-describedby points to name-error which now has text, it announces the message. Also role="alert" announces it. So the message might be announced twice. This is a minor issue and generally acceptable. But to be clean, I could avoid role="alert" and rely on aria-describedby. But then the error wouldn't be announced for fields that don't get focus.

Actually, the standard pattern (e.g., from web.dev) uses both aria-describedby AND role="alert" (or aria-live) on the error message. The double announcement is usually fine because screen readers handle it. Actually, many implementations use `aria-live="polite"` on the error container. Let me reconsider.

Hmm, let me think about what's cleanest. The web.dev article "Client-side validation" uses this pattern:
- Input has `aria-describedby` pointing to the error message element.
- Error message element has `aria-live="polite"` (or `role="alert"`).
- On error, set the error text.

The double announcement (via focus describing + live region) is acceptable and common. I'll keep role="alert" for assertive announcement so errors are announced immediately on submit.

Actually, let me reconsider using role="alert" vs aria-live="polite". For errors that appear on submit, assertive (role="alert") makes sense because it interrupts. But since the user just clicked submit, polite might be fine too. Let me use role="alert" for errors (assertive, interrupts) and role="status" for success (polite). This matches the semantics.

OK here's my concern about double announcement but it's minor and standard. Let me proceed.

Actually, let me reconsider. I want to be careful about WCAG compliance and not introduce issues. The double announcement isn't a WCAG violation. So it's fine.

Let me also add `aria-live` consideration for the whole thing. I think it's good.

Now let me also make sure I'm not missing: "No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors are shown." So I need to ensure contrast is fine when errors shown. The error text #a82020 on white is 7.26:1. The input border red on white is 7.26:1. Good. The focus outline is 3px which qualifies under the exception. Good.

Let me also ensure the success box text contrast. #14391a on #eef4ee. Let me compute. #14391a=rgb(20,57,26). Luminance:
- R=20/255=0.0784→0.00607 (linearize: 0.0784<0.03928? No, 0.0784>0.03928, so ((0.0784+0.055)/1.055)^2.4=(0.1334/1.055)^2.4=(0.1264)^2.4. ln(0.1264)=-2.069,*2.4=-4.966,e^-4.966=0.00697)

Hmm let me redo. The linearize formula: if c <= 0.03928 (i.e., c/255 <= 0.03928 → c <= 10.02), use c/12.92; else use ((c/255+0.055)/1.055)^2.4.

R=20: 20/255=0.0784 > 0.03928, so ((0.0784+0.055)/1.055)^2.4 = (0.1334/1.055)^2.4 = (0.12641)^2.4. 
ln(0.12641) = -2.0688. *2.4 = -4.965. e^-4.965 = 0.00698.
G=57: 57/255=0.2235 > 0.03928, ((0.2235+0.055)/1.055)^2.4=(0.2785/1.055)^2.4=(0.2640)^2.4.
ln(0.264)=-1.3318,*2.4=-3.196,e^-3.196=0.0409.
B=26: 26/255=0.10196>0.03928, ((0.10196+0.055)/1.055)^2.4=(0.15696/1.055)^2.4=(0.14878)^2.4.
ln(0.14878)=-1.905,*2.4=-4.572,e^-4.572=0.01034.
L=0.2126*0.00698+0.7152*0.0409+0.0722*0.01034=0.001484+0.02925+0.000747=0.03148.

Success bg #eef4ee=rgb(238,244,238). 
238/255=0.9333, ((0.9333+0.055)/1.055)^2.4=(0.9883/1.055)^2.4=(0.9368)^2.4. ln(0.9368)=-0.0653,*2.4=-0.1567,e^-0.1567=0.855.
244/255=0.9569, ((0.9569+0.055)/1.055)^2.4=(1.0119/1.055)^2.4=(0.9592)^2.4. ln(0.9592)=-0.04166,*2.4=-0.09999,e^-0.1=0.9048.
238 again: 0.855.
L=(0.2126*0.855+0.7152*0.9048+0.0722*0.855)=0.1818+0.6471+0.0617=0.8906.

Contrast of #14391a on #eef4ee=(0.8906+0.05)/(0.03148+0.05)=0.9406/0.08148=11.54:1. 

Now let me reconsider whether I should reduce risk by using black text on the success box. #14391a on #eef4ee is 11.54:1, great. Keep it.

Alright, let me also reconsider the page body text color #1a1a1a on white. Very high contrast (~18:1). Good.

Now, let me write the final files.

One more thing: the `<title>`. I set it to "Create your account". Good, non-empty title.

Let me also reconsider: the requirement says the form should have fields in this order: name, email, password, confirm, then submit button. My HTML has that order. Good.

Let me reconsider the `type="email"` on the email input. With novalidate, the browser won't validate the email format, but it still sets the input type. That's fine. My custom validation uses the regex. Good.

Now, let me reconsider: should the error messages be shown only on submit, or also cleared on input? The requirement says "On submit, validate all fields". It doesn't mention input-time validation. So I'll only validate on submit. But should I clear errors as the user types? Not required. I'll leave errors until next submit. Actually, that could be slightly annoying but it's what's required. Let me keep it simple: validate only on submit.

Hmm, but consider: user fills name correctly, submits with other errors, error shows for email. Then user fixes email and submits again. My validateEmail clears the email error (sets to '') since it's now valid. And re-validates all. Good. So on each submit, all fields are re-validated and states reset. Good.

Let me make sure my validate functions reset properly. Each setError with '' removes aria-invalid and clears text. And each validate function calls setError with '' when valid. So on each submit, every field is either marked invalid with message or cleared. Good. This satisfies "a valid field has no aria-invalid and empty error element."

Let me finalize.

Actually, let me reconsider the success div and form hiding. When I set `form.hidden = true`, the form is removed from layout. The success div shows below the h1. Good.

Let me also add a small transition? Not necessary. Keep it simple.

Let me write the final code.

For app.js, let me wrap in DOMContentLoaded or put script at end of body (it's at end). Since script is at the end of body, the DOM is parsed. But to be safe, I'll use DOMContentLoaded or just query at the top. Since script is last, elements exist. But wrapping in DOMContentLoaded is safer. Let me use DOMContentLoaded.

Actually, the script tag is right before </body>, so all elements are available. But DOMContentLoaded is cleaner. Let me use it.

Let me write:

```js
document.addEventListener('DOMContentLoaded', () => {
  const form = document.getElementById('signup');
  const nameInput = document.getElementById('name');
  const emailInput = document.getElementById('email');
  const passwordInput = document.getElementById('password');
  const confirmInput = document.getElementById('confirm');
  const success = document.getElementById('success');

  const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function setFieldState(input, message) {
    const errorEl = document.getElementById(input.id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      errorEl.textContent = '';
    }
  }

  function validateName() {
    if (nameInput.value.trim() === '') {
      setFieldState(nameInput, 'Please enter your full name.');
      return false;
    }
    setFieldState(nameInput, '');
    return true;
  }

  function validateEmail() {
    if (!EMAIL_PATTERN.test(emailInput.value.trim())) {
      setFieldState(emailInput, 'Please enter a valid email address.');
      return false;
    }
    setFieldState(emailInput, '');
    return true;
  }

  function validatePassword() {
    const value = passwordInput.value;
    if (value.length < 8) {
      setFieldState(passwordInput, 'Password must be at least 8 characters.');
      return false;
    }
    if (!/\d/.test(value)) {
      setFieldState(passwordInput, 'Password must contain at least one digit.');
      return false;
    }
    setFieldState(passwordInput, '');
    return true;
  }

  function validateConfirm() {
    if (confirmInput.value === '' || confirmInput.value !== passwordInput.value) {
      setFieldState(confirmInput, 'Passwords do not match.');
      return false;
    }
    setFieldState(confirmInput, '');
    return true;
  }

  form.addEventListener('submit', (event) => {
    event.preventDefault();

    const nameValid = validateName();
    const emailValid = validateEmail();
    const passwordValid = validatePassword();
    const confirmValid = validateConfirm();

    if (!(nameValid && emailValid && passwordValid && confirmValid)) {
      if (!nameValid) nameInput.focus();
      else if (!emailValid) emailInput.focus();
      else if (!passwordValid) passwordInput.focus();
      else confirmInput.focus();
      return;
    }

    form.hidden = true;
    success.textContent = 'Welcome, ' + nameInput.value.trim() + '!';
    success.classList.add('is-visible');
  });
});
```

This looks good.

Now, one concern: when the form is valid and we hide it, the submit button loses focus (browser moves focus to body). The success live region announces. Good.

Let me reconsider: is there any issue with `form.hidden = true` when the form is inside main? No.

Let me reconsider the accessibility of the success region. role="status" with aria-live implicit polite. When content changes, it's announced. Good. But the region starts display:none. Does a live region that's display:none announce? When we add is-visible (display:block), the content is already set. Screen readers announce live region content changes regardless of visibility, I believe. Actually, some screen readers may not announce content in a display:none region until it becomes visible. But since we set textContent before/after adding the class, the live region should pick it up. Let me set textContent first, then add class. That way when it becomes visible, content is ready. Actually, the order: I set textContent then add class. Good.

Hmm, actually there's nuance: aria-live regions announce when the content changes. If the element is display:none when content changes, behavior varies. To be safe, set textContent, then make visible. I do that. Good.

Now let me also double check: the requirement says success div should contain text "Welcome, <trimmed name>!". My code: 'Welcome, ' + nameInput.value.trim() + '!'. For "Ada Lovelace" → "Welcome, Ada Lovelace!". Matches the example. Good.

Let me finalize the CSS. Let me reconsider the `.error` min-height. I'll keep a small one to reserve space. Actually, let me reconsider—if errors are usually shown, reserving space prevents jump. But empty errors with min-height would push the input down slightly. That's fine. Let me set min-height: 1.2em. Actually, let me reconsider—the label is above, input below, error below input. With min-height on error, when empty it still reserves ~1.2em space. That's a consistent layout. Good. But it might look like there's a gap. It's subtle. Let me keep it small or remove. I'll keep min-height: 0.9em to be subtle. Actually, let me just remove min-height to keep it clean and avoid any visual oddness. The layout shift on submit is minor. Hmm, but layout shift could be a minor a11y concern (not WCAG violation though). Let me keep a small min-height for stability. I'll use min-height: 1.25rem. Hmm, that might be too much. Let me use min-height: 1.2em.

Actually, you know what, let me keep it. It improves UX. min-height: 1.2em.

Wait, but with min-height and empty content, there's always a gap below inputs. That's actually fine and common. Let me keep min-height: 1.2em.

Let me reconsider the overall layout and spacing. Gap between fields 1.25rem. Each field has label-input-error with gap 0.375. Good.

Let me reconsider focus outline on inputs: 3px solid focus color offset 2px. Good. And invalid inputs have red border. When both focused and invalid, focus outline (offset 2px) sits outside the red border. Good, both visible.

Now, let me reconsider the button focus. Button has border 2px solid transparent. When focused, outline 3px offset 2px. Good.

Let me finalize.

Actually, let me reconsider one thing about the `role="alert"` on error paragraphs and `aria-describedby`. When aria-describedby references an element with role="alert", and the element has content, the screen reader announces it both as description and as alert. This could double-announce. To avoid this, some recommend NOT using role="alert" on the aria-describedby target. But the common web.dev pattern uses aria-live on the error message. Let me reconsider.

Actually, I realize there might be a cleaner approach: use aria-live="polite" on the error message elements (not role="alert"), so that when content is added on submit, it's announced politely. And aria-describedby associates it with the field. The double announcement concern: when the first-invalid field gets focus, its description (the error) is announced. Then separately, the live region announces. Minor.

Alternatively, I could not move focus rely on... no, focus must move.

I think the double announcement is acceptable and standard. Let me keep role="alert" for errors so they're announced assertively on submit (the user submitted, so interrupting to announce errors is appropriate). Actually, since the user just clicked submit and errors appear, assertive announcement is appropriate. Let me keep role="alert".

Hmm, but actually, let me reconsider whether role="alert" on an element referenced by aria-describedby causes issues. I don't think it's a WCAG violation. It's fine.

Let me also double-check: role="alert" requires the element to be visible to be announced? role="alert" makes it an assertive live region. When content is added, it's announced. Visibility doesn't block it. Good.

OK, I'm confident. Let me also reconsider: should I add `aria-required="true"`? Since fields are required semantically. With aria-describedby and required attribute, that's enough. aria-required is optional. I'll add it for clarity? The required attribute already conveys it. Let me add aria-required="true" too for screen readers that prefer it. Actually, the `required` attribute is sufficient and standard. Let me keep `required`.

Hmm, but with novalidate, is `required` still meaningful? The `required` attribute is a semantic indicator even if not enforced by browser validation. Screen readers announce required fields. It's good to keep. Let me keep required.

Let me now also reconsider: the task says "each with a visible `<label for=...>`". I have labels with for attributes. Good.

Let me write out all three files now.

Let me reconsider the CSS for `.error` - I'll keep it simple:

```css
.error {
  margin: 0;
  min-height: 1.2em;
  color: var(--color-error);
  font-weight: 600;
  font-size: 0.95rem;
}
```

Wait, font-size 0.95rem for error text—contrast requirement for text is 4.5:1 regardless of size (unless >=18pt or 14pt bold). 0.95rem = 15.2px = 12pt. Not large. So need 4.5:1. #a82020 gives 7.26:1. Good.

Actually, let me keep font-size 1rem for consistency, or 0.95rem. Let me use 1rem. Simpler.

Let me reconsider whether to include the warning icon. I'll leave it out.

Let me also add a note: the success message could be styled as a callout. Done.

Let me reconsider the body padding and max-width for main. Good for responsiveness.

Let me also make sure the inputs are large enough for touch (min 44x44px padding). My input padding 0.6rem 0.75rem gives comfortable height. Good.

Now, let me reconsider: do I need to handle the case where JS fails? Not required. The form has novalidate so without JS, the browser uses native validation (required, type=email). But the task is about client-side JS validation. Without JS, native validation kicks in. That's acceptable fallback. But the success div would never show without JS. That's fine—the task is JS-based.

OK let me also reconsider: should the form work without JS? The task says "client-side validation using plain HTML, CSS and JavaScript". It's expected to use JS. Without JS, native validation applies (which is also accessible). The success message requires JS. That's fine.

Let me finalize.

Actually, let me reconsider the `role="alert"` placement. I'll put role="alert" on the error paragraphs. Let me double check this doesn't conflict with aria-describedby. No conflict.

Also, I realize I should double-check: the requirement says error elements have id "<field id>-error". So name-error, email-error, password-error, confirm-error. My IDs match. And aria-describedby references them. Good.

Let me write the final HTML.

Actually, let me reconsider whether to include `role="alert"` or `aria-live="polite"`. I'll go with `aria-live="polite"` actually, to reduce the assertive interruption. Hmm. For form errors on submit, assertive is arguably better (user needs to know immediately). But polite is less jarring. Web.dev uses `aria-live="polite"` in some examples and `role="alert"` in others. Let me use `role="alert"` since errors should be announced promptly. Final decision: role="alert".

Wait, I want to reconsider the double-announce issue more carefully because it could be seen as a minor a11y annoyance but definitely not a violation. Let me think about the flow:

1. User clicks submit.
2. JS validates, sets error text on invalid fields, moves focus to first invalid field.
3. role="alert" on that field's error element announces the message (assertive).
4. Focus moves to the field; screen reader announces the label + aria-describedby content (the error message).

So the message is announced twice: once by the live region, once by the description on focus. This is redundant but not harmful. Many production forms do this. I'll accept it.

Alternatively, I could not use role="alert" and rely solely on aria-describedby being announced on focus. But then only the first-invalid field's error would be announced (on focus), and other invalid fields' errors wouldn't be announced. To announce all errors, role="alert" or aria-live on each is needed. So role="alert" is better for announcing all errors. I'll keep it.

OK, finalizing.

Let me reconsider: I could add a single live region at the top for a summary, but that's over-engineering. Keep it simple with per-field role="alert".

Let me write everything out.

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
      <div class="field">
        <label for="name">Full name</label>
        <input type="text" id="name" name="name" autocomplete="name" required aria-describedby="name-error">
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" required aria-describedby="email-error">
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" required aria-describedby="password-error">
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" required aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" aria-live="polite"></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, I have both role="alert" and aria-live="polite" on the error paragraphs. role="alert" overrides aria-live to assertive. Having both is redundant/conflicting. Let me remove aria-live="polite" from error paragraphs and keep role="alert". For success, keep role="status" (which implies polite). Let me remove the redundant aria-live attributes.

Actually, let me reconsider. role="alert" already sets aria-live="assertive". Adding aria-live="polite" would conflict. Let me just use role="alert" on errors (no aria-live) and role="status" on success (no aria-live). Clean.

Let me update:

```html
<p id="name-error" class="error" role="alert"></p>
...
<div id="success" role="status"></div>
```

Good.

Now CSS. Let me write it cleanly.

```css
:root {
  --color-bg: #ffffff;
  --color-text: #1a1a1a;
  --color-border: #6b6b6b;
  --color-error: #a82020;
  --color-button: #143d5c;
  --color-button-hover: #0d2c42;
  --color-button-text: #ffffff;
  --color-focus: #004080;
  --color-success-bg: #eef2ea;
  --color-success-text: #14391a;
  --color-success-border: #3a6b3a;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 40rem;
  padding: 2rem 1.25rem;
  background: var(--color-bg);
  color: var(--color-text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

main {
  margin-top: 1rem;
}

h1 {
  font-size: 1.6rem;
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
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--color-text);
  background: #ffffff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0;
  min-height: 1.2em;
  color: var(--color-error);
  font-weight: 600;
}

button {
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  font-family: inherit;
  color: var(--color-button-text);
  background: var(--color-button);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:hover {
  background: var(--color-button-hover);
}

button:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  display: none;
  padding: 1.25rem;
  background: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 4px;
  color: var(--color-success-text);
  font-weight: 600;
}

#success.is-visible {
  display: block;
}
```

This looks complete and accessible.

Let me double-check the focus-visible selectors. `input:focus-visible` and `button:focus-visible`. Good. The invalid border is separate. When an invalid input is focused, both red border and focus outline show. Good.

Let me verify contrast once more for all text:
- Body text #1a1a1a on white: ~18:1. 
- Label #1a1a1a (font-weight 600) on white: fine.
- Input text #1a1a1a on white input: fine.
- Error #a82020 on white: 7.26:1. 
- Button text white on #143d5c: 11.37:1. 
- Button hover white on #0d2c42: higher. 
- Success text #14391a on #eef2ea: let me recompute with #eef2ea. #eef2ea=rgb(238,242,234). Close to before, ~0.88 luminance. Contrast with #14391a (0.0315) = (0.88+0.05)/(0.0315+0.05)=0.93/0.0815=11.4:1. Good.
- Success border #3a6b3a on #eef2ea: ~5.5:1. Fine (non-text).

Focus outline #004080 on white: 004080=rgb(0,64,128). This is a blue. Contrast on white: 
R=0→0, G=64/255=0.251→((0.251+0.055)/1.055)^2.4=(0.306/1.055)^2.4=(0.29)^2.4. ln(0.29)=-1.238,*2.4=-2.97,e^-2.97=0.0513. B=128/255=0.502→((0.502+0.055)/1.055)^2.4=(0.557/1.055)^2.4=(0.528)^2.4. ln(0.528)=-0.639,*2.4=-1.533,e^-1.533=0.2158. L=0.2126*0+0.7152*0.0513+0.0722*0.2158=0+0.0367+0.0156=0.0523. Contrast on white=(1+0.05)/(0.0523+0.05)=1.05/0.1023=10.26:1. 

So focus outline has high contrast anyway. And it's 3px which qualifies under the exception regardless. Good.

Now, the focus outline on the button: button background #143d5c (dark blue), outline #004080 offset 2px against white page bg. The outline sits outside the button on white bg. Contrast 10.26:1. Good. Even if it overlapped the dark button, it's a different shade. But offset 2px means it's on white. Good.

I think this is solid. Let me also reconsider: should I add `:focus` as fallback for browsers without focus-visible support? Modern browsers support focus-visible. It's fine. But to be safe for older browsers, some add :focus too. Not necessary. focus-visible is widely supported now.

Let me reconsider whether there are any other WCAG concerns:
- 2.4.3 Focus Order: Elements are in DOM order (name, email, password, confirm, button). Tab order follows. Good.
- 2.4.7 Focus Visible: covered.
- 2.5.3 Label in Name: The button label "Create account" matches its accessible name. Good. Input labels match. Good.
- 3.3.1 Error Identification: error message in text. Good.
- 3.3.2 Labels or Instructions: fields have labels. Good.
- 3.3.3 Error Suggestion: N/A (no suggestion needed for name). For email, I could suggest but not required.
- 4.1.2 Name, Role, Value: inputs have role text field (implicit), labels (name), aria-invalid (state), aria-describedby. Button has role button, name "Create account". Good.
- 1.4.3 Contrast: covered.
- 1.4.11 Non-text Contrast: borders, focus covered.
- 1.3.1 Info and Relationships: labels associated, form structure. Good.
- 1.3.5 Identify Input Purpose: autocomplete attributes. Good.
- 1.1.1: no images. Good.
- 2.5.8 Target Size (2.2): min 24x24 CSS px. My button is larger. Inputs are large. Good.

I think this is fully compliant.

Let me reconsider 2.5.8 Target Size (Minimum). The button padding makes it well over 24x24. Inputs are tall. Good.

One more: the success region role="status" — when it announces, it's a polite live region. Good. It's not hidden from screen readers. Good.

Let me also make sure the form doesn't have issues when hidden. When form.hidden=true, the button is removed. Focus goes to body. Success announces. Good.

Alright, I'm confident in the solution. Let me also reconsider: should I focus the h1 or success after success for best UX? Not required. The live region handles announcement. I'll leave focus as-is.

Actually, let me reconsider whether to move focus to the success message for sighted users who might not notice. But moving focus to a live region div could be confusing. The requirement doesn't ask. I'll leave it. The role="status" announcement is the standard approach.

Let me finalize all three files.

Let me reconsider the `margin: 0 auto` on body with max-width 40rem. That centers the content. Good. And padding for horizontal spacing. Good.

Let me write out the final answer.

Actually, let me reconsider the min-height on .error. When empty, min-height:1.2em reserves space. But 1.2em of the error font size. Error font is 1rem (inherited). 1.2em = 1.2rem. That's a reasonable small gap. Fine.

Hmm, actually, I realize when there are no errors, there's a consistent 1.2rem gap under each input. That's fine and consistent. Good.

Let me also double check the `input[aria-invalid="true"]` selector works. Yes, attribute selector. When JS sets aria-invalid="true", the border turns red. Good.

Final check on the success div: initially display:none (not visible). After valid submit, display:block via is-visible. Good. Requirement 5 satisfied.

Let me write the final files.

Actually, I want to reconsider whether `form.hidden = true` is the best. The `hidden` attribute adds display:none. That hides the form. Good. Alternatively I could use a class. `hidden` is simplest and semantic. Keep it.

Let me also reconsider: after hiding the form, is the success div's content announced? Yes, role="status" live region. But wait—when the form is hidden, does focus move to body, and then the success region (which is after the form in DOM) becomes the... no, focus is on body. The live region announces its content change. Screen readers announce it. Good.

Let me finalize.

I think everything is good. Let me produce the final output with all three files.

Let me reconsider the title. "Create your account" is good and descriptive.

Let me also add a small thing: the form could benefit from not having the required attribute cause issues, but since novalidate is set, required is just semantic. Fine.

Final answer below.

Wait, I should double check: the requirement says the confirm field label is "Confirm password". My label text is "Confirm password". Good. And password label "Password". Email "Email". Name "Full name". All match.

Submit button "Create account". Good.

Let me produce final files.

Let me reconsider whether to keep `aria-live="polite"` anywhere. For success, role="status" implies polite. I'll keep just role="status". For errors, role="alert" implies assertive. Keep just role="alert". Clean.

Final.