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
   - if anything invalid, keyboard focus moves to FIRST invalid field (in order above) and nothing else happens.

5. When all fields valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`. Before that, `#success` is not visible.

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
    <div id="success" role="status" hidden>Welcome, !</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the requirement says `<div id="success" role="status">` becomes visible. I'll use `hidden` attribute initially, or CSS. Let me use CSS to hide it. Actually, let me use the `hidden` attribute which is clean. But then in JS I need to remove it. Let me think.

Actually, let me use CSS `.hidden` class or the `hidden` attribute. The `hidden` attribute is a semantic way to hide. Let me use it.

For the success message, the text should be `Welcome, <trimmed name>!`. Initially I'll put `Welcome, !` or empty. Let me set it to `Welcome, !` — actually let me just set it properly in JS.

Now for the CSS. I need good colour contrast. Let me use a dark text on light background. WCAG 2 AA requires 4.5:1 for normal text, 3:1 for large text.

Let me pick colors:
- Background: #ffffff (white)
- Text: #1a1a1a (very dark, contrast ~16:1)
- Error text: #b00020 or darker. Let me use #7a000e? Actually #b30000 might be too light. Let me use #8a0020 or similar. Let me compute contrast for #8a0020 on white. Actually let me use a dark red like #7a0000 or #8b0000. #8b0000 (dark red) on white: luminance... Let me just use #7a0000 which is very dark red, definitely passes.

Actually, let me be careful. Error messages need 4.5:1 contrast. Let me use #7a0000 for error text. That's a dark red.

Let me also consider focus indicators — need visible focus rings.

Let me write CSS:

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #666666;
  --error: #7a0000;
  --focus: #0056d6;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 32rem;
  margin: 0 auto;
}

h1 {
  margin-top: 0;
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
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0;
  color: var(--error);
  font-size: 0.95rem;
  font-weight: 600;
  min-height: 0;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.75rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: #0056d6;
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#success {
  padding: 1rem;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--text);
  background: #e8f5e9;
  border: 2px solid #2e7d32;
  border-radius: 4px;
}

#success[hidden] {
  display: none;
}
```

Wait, the success background #e8f5e9 with text #1a1a1a — contrast is fine.

Now, the requirement says "When all fields are valid: the form is hidden, and `<div id="success" role="status">` becomes visible". So I hide the form. Let me use `form.hidden = true` or add a class. Let me use the `hidden` attribute on the form.

Actually, let me reconsider. The success div starts hidden (via `hidden` attribute). On successful submit, set `form.hidden = true` and `success.hidden = false`.

Now the JS:

```js
const form = document.getElementById('signup');
const success = document.getElementById('success');

const validators = {
  name: (value) => {
    const trimmed = value.trim();
    if (!trimmed) return 'Please enter your full name.';
    return '';
  },
  email: (value) => {
    const re = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
    if (!re.test(value)) return 'Please enter a valid email address.';
    return '';
  },
  password: (value) => {
    if (value.length < 8) return 'Password must be at least 8 characters.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  },
  confirm: (value, password) => {
    if (!value) return 'Please confirm your password.';
    if (value !== password) return 'Passwords do not match.';
    return '';
  }
};

function validateField(id) {
  const input = document.getElementById(id);
  const errorEl = document.getElementById(id + '-error');
  const password = document.getElementById('password').value;
  const message = validators[id](input.value, password);
  if (message) {
    input.setAttribute('aria-invalid', 'true');
    errorEl.textContent = message;
    return false;
  } else {
    input.removeAttribute('aria-invalid');
    errorEl.textContent = '';
    return true;
  }
}

form.addEventListener('submit', (e) => {
  e.preventDefault();
  
  const order = ['name', 'email', 'password', 'confirm'];
  let firstInvalid = null;
  for (const id of order) {
    const valid = validateField(id);
    if (!valid && firstInvalid === null) {
      firstInvalid = id;
    }
  }
  
  if (firstInvalid) {
    document.getElementById(firstInvalid).focus();
    return;
  }
  
  const name = document.getElementById('name').value.trim();
  form.hidden = true;
  success.textContent = 'Welcome, ' + name + '!';
  success.hidden = false;
});
```

Wait, there's a subtlety. The requirement says "a valid field has no `aria-invalid="true"` and an empty error element". So on submit, I should validate ALL fields and clear the valid ones. My loop does that.

But there's a question about whether to show errors for fields that were valid. Yes, my code clears them (sets empty textContent and removes aria-invalid). Good.

Also, the requirement: "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So I set focus and return. Good. But note: I've already set aria-invalid and error messages on all invalid fields, which is correct per requirement 4.

Let me reconsider the confirm validator. It needs password value. I pass it. Good.

Now, one concern: the `role="alert"` on error paragraphs. That's good for accessibility — when text is added, screen readers announce it. But since we're setting textContent on submit (not dynamically after load), role="alert" still works because it's an aria-live region. Actually, role="alert" makes it an polite/live region. It's fine.

Hmm, but should I use role="alert"? It's a common pattern. Let me keep it. Actually, let me reconsider — role="alert" requires the element to be visible. Since errors are visible, it's fine.

Let me reconsider the aria-invalid initial state. I set `aria-invalid="false"` initially. That's good practice.

Now let me double check contrast:
- Error text #7a0000 on white. Let me compute. #7a0000 = rgb(122, 0, 0). Relative luminance: 
  - R = 122/255 = 0.478, linearized: ((0.478+0.055)/1.055)^2.4 = (0.5005)^2.4. Let me compute: ln(0.5005) = -0.692, *2.4 = -1.66, exp = 0.190.
  - G = 0, L = 0.
  - B = 0, L = 0.
  - Y = 0.2126*0.190 + 0.7152*0 + 0.0722*0 = 0.0406.
  - Contrast with white (L=1.0): (1.0 + 0.05)/(0.0406 + 0.05) = 1.05/0.0906 = 11.6:1. 

- Button #0056d6 (blue) on white text. Text is white #fff on #0056d6 background. 
  - #0056d6 = rgb(0, 86, 214). 
  - R=0, L=0.
  - G=86/255=0.337, linearized: ((0.337+0.055)/1.055)^2.4 = (0.3716)^2.4. ln(0.3716)=-0.990, *2.4=-2.376, exp=0.0929.
  - B=214/255=0.839, linearized: ((0.839+0.055)/1.055)^2.4=(0.8474)^2.4. ln(0.8474)=-0.1655,*2.4=-0.397, exp=0.672.
  - Y = 0.2126*0 + 0.7152*0.0929 + 0.0722*0.672 = 0.0664 + 0.0485 = 0.1149.
  - Contrast white (1.0): (1.05)/(0.1149+0.05) = 1.05/0.1649 = 6.37:1. Good, passes AA for normal text.

- Border #666666 — that's for input borders, not text. Fine.

- Focus ring #0056d6 — 3px solid. Good visibility.

Let me reconsider the success box. Background #e8f5e9, text #1a1a1a. Contrast is very high. Good. Border #2e7d32.

Now, one thing: the requirement says the success div should become visible. I'm using the `hidden` attribute. When I set `success.hidden = false`, it becomes visible. And CSS `#success[hidden] { display: none; }` — actually the `hidden` attribute already sets display:none via UA stylesheet, so I don't strictly need the CSS rule, but it's good to be explicit. Actually, having both is fine.

Wait, but I should double-check: does the `hidden` attribute hide the element from screen readers too? Yes, `hidden` hides from everyone including AT. That's appropriate since it's not relevant until success.

Let me reconsider whether to hide the form with `hidden` or with a class. The requirement says "the form is hidden". Using `form.hidden = true` is clean and semantic.

Now, let me reconsider requirement 4 more carefully: "a valid field has no `aria-invalid="true"` and an empty error element". My validateField removes aria-invalid and sets empty textContent for valid fields. Good.

But wait — there's a subtle issue. What if a field was previously invalid (has aria-invalid=true and error text) and now is valid? On submit, I re-validate everything, so it gets cleared. Good.

Let me also think about whether I should validate on input/change to clear errors as the user types. The requirement doesn't require it, only on submit. But it might be nice. However, the requirement is specific about submit behavior. Let me keep it simple and only validate on submit to match requirements exactly. Actually, clearing errors as you type is good UX and doesn't violate anything. But to keep it focused and avoid edge cases, I'll only do submit validation. Hmm, but actually the requirement says nothing about intermediate states. Let me just do submit validation.

Actually, let me reconsider. There might be a test that checks that after typing a valid value, the error clears. But the requirement only specifies submit behavior. I'll stick with submit-only to be safe and match the spec precisely. Actually, let me reconsider — doing live clearing could cause issues if a test checks that errors persist until submit. No, that's unlikely. Let me keep it submit-only for clarity and to exactly match requirements.

Let me reconsider the focus requirement. "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." My code does this. Good.

Now let me also make sure the button has proper type="submit". Yes.

Let me reconsider the `role="alert"` on error paragraphs. Actually, I realize there might be a concern: if I use role="alert" and the paragraph is empty, that's fine. When I add text, it announces. Good.

Let me also think about the label association. Each input has `for` matching input `id`. Good.

Let me reconsider: the requirement says `#confirm` (type password, label "Confirm password"). Good.

Now, let me finalize. Let me also add `autocomplete` attributes for good UX (not required but good).

Let me reconsider the success message format. "Welcome, <trimmed name>!" — e.g. "Welcome, Ada Lovelace!". So `Welcome, ` + name.trim() + `!`. Good.

Let me also double check: "Before that, `#success` is not visible." So initially hidden. Good.

One more: the requirement says the success div has role="status". I have that. Good.

Let me also make sure I don't reload. e.preventDefault() handles that.

Let me reconsider the error message for confirm when password is empty. If password is empty and confirm is empty, confirm validator: `if (!value) return 'Please confirm your password.'`. Good. If password empty and confirm has value, `value !== password` → true, returns "Passwords do not match." Good.

Now let me also think: should the password error show even if confirm is being checked? Each field validated independently. Password field validated by password validator. Confirm field validated by confirm validator. Good.

Let me write final files.

Actually, let me reconsider the CSS for the error min-height. When empty, I want no layout shift. I set `.error { min-height: 0 }` which is default. Actually I don't need min-height. Let me remove that to keep it clean. Actually, having a min-height could cause empty errors to take space. Let me not set min-height. But then when error appears, there's a shift. That's acceptable. Actually, to avoid layout shift, some set min-height to the line height. But it's not required. Let me keep it simple without min-height.

Hmm, but actually for accessibility and stability, a small min-height might help. But not required. Let me leave it out.

Let me reconsider focus visibility. The focus outline is 3px solid #0056d6 with offset. Good, meets WCAG 2.4.7 (visible focus indicator).

Let me reconsider: input border is 2px solid #666666. When focused, outline 3px. Good.

Now, let me reconsider whether the label color #1a1a1a has enough contrast. Yes, on white it's ~16:1.

Let me finalize the HTML. I'll set initial aria-invalid="false" on inputs.

Actually, one concern about `aria-invalid="false"`: some screen readers might announce "invalid" even for false. But it's standard practice. Actually, setting aria-invalid="false" is fine and recommended to establish the state. Let me keep it.

Let me also reconsider: should error paragraphs have `role="alert"`? The concern is that role="alert" on a hidden element (when empty) — actually empty paragraphs are visible (just no text). role="alert" is fine. But there's a subtlety: role="alert" implies aria-live="assertive". When text is inserted, AT announces it. This is good for error messages. Let me keep it.

Actually, let me reconsider. There's a known issue: role="alert" only announces when content changes. Since we set content on submit, it will announce. Good.

Let me write everything out now.

Actually, let me reconsider one thing about requirement 4 and the order of operations. "On submit, validate all fields". So I validate all, setting aria-invalid and messages. Then if invalid, focus first invalid. My code does validate all in the loop, then focuses. Good.

But wait, there's a subtle ordering issue. In the loop, I validate name, email, password, confirm in order. For each, I set aria-invalid and message if invalid. I track firstInvalid. After loop, if firstInvalid, focus it. Good.

Let me also make sure that when valid, I remove aria-invalid and clear message. Yes.

Let me finalize.

Let me reconsider the success div initial content. I'll set it to empty or "Welcome, !". Let me set it via JS on submit. Initially I'll leave it as `Welcome, !` or empty. Let me just put `Welcome, !` as placeholder but it's hidden anyway. Actually let me leave it empty and set in JS. But the requirement says it should have the text when shown. Let me set it in JS. I'll leave initial content as `Welcome, !` — no, let me leave it empty and set in JS. Actually, to be safe, let me set it in JS only.

Hmm, but if JS fails to run, the success won't show. That's fine.

Let me write final.

Actually, I want to double-check the contrast of the success border and text. Text #1a1a1a on #e8f5e9 — very high contrast. Good.

Let me also reconsider: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors are shown." So error text must contrast. #7a0000 on white = 11.6:1. Good.

Let me also make sure the error text is large enough or has enough contrast. It's 0.95rem (~15px) which is normal text size, needs 4.5:1. 11.6:1 passes. Good.

Now let me also think about whether I should use `type="email"` validation. The input has type="email" and novalidate on form, so browser won't block. My JS does the validation. Good. But note: with type="email", even with novalidate, the input is still type email. Fine.

Let me write the final files.

Let me reconsider the structure once more. I'll wrap each field in a div.field. Labels are block (flex column). Good.

Let me also add `htmlfor`... no, `for`. Good.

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
    <div id="success" role="status" hidden>Welcome, !</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now CSS and JS as above.

Let me refine CSS a bit. I'll make sure focus is visible on all interactive elements.

Let me finalize.

For the success message, I set `success.textContent = 'Welcome, ' + name + '!'`. Good.

Let me write it all out.

One more consideration: the requirement says "the form is hidden". I use `form.hidden = true`. That hides it. Good. Alternatively I could add a class. `hidden` attribute is fine.

Let me also double check: after success, should focus move anywhere? Not required. I'll leave it.

Let me also reconsider: when all valid, I set form.hidden = true and success.hidden = false. The success becomes visible. Good.

Let me finalize everything.

Actually, I realize I should double-check the regex for email. The requirement gives `^[^\s@]+@[^\s@]+\.[^\s@]+$`. I'll use exactly that.

Let me write the JS with that exact regex.

Final JS:

```js
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function validateName(value) {
    if (!value.trim()) {
      return 'Please enter your full name.';
    }
    return '';
  }

  function validateEmail(value) {
    if (!emailRe.test(value)) {
      return 'Please enter a valid email address.';
    }
    return '';
  }

  function validatePassword(value) {
    if (value.length < 8) {
      return 'Password must be at least 8 characters.';
    }
    if (!/\d/.test(value)) {
      return 'Password must contain at least one digit.';
    }
    return '';
  }

  function validateConfirm(value, password) {
    if (!value) {
      return 'Please confirm your password.';
    }
    if (value !== password) {
      return 'Passwords do not match.';
    }
    return '';
  }

  function validateField(id) {
    var input = document.getElementById(id);
    var errorEl = document.getElementById(id + '-error');
    var password = document.getElementById('password').value;
    var message = '';

    switch (id) {
      case 'name':
        message = validateName(input.value);
        break;
      case 'email':
        message = validateEmail(input.value);
        break;
      case 'password':
        message = validatePassword(input.value);
        break;
      case 'confirm':
        message = validateConfirm(input.value, password);
        break;
    }

    if (message) {
      input.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
      return false;
    }

    input.removeAttribute('aria-invalid');
    errorEl.textContent = '';
    return true;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();

    var order = ['name', 'email', 'password', 'confirm'];
    var firstInvalid = null;

    for (var i = 0; i < order.length; i++) {
      if (!validateField(order[i])) {
        if (firstInvalid === null) {
          firstInvalid = order[i];
        }
      }
    }

    if (firstInvalid !== null) {
      document.getElementById(firstInvalid).focus();
      return;
    }

    var name = document.getElementById('name').value.trim();
    form.hidden = true;
    success.textContent = 'Welcome, ' + name + '!';
    success.hidden = false;
  });
})();
```

This looks good. Let me finalize the CSS.

Let me reconsider the CSS once more for contrast and clarity. I think it's good.

Let me write final CSS:

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --border: #595959;
  --error: #7a0000;
  --focus: #0056d6;
  --accent: #0056d6;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--text);
  background: var(--bg);
}

main {
  max-width: 34rem;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1.5rem;
  font-size: 1.75rem;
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
  color: var(--text);
  background: #ffffff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0;
  color: var(--error);
  font-weight: 600;
  font-size: 0.95rem;
}

button {
  padding: 0.75rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#success {
  padding: 1rem 1.25rem;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--text);
  background: #e7f4e8;
  border: 2px solid #2e7d32;
  border-radius: 4px;
}

#success[hidden] {
  display: none;
}
```

Wait, I need to double check the success background #e7f4e8 with border #2e7d32 and text #1a1a1a. Text contrast on #e7f4e8: #e7f4e8 is very light green, luminance high, so #1a1a1a contrast is high. Good.

Now, the input border #595959 — that's fine for a border, not text. Contrast of border isn't a text requirement. But some might argue the border should be visible. #595959 on white is fine.

Let me reconsider focus outline color #0056d6 on white input background — 6.37:1, visible. Good. And on the button (also #0056d6), the focus outline #0056d6 would blend. But buttons have white text; the outline is around the button, on the background. The button background is #0056d6, and focus outline is #0056d6 — that would be invisible on the button's own background! Hmm. Let me reconsider.

Actually, the focus outline is drawn around the element's border box. For the button, the area immediately outside the border is the page background (white) or adjacent content, not the button's own background. So the outline #0056d6 on white page background is visible. But if there's adjacent blue content, it might blend. Generally it's fine. But to be safe, let me use a darker focus color or add outline-offset so it's on the page background. I have outline-offset: 2px on button, so the outline is separated from the button by 2px of page background. Good, it'll be visible.

Actually, let me use a focus color that contrasts well on both white and blue. #0056d6 on white = 6.37:1 (good). #0056d6 on blue (#0056d6) = 1:1 (bad, but only if adjacent). With outline-offset, it's on white. Fine.

Alternatively, use a black focus ring: #000. #000 on white = 21:1, #000 on blue = high contrast. That's safer. Let me use #000000 or a dark color for focus. Actually, a common accessible focus is a dark outline. Let me use #1a1a1a? No. Let me use a distinct focus color. Let me use #0b5cad or... hmm.

Actually, let me just use a black focus ring for maximum visibility: `--focus: #000000;` with 3px. But black might look harsh. Let me use a dark blue-black. Actually, let me keep #0056d6 but ensure offset. It's fine.

Hmm, let me reconsider. Many accessible designs use a focus ring that's clearly visible. Let me use a two-part approach: outline 3px solid #0056d6 with outline-offset 2px. For the button, the offset puts it on white page bg. For inputs, offset puts it on white bg. Good. I'll keep #0056d6.

Actually, to be extra safe and simple, let me use a focus color of #002366 (dark blue) which contrasts on both white and blue. #002366 on white: very high contrast. #002366 on blue button background (with offset, on white) — fine. Let me use #002366. Hmm, but that's quite dark. Let me just use #0056d6 with offset; it's standard and works.

Let me finalize with #0056d6 focus and outline-offset.

Actually, I realize there might be an even simpler and safer choice: use outline-style solid and a color like #1a56db with offset. I'll go with #0056d6.

OK let me also reconsider: do I need `outline-offset` for inputs? I have 1px. That separates from border. Fine.

Let me finalize.

Let me reconsider whether role="alert" could cause issues. Actually, I'll keep it. It's good practice for error messages.

Hmm, wait. Let me reconsider. There's a potential WCAG concern: role="alert" on empty paragraphs. When empty, there's nothing to announce, so no issue. When populated on submit, it announces. Good.

But actually, one concern: if I set role="alert" and the element is not initially in the DOM order that AT expects... no, it's fine.

Let me also reconsider: should the error messages be associated with the input via aria-describedby? Yes, I have aria-describedby="name-error" etc. Good. This is required by requirement 2.

Alright, let me also double-check: requirement 2 says "referenced by the field's `aria-describedby`". So each field's aria-describedby points to its error id. Good.

Let me finalize all files.

Actually, let me reconsider the initial `aria-invalid="false"`. Some validators/testers might check that valid fields don't have aria-invalid="true". Starting with "false" and removing it when valid is fine. But actually, requirement 4 says "a valid field has no `aria-invalid="true"`". Having aria-invalid="false" satisfies "no aria-invalid=true". Good.

Let me write final answer.

Let me reconsider one more time the success div. I set initial content "Welcome, !" and hidden attribute. On submit I set textContent to full message and remove hidden. Good.

Let me also make sure the form hiding doesn't break anything. form.hidden = true sets display:none. Good.

I think this is complete. Let me write it out.

Actually, let me reconsider whether I should keep the success text initial value. If I set `success.textContent = 'Welcome, ' + name + '!'`, that's correct. The initial "Welcome, !" is just placeholder but hidden. Fine.

Let me write the final files.

I'm confident in the solution. Let me present it.