Let me build this accessible sign-up form. I need to edit all three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

1. A `<main>` with an `<h1>`, and a `<form id="signup" novalidate>` with fields:
   - `#name` (label "Full name")
   - `#email` (type email, label "Email")
   - `#password` (type password, label "Password")
   - `#confirm` (type password, label "Confirm password")
   - submit button "Create account"

2. Every field has an error element `<p id="<field id>-error">` referenced by the field's `aria-describedby`.

3. Rules:
   - name: not empty after trimming
   - email: matches `^[^\s@]+@[^\s@]+\.[^\s@]+$`
   - password: at least 8 characters and at least one digit
   - confirm: equal to password (and not empty)

4. On submit, validate all fields:
   - invalid field gets `aria-invalid="true"` and non-empty message
   - valid field has no `aria-invalid="true"` and empty error element
   - if anything invalid, keyboard focus moves to FIRST invalid field (in order) and nothing else happens

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`. Before that, `#success` is not visible.

6. Page must not reload or navigate on submit.

7. No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors shown.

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
    <div id="success" role="status" hidden>Welcome, Ada Lovelace!</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the success text should be `Welcome, <trimmed name>!`. Since we don't know the name at author time, we should set it in JS. But the requirement says `<div id="success" role="status">` becomes visible with the text. Let me set it in JS. I'll keep it empty initially or put a placeholder. Actually, let me set the text in JS when valid.

Let me think about the `hidden` attribute. The requirement says "Before that, `#success` is not visible." Using `hidden` attribute makes it not visible. Good.

For the error elements, they should be empty initially.

Now for accessibility:
- `role="alert"` on error messages makes them announce when content changes. But `role="alert"` is typically used for messages that appear dynamically. Since we set them on submit, this is appropriate. Actually, there's a nuance: `role="alert"` should be on an element that's hidden until the message appears, OR the content changes. Since our error `<p>` elements are always in DOM but empty, changing content triggers the alert. That's fine.

Actually, let me reconsider. Using `role="alert"` requires that the element be hidden until the message is shown for best behavior, but it works either way. Let me keep it simple and use `aria-live="polite"`. Actually `role="alert"` is equivalent to `aria-live="assertive"`. For form validation errors, assertive is often recommended so they're announced. But there's debate. Let me use `role="alert"` which is the recommended pattern for validation messages.

Hmm, actually the ARIA authoring practices recommend using `role="alert"` for validation error messages. Let me use that.

Now for the `aria-invalid` — I set it to "false" initially. The requirement says valid field has no `aria-invalid="true"`. Setting it to "false" is fine (it's not "true"). But to be safe, maybe I should just remove the attribute or set to false. Setting `aria-invalid="false"` initially is good practice.

Now let me write the CSS. I need good color contrast (WCAG 2 AA requires 4.5:1 for normal text, 3:1 for large text and UI components).

Let me use a dark text on light background for good contrast.

```css
:root {
  --text: #1a1a1a;
  --text-light: #4a4a4a;
  --border: #666666;
  --border-error: #7a1f1f;
  --error-text: #7a1f1f;
  --focus: #0056d6;
  --bg: #ffffff;
  --button-bg: #1a1a1a;
  --button-text: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  margin: 0;
  padding: 1.5rem;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 28rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.6rem;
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
  font: inherit;
  padding: 0.6rem 0.75rem;
  border: 2px solid var(--border);
  border-radius: 4px;
  color: var(--text);
  background: var(--bg);
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--border-error);
}

.error {
  margin: 0;
  color: var(--error-text);
  font-size: 0.9rem;
  font-weight: 600;
}

.error:empty {
  display: none;
}

button {
  font: inherit;
  font-weight: 600;
  padding: 0.75rem 1rem;
  color: var(--button-text);
  background: var(--button-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#success {
  font-weight: 600;
}
```

Wait, I have `.error:empty { display: none; }`. This hides empty error messages. That's good for the initial state where errors are empty. But the requirement says error elements should be empty for valid fields. Hiding them visually is fine since they're empty anyway. But wait — there's a subtlety with `role="alert"`. If we `display: none`, the alert won't fire. But since they're empty initially and we add content on submit, the display:none:empty won't affect the transition because when we add text, it's no longer empty, so it becomes displayed. That's fine.

Actually, let me reconsider whether to hide empty errors. The requirement doesn't say to hide them. But visually hiding empty error messages is good UX. However, there's a concern: if I use `display: none` on empty, and the element is empty, screen readers with `role="alert"` won't announce. That's fine since there's nothing to announce.

Hmm, but actually there's a subtle issue. Let me reconsider. When the form is submitted and a field is valid, its error is empty. With `.error:empty { display: none }`, it's hidden. Good. When invalid, error has text, displayed. Good.

Let me double check color contrast:
- `--text: #1a1a1a` on white: very high contrast. Good.
- `--error-text: #7a1f1f` on white: Let me compute. #7a1f1f = rgb(122, 31, 31). Relative luminance... Let me estimate. This is a dark red. Contrast with white should be well above 4.5:1. Let me verify roughly. 

Actually let me compute more carefully. For #7a1f1f:
- R = 122/255 = 0.478, G = 31/255 = 0.122, B = 31/255 = 0.122
- sRGB to linear: 
  - R: 0.478 > 0.03928, so ((0.478+0.055)/1.055)^2.4 = (0.505)^2.4. ln(0.505) = -0.683, *2.4 = -1.639, e^-1.639 = 0.194
  - G: 0.122 > 0.03928, so ((0.122+0.055)/1.055)^2.4 = (0.1677)^2.4. ln(0.1677) = -1.785, *2.4 = -4.285, e^-4.285 = 0.0138
  - B: same as G = 0.0138
- L = 0.2126*0.194 + 0.7152*0.0138 + 0.0722*0.0138 = 0.0412 + 0.00987 + 0.000996 = 0.0521
- White L = 1.0
- Contrast = (1.0 + 0.05) / (0.0521 + 0.05) = 1.05 / 0.1021 = 10.3:1. 

That's well above 4.5:1. Good.

- `--border: #666666` — this is a border, not text. For UI component focus visibility, need 3:1. #666666 on white:
  - 0x66 = 102/255 = 0.4
  - ((0.4+0.055)/1.055)^2.4 = (0.4313)^2.4. ln(0.4313) = -0.841, *2.4 = -2.018, e^-2.018 = 0.133
  - L = 0.133 (same for all channels)
  - Contrast = 1.05/(0.133+0.05) = 1.05/0.183 = 5.7:1. Good for borders.

- `--focus: #0056d6` focus outline on white/border: 
  - 0x00 = 0, 0x56 = 86/255 = 0.337, 0xd6 = 214/255 = 0.839
  - R: 0 -> 0
  - G: 0.337 > 0.03928: ((0.337+0.055)/1.055)^2.4 = (0.3716)^2.4. ln(0.3716) = -0.990, *2.4 = -2.376, e^-2.376 = 0.0929
  - B: 0.839: ((0.839+0.055)/1.055)^2.4 = (0.8474)^2.4. ln(0.8474) = -0.1655, *2.4 = -0.397, e^-0.397 = 0.672
  - L = 0.2126*0 + 0.7152*0.0929 + 0.0722*0.672 = 0 + 0.0664 + 0.0485 = 0.115
  - On white: 1.05/(0.115+0.05) = 1.05/0.165 = 6.36:1. Good.
  - On the input border #666666: contrast between #0056d6 and #666666. L_blue = 0.115, L_gray = 0.133. Contrast = (0.133+0.05)/(0.115+0.05) = 0.183/0.165 = 1.1. That's low! But the focus outline is drawn over the input which has white background mostly, and the outline-offset gives separation. The outline is a solid ring around the input on white background. So it's really white background. 6.36:1 is fine.

- Button: `--button-bg: #1a1a1a` with `--button-text: #ffffff`. White on dark: very high contrast. Good.

- `--text-light: #4a4a4a` — I don't think I use it. Let me remove it or use it somewhere. Actually I'll just remove unused variables to keep clean.

Let me reconsider the focus outline. When input has `aria-invalid="true"`, border is error color. Focus outline is blue. That should be fine.

Now, one concern: the `.error:empty { display: none }` — when we remove error text (valid field), it becomes empty and hidden. Good.

Actually, wait. There might be an issue with `role="alert"` and `display: none`. When an element has `role="alert"` and is `display: none`, assistive tech won't announce. But we only add content when invalid, at which point it's not empty so not hidden. So it's fine.

But actually, there's a subtle issue. Some screen readers need the element to be hidden (display:none or visibility:hidden) until content is present for `role="alert"` to fire properly. Since our errors are empty (and thus display:none) initially, and then we add content (making them display:block), this is actually the ideal pattern for `role="alert"`. 

Now let me write the JavaScript.

```javascript
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var fields = [
    { id: 'name', validate: validateName },
    { id: 'email', validate: validateEmail },
    { id: 'password', validate: validatePassword },
    { id: 'confirm', validate: validateConfirm }
  ];

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function getValue(id) {
    return document.getElementById(id).value;
  }

  function setError(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    input.setAttribute('aria-invalid', message ? 'true' : 'false');
    error.textContent = message || '';
  }

  function validateName() {
    var value = getValue('name').trim();
    if (value === '') {
      return 'Please enter your full name.';
    }
    return '';
  }

  function validateEmail() {
    var value = getValue('email').trim();
    if (value === '') {
      return 'Please enter your email address.';
    }
    if (!emailPattern.test(value)) {
      return 'Please enter a valid email address.';
    }
    return '';
  }

  function validatePassword() {
    var value = getValue('password');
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

  function validateConfirm() {
    var value = getValue('confirm');
    if (value === '') {
      return 'Please confirm your password.';
    }
    if (value !== getValue('password')) {
      return 'Passwords do not match.';
    }
    return '';
  }

  function submit(event) {
    event.preventDefault();

    var firstInvalid = null;

    for (var i = 0; i < fields.length; i++) {
      var field = fields[i];
      var message = field.validate();
      setError(field.id, message);
      if (message && firstInvalid === null) {
        firstInvalid = field.id;
      }
    }

    if (firstInvalid !== null) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    // All valid
    form.hidden = true;
    var name = getValue('name').trim();
    success.textContent = 'Welcome, ' + name + '!';
    success.hidden = false;
  }

  form.addEventListener('submit', submit);
})();
```

Wait, the requirement says:
- "an invalid field gets `aria-invalid="true"` and a non-empty message in its error element"
- "a valid field has no `aria-invalid="true"` and an empty error element"

So for valid fields, the error element should be empty. My `setError` sets `error.textContent = message || ''` which is empty for valid. Good. And `aria-invalid` set to 'false'. Good — "no aria-invalid=true".

For the confirm validation, the requirement says "confirm: equal to password (and not empty)". If confirm is empty, it's not equal to password (unless password is also empty, but then it's empty). Let me handle empty separately. Actually if confirm is empty and password is empty, `'' !== ''` is false, so it wouldn't error on mismatch. But we want to error if empty. My code checks empty first. Good.

But wait, what if password is empty and confirm is empty? Then validatePassword returns "Please enter a password." and validateConfirm returns "Please confirm your password." Both error. That's fine — both are invalid.

Hmm, but should confirm check against password even if password is invalid? The requirement just says confirm must equal password and not be empty. My implementation compares values regardless of password validity. That's reasonable.

Now, let me reconsider the order of validation messages. The requirement says focus moves to FIRST invalid field in order: name, email, password, confirm. My loop goes in that order and tracks firstInvalid. Good.

Now let me reconsider: "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So we shouldn't show success. My code returns early. Good.

Let me reconsider the success div. Initially `hidden`. On valid submit, we set form.hidden = true and success.hidden = false, and set text. Good.

Wait, but there's a subtlety. The success div text — should it be set in HTML or JS? The requirement says it "becomes visible with the text `Welcome, <trimmed name>!`". Since name is dynamic, set in JS. But I put a placeholder? No, let me leave it empty in HTML and set in JS. Actually, let me not put any text in HTML initially. But then if JS fails, it'd be empty. That's fine.

Actually, I realize I should double check: the requirement says `<div id="success" role="status">`. It has role="status". role="status" is a polite live region. Good for announcing success.

Let me also make sure the form is hidden properly. `form.hidden = true` uses the `hidden` IDL attribute. That works.

Now, one more consideration: accessibility of the success message. With `role="status"` and initially hidden, when we set hidden=false and add text, screen readers announce it. Good.

Let me also think about whether I need `aria-live` on success. role="status" implies aria-live="polite". Good.

Now let me reconsider the `role="alert"` on error messages. Actually, I want to be careful. The ARIA spec says role="alert" should be used on an element that is hidden until the message is present. Our error elements are empty initially. Are they "hidden"? With `.error:empty { display: none }`, yes they're display:none when empty. So role="alert" works well. 

But wait, there's a potential conflict. If I use both `role="alert"` AND `:empty{display:none}`, when content is added it becomes visible. Good. But some argue role="alert" should be on an element that's display:none until content. This is exactly our case. 

Actually, let me reconsider — do I even need `role="alert"`? The requirement doesn't explicitly require it. But for accessibility (WCAG 2.4.6 Headings, 3.3.1 Error Identification, 3.3.2 Labels or Instructions), having the error announced is helpful. Let me keep role="alert" as it's the recommended pattern.

Hmm, actually there's a subtle WCAG concern. WCAG 3.3.1 (Error Identification) requires that if an input error is automatically detected, the invalid field is identified and the error is described to the user in text. We do this via error text. Good. WCAG 3.3.3 (Error Suggestion) — for email, we could suggest a correction, but that's Level AAA, not required.

Let me now also think: should I add `autocomplete` attributes? They improve UX but aren't required. I'll add them for good measure (name, email, new-password). These don't hurt.

Actually, let me reconsider whether adding autocomplete could cause issues. No, it's fine and standard.

Let me reconsider the focus management. When form is invalid, focus moves to first invalid field. Good. The requirement says "keyboard focus moves to the FIRST invalid field". Using `.focus()`. Good.

Now, let me reconsider the CSS for the error color and the input border. When a field is invalid, I set border-color to error color. That's a visual indicator in addition to the text. Good, but the text error is the primary. Fine.

Let me also make sure there's a visible focus indicator for all interactive elements (input, button). I have outline on both. Good.

One thing: I should make sure the `:focus` outline is visible. Let me use a solid 3px blue outline. Good.

Let me also double-check: the requirement says "each with a visible `<label for=...>`". My labels are visible (no display:none). Good. And they have `for` matching input id. Good.

Let me reconsider the heading. `<h1>` required. I have "Create your account". Good.

Now let me finalize. Let me also think about whether the form should have a submit button of type submit. Yes, `<button type="submit">Create account</button>`. Good.

Let me reconsider the initial `aria-invalid` attribute in HTML. I set `aria-invalid="false"`. That's fine. Actually, the requirement says valid field has "no aria-invalid=true". Having aria-invalid=false is acceptable. But some strict checkers might want the attribute absent. To be safe, I could omit aria-invalid in HTML and only set it via JS. But setting aria-invalid="false" initially is more correct semantically. Hmm. Let me keep aria-invalid="false" in HTML — it clearly communicates valid state and JS will toggle it.

Actually, let me reconsider. The requirement point 4 says: "a valid field has no `aria-invalid="true"`". This just means the attribute value must not be "true". "false" is fine. I'll keep it.

Let me write the final

Time is up. Stop thinking and write the final answer now.