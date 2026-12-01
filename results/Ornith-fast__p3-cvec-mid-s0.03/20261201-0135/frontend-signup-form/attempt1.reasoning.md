Let me build the three files: index.html, style.css, and app.js.

Let me think through the requirements carefully.

1. `<main>` with `<h1>`, form `id="signup" novalidate` with fields:
   - `#name` (label "Full name")
   - `#email` (type email, label "Email")
   - `#password` (type password, label "Password")
   - `#confirm` (type password, label "Confirm password")
   - submit button "Create account"

2. Every field has error element `<p id="<field id>-error">` referenced by `aria-describedby`.

3. Rules:
   - name: not empty after trimming
   - email: matches `^[^\s@]+@[^\s@]+\.[^\s@]+$`
   - password: at least 8 chars and at least one digit
   - confirm: equal to password (and not empty)

4. On submit, validate all fields:
   - invalid field gets `aria-invalid="true"` and non-empty message
   - valid field has no `aria-invalid="true"` and empty error element
   - if anything invalid, focus moves to FIRST invalid field, nothing else happens

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`. Before that, `#success` is not visible.

6. Page must not reload/navigate on submit.

7. No WCAG 2 A/AA violations (colour contrast), including while errors shown.

Let me think about accessibility:
- Use `aria-describedby` pointing to error elements
- Use `aria-live` for error messages? Actually, since we're setting the text directly, we should use `aria-live="polite"` on error elements so screen readers announce changes. But we need to be careful. Let me add `aria-live="polite"` to error paragraphs.
- Also set `aria-describedby` to reference error ids.
- For invalid fields, set `aria-invalid="true"`.
- Move focus to first invalid field.
- Provide a form-level error summary? Not strictly required but good. Actually requirement says only move focus to first invalid field and nothing else happens. So I'll keep it simple.

Let me think about colour contrast. I'll use dark text on light background. 

Background: white (#ffffff) or very light.
Text: dark (#1a1a1a or #222).
Error text: dark red (#a80000 or #b00020) on white - need contrast ratio >= 4.5:1.

Let me pick colors:
- Body background: #f5f5f5
- Card background: #ffffff
- Text: #1a1a1a (contrast against white is very high)
- Labels: #1a1a1a
- Inputs: border #666, text #1a1a1a
- Error message color: #a80000 (dark red). Contrast against white: #a80000 = rgb(168,0,0). Let me compute contrast.

Actually let me use a well-known accessible red. #a80000 on white:
Luminance of #a80000:
R=168, G=0, B=0.
Convert to sRGB:
r = 168/255 = 0.6588
g = 0
b = 0

Linearize:
r_lin = ((0.6588 + 0.055)/1.055)^2.4 = (0.7138/1.055)^2.4 = (0.6767)^2.4
0.6767^2.4: ln(0.6767) = -0.3906, *2.4 = -0.9374, exp = 0.3916
g_lin = 0
b_lin = 0

L = 0.2126*0.3916 + 0.7152*0 + 0.0722*0 = 0.0832

Contrast with white (L=1.0):
(1.0 + 0.05)/(0.0832 + 0.05) = 1.05/0.1332 = 7.88

That's > 4.5, good. Actually it's quite dark red, good contrast.

Let me use #a80000 for errors. That's accessible.

For focus ring, use a clear outline.

Let me now write the HTML.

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
  <main class="container">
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
    <div id="success" role="status" aria-live="polite" hidden>Welcome, ...</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, regarding `role="alert"` and `aria-live="polite"` — `role="alert"` implies `aria-live="assertive"`. Having both is redundant/conflicting. Let me use just `role="alert"` which gives assertive live region. Actually for error messages, `role="alert"` is appropriate. But I'll set aria-live too? The spec says role="alert" is equivalent to aria-live="assertive" + role. Having both attributes: aria-live="polite" with role="alert" — the role takes precedence for live region behavior. Actually having conflicting values might be flagged by some validators. Let me just use `role="alert"` without aria-live to be safe. Actually, many accessibility guidelines recommend aria-live="polite" for errors. Let me use `role="alert"` alone, which is the standard pattern for form validation errors.

Hmm, but the requirement says "No WCAG 2 A/AA accessibility violations". role="alert" is good.

Actually, let me reconsider. There's a subtlety: when we clear the error (make it empty), role="alert" will announce the clearing. That's fine.

Let me think about whether to keep aria-invalid="false" initially. It's good practice. The requirement says valid field has no aria-invalid="true". So starting with aria-invalid="false" is fine (or omit it). I'll include aria-invalid="false" for clarity.

Now the success div. Initially hidden. I'll put placeholder text but actually set it in JS. Let me put a default that gets overwritten. Actually requirement: "Before that, #success is not visible." So hidden by default. I'll set the text in JS.

Let me write a placeholder text in HTML but it'll be replaced. Actually I'll leave it empty and set via JS. But for no-JS fallback, maybe show something. The requirement is JS-based. I'll set text in JS.

Now CSS.

```css
:root {
  --color-text: #1a1a1a;
  --color-bg: #f5f5f5;
  --color-card: #ffffff;
  --color-border: #4a4a4a;
  --color-input-text: #1a1a1a;
  --color-error: #a80000;
  --color-focus: #0b5cad;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  background: var(--color-bg);
  color: var(--color-text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

.container {
  max-width: 480px;
  margin: 3rem auto;
  padding: 2rem;
  background: var(--color-card);
  border-radius: 8px;
}

h1 {
  font-size: 1.6rem;
  margin: 0 0 1.5rem;
}

.field {
  margin-bottom: 1.25rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.35rem;
  color: var(--color-text);
}

input {
  width: 100%;
  padding: 0.65rem 0.75rem;
  font-size: 1rem;
  color: var(--color-input-text);
  background: #ffffff;
  border: 2px solid var(--color-border);
  border-radius: 6px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

.error {
  margin: 0.35rem 0 0;
  min-height: 1.2em;
  color: var(--color-error);
  font-size: 0.95rem;
  font-weight: 600;
}

.error:empty {
  min-height: 0;
  margin: 0;
}

button {
  width: 100%;
  padding: 0.75rem 1rem;
  font-size: 1.05rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--color-focus);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

button:hover {
  background: #094a8c;
}

button:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

#success {
  padding: 1.25rem;
  background: #e8f5e9;
  border: 2px solid #2e7d32;
  border-radius: 8px;
  color: #1b5e20;
  font-size: 1.15rem;
  font-weight: 600;
}

#success[hidden] {
  display: none;
}
```

Wait, I need to check contrast for the success text. #1b5e20 on #e8f5e9.

#1b5e20 = rgb(27, 94, 32)
r=27/255=0.1059, g=94/255=0.3686, b=32/255=0.1255

Linearize:
r: (0.1059+0.055)/1.055 = 0.1523; since <0.03928? No, 0.1523 > 0.03928, so ((0.1523+0.055)/1.055)^2.4 = (0.2073/1.055)^2.4 = (0.1965)^2.4
Wait let me redo. The formula: if c <= 0.03928, c/12.92, else ((c+0.055)/1.055)^2.4.

r=0.1059 > 0.03928: ((0.1059+0.055)/1.055)^2.4 = (0.1609/1.055)^2.4 = (0.1525)^2.4
ln(0.1525) = -1.880, *2.4 = -4.512, exp = 0.01097

g=0.3686 > 0.03928: ((0.3686+0.055)/1.055)^2.4 = (0.4236/1.055)^2.4 = (0.4015)^2.4
ln(0.4015) = -0.9127, *2.4 = -2.190, exp = 0.1120

b=0.1255 > 0.03928: ((0.1255+0.055)/1.055)^2.4 = (0.1805/1.055)^2.4 = (0.1711)^2.4
ln(0.1711) = -1.765, *2.4 = -4.236, exp = 0.01446

L_success_text = 0.2126*0.01097 + 0.7152*0.1120 + 0.0722*0.01446
= 0.002332 + 0.08010 + 0.001044 = 0.08348

Background #e8f5e9 = rgb(232, 245, 233)
r=232/255=0.9098, g=245/255=0.9608, b=233/255=0.9137
All > 0.03928.
r: ((0.9098+0.055)/1.055)^2.4 = (0.9648/1.055)^2.4 = (0.9145)^2.4
ln(0.9145) = -0.0894, *2.4 = -0.2146, exp = 0.8069
g: ((0.9608+0.055)/1.055)^2.4 = (1.0158/1.055)^2.4 = (0.9629)^2.4
ln(0.9629) = -0.0378, *2.4 = -0.0907, exp = 0.9133
b: ((0.9137+0.055)/1.055)^2.4 = (0.9687/1.055)^2.4 = (0.9182)^2.4
ln(0.9182) = -0.0853, *2.4 = -0.2047, exp = 0.8149

L_bg = 0.2126*0.8069 + 0.7152*0.9133 + 0.0722*0.8149
= 0.17155 + 0.65320 + 0.05884 = 0.88359

Contrast = (0.88359+0.05)/(0.08348+0.05) = 0.93359/0.13348 = 6.99

Good, > 4.5.

Now button focus outline same color as background - that could be a problem because the outline would blend with the background. Let me use a different focus color for the button, or add outline-offset which I already have (2px). With outline-offset 2px, there's a gap showing white, so the blue outline is visible against white. That's fine.

Actually wait, the focus outline color is #0b5cad and button bg is also #0b5cad. With outline-offset: 2px, the outline appears outside the button border, against the page background (#f5f5f5) and the 2px gap (white card). So it's visible. Good.

Let me verify button text contrast: #fff on #0b5cad.
#0b5cad = rgb(11, 92, 173)
r=11/255=0.0431, g=92/255=0.3608, b=173/255=0.6784
r: 0.0431 > 0.03928: ((0.0431+0.055)/1.055)^2.4 = (0.0981/1.055)^2.4 = (0.0930)^2.4
ln(0.0930) = -2.375, *2.4 = -5.70, exp = 0.00334
g: ((0.3608+0.055)/1.055)^2.4 = (0.4158/1.055)^2.4 = (0.3941)^2.4
ln(0.3941) = -0.9311, *2.4 = -2.235, exp = 0.1069
b: ((0.6784+0.055)/1.055)^2.4 = (0.7334/1.055)^2.4 = (0.6952)^2.4
ln(0.6952) = -0.3636, *2.4 = -0.8726, exp = 0.4178
L_btn = 0.2126*0.00334 + 0.7152*0.1069 + 0.0722*0.4178
= 0.000710 + 0.07646 + 0.03017 = 0.10734

White L = 1.0
Contrast = (1.0+0.05)/(0.10734+0.05) = 1.05/0.15734 = 6.67

Good.

Input border #4a4a4a on white - that's for border only, not text. Input text #1a1a1a on white is high contrast. Good.

Error text #a80000 on white = 7.88 as computed. Good.

Now the JS.

```js
(function () {
  'use strict';

  const form = document.getElementById('signup');
  const success = document.getElementById('success');

  const emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName(value) {
    if (!value.trim()) return 'Please enter your full name.';
    return '';
  }

  function validateEmail(value) {
    if (!value) return 'Please enter your email address.';
    if (!emailPattern.test(value.trim())) return 'Please enter a valid email address.';
    return '';
  }

  function validatePassword(value) {
    if (!value) return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function validateConfirm(value, password) {
    if (!value) return 'Please confirm your password.';
    if (value !== password) return 'Passwords do not match.';
    return '';
  }

  function setFieldState(id, message) {
    const input = document.getElementById(id);
    const error = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      error.textContent = message;
      return true;
    } else {
      input.removeAttribute('aria-invalid');
      error.textContent = '';
      return false;
    }
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    const name = form.name.value;
    const email = form.email.value;
    const password = form.password.value;
    const confirm = form.confirm.value;

    const errors = {
      name: validateName(name),
      email: validateEmail(email),
      password: validatePassword(password),
      confirm: validateConfirm(confirm, password)
    };

    let firstInvalid = null;
    const order = ['name', 'email', 'password', 'confirm'];
    for (const id of order) {
      const isValid = !errors[id];
      if (!isValid && !firstInvalid) {
        firstInvalid = id;
      }
      setFieldState(id, errors[id]);
    }

    if (firstInvalid) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    // All valid
    form.hidden = true;
    success.textContent = 'Welcome, ' + name.trim() + '!';
    success.hidden = false;
    success.focus && success.focus(); // optional: move focus for screen readers
  });
})();
```

Wait, requirement 4 says: "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So I should set all field states (mark invalid/valid) then move focus. Setting the error messages for all fields is fine — that's part of validation. "nothing else happens" means don't do other side effects. Setting error messages is part of validation, so that's fine.

Actually, re-reading: "an invalid field gets aria-invalid=true and a non-empty message; a valid field has no aria-invalid=true and empty error element." So we validate ALL fields and set their states. Then move focus to first invalid. Good.

For the success focus — requirement doesn't require moving focus to success, but it's good practice for a11y. However, requirement 4 says "nothing else happens" only for the invalid case. For the success case, moving focus to the success message is good a11y so screen readers announce it. But I set role="status" with aria-live="polite", which will announce it automatically. So focus move isn't strictly needed. But moving focus ensures the announcement is heard. Let me add it but guard it. Actually, since role="status" with aria-live announces, I don't strictly need focus. But to be safe and follow good practice, I'll move focus. Actually, moving focus to a div with tabindex... Let me add tabindex="-1" and focus it. Hmm, but that might complicate. The aria-live="polite" on role="status" will announce. I'll add focus for good measure.

Actually, let me reconsider. The requirement says "#success role=status". role="status" is a polite live region. When I set its text content, screen readers announce it. Good. I'll also move focus to it for a11y best practice.

Let me add tabindex="-1" to success and call focus().

Let me finalize.

One more consideration: the `role="alert"` on error paragraphs combined with empty content. When empty, no announcement. When set, announces. Good.

But wait — there's a subtle issue with role="alert" and aria-live. role="alert" sets aria-live to assertive automatically. I won't add aria-live attribute to avoid conflict. Actually, having role="alert" is enough.

Hmm, but some validators warn about role="alert" on a <p> without... it's fine.

Let me also double check: the form has novalidate, so native validation doesn't interfere. Good.

Let me also make sure labels wrap properly and inputs have proper types.

For the confirm password, I'll set autocomplete="new-password".

Let me also think about whether I should validate on input as well. Requirement only requires validation on submit. I'll keep it to submit to match "nothing else happens" and focus behavior. But I could also clear errors as user types. Not required. I'll keep submit-only to be safe and match requirements exactly.

Actually, let me reconsider one thing about requirement 5: "the form is hidden, and div#success becomes visible". I use form.hidden = true and success.hidden = false. The CSS has #success[hidden]{display:none}. Good. And form hidden via attribute.

Let me also ensure the success div is hidden by default in HTML (hidden attribute) and CSS.

Now let me write final files.

Let me reconsider the focus outline for inputs - input border is 2px solid #4a4a4a, focus outline 3px solid #0b5cad with offset 2px. Visible. Good.

Let me also add a skip? Not needed.

Let me reconsider accessibility of error messages with role="alert". When multiple errors are set, each alert announces. Fine.

One concern: "No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors are shown." While errors shown, error text #a80000 on white = 7.88 ✓. Input with red border still has dark text. Good.

Let me also verify the heading structure: h1 only. Good.

Let me write the final answer.

Actually, let me reconsider the `role="alert"` vs `aria-live`. I'll use `role="alert"`. This is the recommended pattern for form errors.

Let me also double check: The error paragraph has id like "name-error". The aria-describedby on input references "name-error". Good.

Let me finalize all three files.

For app.js, I'll add a small guard for elements existing.

Let me write it out.

I want to make sure the success message format is exactly "Welcome, <trimmed name>!". E.g. "Welcome, Ada Lovelace!". My code: 'Welcome, ' + name.trim() + '!'. Good.

Let me also think: should I trim the name for display? Yes, requirement says "Welcome, <trimmed name>!". Good.

Final.