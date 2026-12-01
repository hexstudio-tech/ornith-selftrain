The test is failing because `#signup` is visible when it should be hidden. The issue is that Playwright's `toBeHidden()` checks for the `hidden` attribute OR `display: none`.

Looking at my code, I have:
- `.is-hidden` class with `display: none`
- `[hidden]` with `display: none`

The problem is that I'm using `form.classList.add('is-hidden')` which adds the CSS class with `display: none`. But Playwright's `toBeHidden()` might be checking for the `hidden` attribute specifically, OR it might be detecting the element as visible because of some issue.

Wait, looking at the error:
```
14 × locator resolved to <form id="signup" novalidate="" class="is-hidden">…</form>
```

So the form has `class="is-hidden"` but Playwright still thinks it's visible. This means my `.is-hidden` CSS isn't being applied, OR there's a specificity issue.

Let me look at my CSS:
```css
form {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.field {
  ...
}

.is-hidden {
  display: none;
}
```

The issue is specificity. `form` selector has specificity (0,1,0) and `.is-hidden` has specificity (0,1,0). Since they're equal, the last one wins. In my CSS, `.is-hidden` comes after `form`, so `.is-hidden` should win...

Wait, but `form` is defined before `.is-hidden`. Let me check the order:

```css
form { ... }  /* comes first */
...
.is-hidden { display: none; }  /* comes after */
```

So `.is-hidden` should win with `display: none`. That should work.

Hmm, but the test says it's visible. Let me think about why.

Actually, wait. Playwright's `toBeHidden()` checks:
- `hidden` attribute is set
- OR `display: none`
- OR `visibility: hidden`
- OR element is not rendered (e.g., inside `<template>`)

The element has `class="is-hidden"` with `display: none`. This should be hidden.

But maybe there's an issue. Let me reconsider.

Actually, I wonder if the issue is that when I do `form.classList.add('is-hidden')`, but the CSS `.is-hidden { display: none; }` isn't overriding `form { display: flex; }` due to specificity being equal and order...

Actually let me re-examine. The `form` selector and `.is-hidden` selector both have specificity 0,1,0. The one that appears LAST in the stylesheet wins. 

In my CSS, the order is:
1. `form` block
2. ... other stuff ...
3. `.is-hidden` block

So `.is-hidden` comes last and should win.

But wait — maybe the issue is that Playwright considers it visible because... hmm.

Actually, let me reconsider. Maybe the problem is that I'm relying on the class, but I should use the `hidden` attribute instead which is more reliable for Playwright.

Let me change the approach:
- Add `hidden` attribute to `#success` initially (already done)
- For `#signup`, instead of adding a class, use `form.hidden = true` or set the `hidden` attribute.

Actually, the cleanest fix is to use the `hidden` attribute for both. Let me update:

In app.js:
```javascript
if (hasErrors) {
  if (firstInvalid) {
    document.getElementById(firstInvalid).focus();
  }
  return;
}

form.setAttribute('hidden', '');
success.removeAttribute('hidden');
```

And in CSS, I'll keep `.is-hidden` but also handle `[hidden]`. Actually, let me just rely on the `hidden` attribute.

Wait, but there might be another issue. Let me think about whether the `hidden` attribute approach works with Playwright.

Playwright `toBeHidden()`:
- Checks if the element is hidden. An element is considered hidden if:
  - It has the `hidden` attribute
  - OR `display: none`
  - OR `visibility: hidden` or `collapse`
  - OR its computed offset width/height is 0

Using `form.hidden = true` sets the `hidden` attribute, which Playwright recognizes as hidden. 

Let me also double check the success div. It starts with `hidden` attribute. On success, I remove it.

Let me also verify the test expectations more carefully.

Test 1: labels, describedby and initial state
- All labels present with correct `for`
- All inputs have `aria-describedby` referencing error elements
- Error elements empty
- No `aria-invalid`
- `#success` hidden initially

Test 2: empty submit marks all invalid and focuses name
- Submit empty form
- All fields aria-invalid
- All error messages non-empty
- Focus on name

Test 3: each rule individually
- name: empty → error
- email: invalid format → error
- password: <8 chars or no digit → error
- confirm: mismatch → error

Test 4: focus goes to first invalid field
- Submit with multiple errors
- Focus on first invalid

Test 5: errors clear after correction and success shows
- Fill valid values
- Submit
- `#signup` hidden
- `#success` visible with correct text

Test 6: no accessibility violations

My implementation looks correct except for the hiding mechanism. Let me fix it to use the `hidden` attribute.

Actually, I realize the issue might be more subtle. Let me reconsider the CSS.

Actually, I bet the problem is the specificity/order issue OR that Playwright's visibility detection is checking something. Let me just use the `hidden` attribute to be safe.

Let me rewrite app.js:

```javascript
document.addEventListener('DOMContentLoaded', () => {
  const form = document.getElementById('signup');
  const name = document.getElementById('name');
  const email = document.getElementById('email');
  const password = document.getElementById('password');
  const confirm = document.getElementById('confirm');
  const success = document.getElementById('success');

  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  const validators = {
    name: () => {
      const value = name.value.trim();
      if (!value) return 'Please enter your full name.';
      return '';
    },
    email: () => {
      const value = email.value.trim();
      if (!value) return 'Please enter your email address.';
      if (!emailRegex.test(value)) return 'Please enter a valid email address.';
      return '';
    },
    password: () => {
      const value = password.value;
      if (!value) return 'Please enter a password.';
      if (value.length < 8) return 'Password must be at least 8 characters.';
      if (!/\d/.test(value)) return 'Password must contain at least one digit.';
      return '';
    },
    confirm: () => {
      const value = confirm.value;
      if (!value) return 'Please confirm your password.';
      if (value !== password.value) return 'Passwords do not match.';
      return '';
    },
  };

  const fieldOrder = ['name', 'email', 'password', 'confirm'];

  function validateField(field) {
    const message = validators[field]();
    const errorEl = document.getElementById(`${field}-error`);
    const inputEl = document.getElementById(field);

    if (message) {
      inputEl.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
      errorEl.classList.remove('is-hidden');
    } else {
      inputEl.removeAttribute('aria-invalid');
      errorEl.textContent = '';
      errorEl.classList.add('is-hidden');
    }
    return message;
  }

  fieldOrder.forEach((field) => {
    const input = document.getElementById(field);
    input.addEventListener('input', () => {
      if (validators[field]()) {
        input.removeAttribute('aria-invalid');
        document.getElementById(`${field}-error`).classList.add('is-hidden');
      }
    });
  });

  form.addEventListener('submit', (event) => {
    event.preventDefault();

    let firstInvalid = null;

    for (const field of fieldOrder) {
      const message = validateField(field);
      if (message && !firstInvalid) {
        firstInvalid = field;
      }
    }

    const hasErrors = fieldOrder.some((field) => validators[field]());

    if (hasErrors) {
      if (firstInvalid) {
        document.getElementById(firstInvalid).focus();
      }
      return;
    }

    form.setAttribute('hidden', '');
    success.removeAttribute('hidden');
    success.textContent = `Welcome, ${name.value.trim()}!`;
});
```

Wait, I need to set the text before or after removing hidden. Order doesn't matter much for correctness, but let me set text first then remove hidden.

Actually, let me reconsider. There's a subtle issue: the live validation `input` listener. When the test fills in valid values, the input events fire and clear the errors. Then submit. That should work.

But wait, there's a potential issue with the live validation. When the test fills fields, each `input` event fires. For valid entries, it removes aria-invalid and hides errors. Good.

But there's a subtle concern: the live validation only clears if the field is now valid. If a field is still invalid, it leaves it as-is (which might have been set by submit). That's fine.

Now, the key fix: use `hidden` attribute for `#signup`.

Let me also reconsider the CSS to make sure `.is-hidden` for error messages and `[hidden]` for form work.

Actually, I'll keep the `.is-hidden` class for error messages (it's fine) and use the `hidden` attribute for the form and success.

Let me verify the CSS `[hidden]` rule:
```css
[hidden] {
  display: none;
}
```

This applies to `#signup` when it has the `hidden` attribute. Good.

And `#success` starts with `hidden` attribute, so it's hidden initially. On success, I remove it.

Let me finalize.

Actually, let me reconsider whether there might be an issue with the live input handler interfering. When Playwright's `fill` method types into each field, it dispatches input events. For the final valid submission, all fields are valid, so errors get cleared. Then submit → all valid → hide form, show success.

One concern: the `fill` in test 5 fills name, email, password, confirm in order. Each triggers input handler. Since all are valid, errors clear. Then submit.

This should work.

Let me also double-check the accessibility test won't fail. The main concerns:
- All inputs have associated labels ✓
- aria-describedby ✓
- aria-invalid on invalid ✓
- role=status on success ✓
- color contrast: 
  - text #1a1a1a on white: contrast ratio ~16:1 ✓
  - error #b3261e on white: let me estimate. #b3261e = rgb(179, 38, 30). 
    - Relative luminance: 
      - R: 179/255 = 0.702 → ((0.702+0.055)/1.055)^2.4 = (0.754)^2.4
      - Actually let me just estimate. Dark red on white should be well above 4.5:1.
  - primary #0b5cad text #ffffff on button: blue, good contrast ✓
  - success text #1a1a1a on #eef4f9: good ✓

Everything looks good. Let me write the final files.

Let me make sure I output all three files completely.

For the CSS, I'll keep it mostly the same but ensure the `.is-hidden` and `[hidden]` rules are correct.

Let me write out the final version.