Let me build this step by step. I need to create three files: index.html, style.css, and app.js.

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
   - if anything invalid, keyboard focus moves to FIRST invalid field (in order above) and nothing else happens

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with text `Welcome, <trimmed name>!`

6. Page must not reload or navigate on submit.

7. No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors are shown.

Let me think about the accessibility requirements carefully. WCAG 2 AA requires:
- Colour contrast ratio of at least 4.5:1 for normal text (and 3:1 for large text)
- Error indication should not rely solely on colour
- Labels associated with form controls

For error messages, I should use a colour that has sufficient contrast against the background. Let me use a dark red/maroon for error text to ensure contrast.

Let me pick colors:
- Background: white (#ffffff) or a light color
- Text: dark (#1a1a1a or similar)
- Error: dark red (#b00020 or #900010) - this has good contrast on white

Let me verify contrast. For error text, I'll use a dark red like #a00020 or #990000. Let me use #8b0000 (dark red) which definitely has good contrast.

Actually, let me be careful. Let me compute some contrast ratios.

For text on white background (#ffffff):
- #900000 (dark red): luminance? Let me estimate. This is a deep red. Contrast against white is around 5.5:1 or so. Should be OK.
- Let me use #8b0000 which is even darker, definitely > 4.5:1.

Let me also make sure the labels have good contrast. Dark text on light background is fine.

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
  <main>
    <h1>Create your account</h1>
    <form id="signup" novalidate>
      <div class="field">
        <label for="name">Full name</label>
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error">
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error">
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error">
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" hidden>Welcome, ...</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the requirement says `<div id="success" role="status">`. Let me use that. For hidden initially, I can use the `hidden` attribute or CSS. The requirement says "Before that, `#success` is not visible." I'll use CSS to hide it, or the hidden attribute. Let me think - using the `hidden` attribute is clean and accessible. But I need to show it via JS. I can toggle the hidden attribute. Or I can use CSS opacity/visibility. Let me use CSS to control visibility but start hidden.

Actually, let me use CSS. I'll set `#success { display: none; }` and when valid, I'll add a class or set display. But the requirement says it "becomes visible". Let me just toggle a class or use the hidden attribute.

Let me use the `hidden` attribute approach but control via CSS too. Actually, mixing hidden attribute and CSS display can be tricky. The `hidden` attribute sets display:none via UA stylesheets. If I set `display: none` in CSS and also use the hidden attribute, they're consistent. Let me just use CSS `display: none` and toggle it in JS by adding/removing a class or changing style.

Hmm, but for accessibility, when the success message appears, it should be announced. role="status" with aria-live would help. Actually role="status" is a polite live region. If I change its text content, screen readers will announce it. But if it's display:none then display:block, screen readers announce the change too. Let me make sure the text is set correctly.

Let me think about whether to pre-set the text or set it via JS. The requirement says the success div becomes visible "with the text `Welcome, <trimmed name>!`". So I need to set the text to include the name. I'll set it in JS. But the div should exist. Let me set a placeholder initially or set it via JS.

Let me set it via JS to be safe, since the name is dynamic.

Now for the "not visible before" - I'll use CSS `display: none`.

Let me write the CSS.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #595959;
  --error: #8b0000;
  --focus: #0056d6;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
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
  font-size: 1.6rem;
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
  gap: 0.35rem;
}

label {
  font-weight: 600;
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  border: 2px solid var(--border);
  border-radius: 4px;
  color: var(--text);
  background: #fff;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

button {
  padding: 0.7rem 1.25rem;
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

button:hover {
  background: #0040a8;
}

.error {
  margin: 0;
  color: var(--error);
  font-size: 0.9rem;
  min-height: 0;
}

.error:not(:empty) {
  min-height: 1.2em;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

#success {
  display: none;
  padding: 1rem 1.25rem;
  background: #e6f4ea;
  color: #143d1f;
  border: 2px solid #1b5e2b;
  border-radius: 4px;
  font-weight: 600;
}

#success[aria-hidden="false"] {
  display: block;
}
```

Hmm, let me reconsider the success visibility. I'll use the `hidden` attribute. Actually, let me use a simpler approach. I'll hide via CSS `display: none` and show by toggling a class `.is-visible`. Or I can use the `hidden` attribute directly in JS.

Let me use the `hidden` attribute. Initially the div has no hidden attribute but CSS `display: none`. Wait, that's contradictory. Let me just do:

CSS: `#success { display: none; }`
JS: to show, set `success.style.display = 'block'` or add class.

Actually cleaner: use a class. Let me define:

CSS: `#success { display: none; }`
When valid: `document.getElementById('success').classList.add('is-shown')` and `.is-shown { display: block; }`

That works.

Now let me reconsider the error colour contrast. #8b0000 on white. Let me compute.

#8b0000 = rgb(139, 0, 0). 
Relative luminance: 
- R: 139/255 = 0.545, linearized: ((0.545+0.055)/1.055)^2.4 = (0.6/1.055)^2.4 = (0.5687)^2.4. ln(0.5687) = -0.5644, *2.4 = -1.3546, exp = 0.258.
- G: 0
- B: 0
L = 0.2126*0.258 + 0 = 0.0548.
White L = 1.0.
Contrast = (1.0 + 0.05) / (0.0548 + 0.05) = 1.05/0.1048 = 10.02:1. 

So #8b0000 has about 10:1 contrast, excellent.

For the success background #e6f4ea with text #143d1f:
#143d1f = rgb(20, 61, 31).
- R: 20/255 = 0.0784, linear: ((0.0784+0.055)/1.055)^2.4 = (0.1270)^2.4. ln(0.127) = -2.063, *2.4 = -4.95, exp = 0.00707.
- G: 61/255 = 0.2392, linear: ((0.2392+0.055)/1.055)^2.4 = (0.2789)^2.4. ln(0.2789) = -1.276, *2.4 = -3.063, exp = 0.0467.
- B: 31/255 = 0.1216, linear: ((0.1216+0.055)/1.055)^2.4 = (0.1674)^2.4. ln(0.1674) = -1.787, *2.4 = -4.289, exp = 0.0137.
L = 0.2126*0.00707 + 0.7152*0.0467 + 0.0722*0.0137 = 0.001503 + 0.03340 + 0.000989 = 0.03589.
#e6f4ea = rgb(230, 244, 234).
- R: 230/255 = 0.902, linear: ((0.902+0.055)/1.055)^2.4 = (0.9071)^2.4. ln(0.9071) = -0.0975, *2.4 = -0.234, exp = 0.791.
- G: 244/255 = 0.957, linear: ((0.957+0.055)/1.055)^2.4 = (0.9592)^2.4. ln(0.9592) = -0.0417, *2.4 = -0.0999, exp = 0.905.
- B: 234/255 = 0.9176, linear: ((0.9176+0.055)/1.055)^2.4 = (0.9218)^2.4. ln(0.9218) = -0.0814, *2.4 = -0.1954, exp = 0.8224.
L = 0.2126*0.791 + 0.7152*0.905 + 0.0722*0.8224 = 0.1682 + 0.6473 + 0.05938 = 0.8749.
Contrast = (0.8749 + 0.05)/(0.03589 + 0.05) = 0.9249/0.08589 = 10.77:1. 

Now for the border #1b5e2b - that's decorative, not text, so it's fine, but let me make sure it has 3:1 contrast against the background. Actually borders are considered graphical objects that need 3:1 against adjacent colors. #1b5e2b on #e6f4ea:
#1b5e2b = rgb(27, 94, 43).
- R: 27/255 = 0.1059, linear: ((0.1059+0.055)/1.055)^2.4 = (0.1525)^2.4. ln(0.1525) = -1.880, *2.4 = -4.512, exp = 0.011.
- G: 94/255 = 0.3686, linear: ((0.3686+0.055)/1.055)^2.4 = (0.4015)^2.4. ln(0.4015) = -0.9127, *2.4 = -2.190, exp = 0.1119.
- B: 43/255 = 0.1686, linear: ((0.1686+0.055)/1.055)^2.4 = (0.2119)^2.4. ln(0.2119) = -1.551, *2.4 = -3.722, exp = 0.0242.
L = 0.2126*0.011 + 0.7152*0.1119 + 0.0722*0.0242 = 0.002339 + 0.08003 + 0.001747 = 0.08412.
Contrast with bg 0.8749: (0.8749+0.05)/(0.08412+0.05) = 0.9249/0.1341 = 6.9:1. Good, > 3:1.

Now let me reconsider focus outline color #0056d6 on white. That's for the outline which is separate from the border. The focus ring needs 3:1 contrast against adjacent colors. #0056d6 on white:
#0056d6 = rgb(0, 86, 214).
- R: 0
- G: 86/255 = 0.3373, linear: ((0.3373+0.055)/1.055)^2.4 = (0.3719)^2.4. ln(0.3719) = -0.9893, *2.4 = -2.374, exp = 0.0931.
- B: 214/255 = 0.8392, linear: ((0.8392+0.055)/1.055)^2.4 = (0.8476)^2.4. ln(0.8476) = -0.1653, *2.4 = -0.3967, exp = 0.6727.
L = 0.2126*0 + 0.7152*0.0931 + 0.0722*0.6727 = 0 + 0.06659 + 0.04857 = 0.1152.
Contrast with white: (1.0+0.05)/(0.1152+0.05) = 1.05/0.1652 = 6.35:1. Good.

But wait, the focus outline is 3px solid and offset. When the input has a 2px border, the outline appears outside. The adjacent color behind the outline... the body background is white. So 6.35:1 is fine.

Actually, let me reconsider. For the focus indicator, WCAG 2.4.7 (Level AA) requires a visible focus indicator. A 3px outline is generally acceptable. Good.

Now, the button hover color #0040a8 - it's a darker shade, but it's still a button. The normal button state #0056d6 with white text:
White text on #0056d6:
White L = 1.0. #0056d6 L = 0.1152.
Contrast = (1.0+0.05)/(0.1152+0.05) = 1.05/0.1652 = 6.35:1. Good for normal text.

Now let me think about the input border color #595959. That's a mid-gray. It's a graphical object (border). When focused, the outline provides the focus indicator. The border itself... hmm, is the border required to have contrast? The border is adjacent to the white background and white text. Actually the border is a graphical object, needs 3:1 against adjacent colors. #595959 on white:
#595959 = rgb(89, 89, 89). All channels equal.
L = 0.5922^2.4 roughly. 89/255 = 0.349, linear: ((0.349+0.055)/1.055)^2.4 = (0.3821)^2.4. ln(0.3821) = -0.962, *2.4 = -2.309, exp = 0.0994.
So L ≈ 0.0994.
Contrast with white: (1.0+0.05)/(0.0994+0.05) = 1.05/0.1494 = 7.03:1. Good, > 3:1.

Now, an important accessibility consideration: error messages should not rely solely on color. I'm using aria-invalid and an error message text, plus border color. The text message is the primary indicator, so that's good. The color is supplementary.

Also, I should make sure that when there's an error, the field's label and error are properly associated. The aria-describedby points to the error paragraph. Good.

Let me also think about `role="alert"` on the error paragraph. When it gets text, role="alert" (which is aria-live="assertive") will announce it. Actually, for form errors, it's common to use role="alert" or aria-live. But the requirement says the error element is `<p id="...-error">`. It doesn't forbid adding role. Let me add role="alert" and aria-live="polite". Actually, on submit, using assertive might be more appropriate since it's a direct response to a user action. But let me use polite to be less jarring. Hmm, actually for form validation errors, assertive (role="alert") is recommended because the user needs to know immediately. But it can be disruptive. Let me use role="alert" which is assertive. Actually, let me reconsider.

The requirement says: "Every field has an error element `<p id="<field id>-error">`". It doesn't say I can't add attributes. Adding role="alert" is good practice. But let me be careful — when the page loads, these paragraphs are empty. role="alert" with empty content is fine.

Actually, I realize there might be a concern: if I use role="alert" and the content changes on each validation, it announces each time. That's fine.

Let me also think about whether to validate on input or only on submit. The requirement says "On submit, validate all fields". So I'll validate on submit. But it might be nice to also clear errors as the user fixes them. The requirement doesn't require live validation during typing, only on submit. Let me keep it simple and validate on submit. But I could also clear errors on input for better UX. Let me think...

The requirement: "a valid field has no `aria-invalid="true"` and an empty error element". This implies that after validation, valid fields should be cleaned. If I only validate on submit, then before submit, fields have no aria-invalid and empty errors (initial state). On submit, invalid ones get marked. That satisfies the requirement.

But there's a subtle issue: if a user submits, gets errors, then fixes a field and submits again without re-validating... well, submit always re-validates all fields, so it's fine.

Let me keep validation on submit only, which matches the requirement precisely. Actually, let me also add clearing of errors when the user types in a field, for better UX and to avoid stale errors. Hmm, but that might conflict with "if anything is invalid, keyboard focus moves to the FIRST invalid field and nothing else happens." Let me not over-engineer. I'll validate on submit.

Actually, let me reconsider. There's a common pattern where you clear the error for a specific field as soon as the user starts typing in it. This is good UX. But the requirement focuses on submit behavior. Let me add a light touch: on input, if the field currently has an error, re-validate just that field and clear if valid. This improves UX without violating requirements. But it adds complexity. Let me keep it minimal but correct.

Actually, I'll keep it simple: validate on submit. This is the cleanest interpretation. Let me not add per-field live validation to avoid edge cases.

Wait, but there's a consideration for the focus requirement. "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So on submit, if invalid, focus first invalid field and preventDefault. If valid, show success.

Let me write the JS.

```js
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var order = ['name', 'email', 'password', 'confirm'];

  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function getMessage(value, id) {
    switch (id) {
      case 'name':
        if (!value.trim()) return 'Please enter your full name.';
        return '';
      case 'email':
        if (!value.trim()) return 'Please enter your email address.';
        if (!EMAIL_RE.test(value)) return 'Please enter a valid email address.';
        return '';
      case 'password':
        if (!value) return 'Please enter a password.';
        if (value.length < 8) return 'Password must be at least 8 characters.';
        if (!/\d/.test(value)) return 'Password must contain at least one digit.';
        return '';
      case 'confirm':
        var pw = document.getElementById('password').value;
        if (!value) return 'Please confirm your password.';
        if (value !== pw) return 'Passwords do not match.';
        return '';
      default:
        return '';
    }
  }

  function setError(id, message) {
    var input = document.getElementById(id);
    var error = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      error.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      error.textContent = '';
    }
  }

  function validate() {
    var firstInvalid = null;
    for (var i = 0; i < order.length; i++) {
      var id = order[i];
      var value = document.getElementById(id).value;
      var message = getMessage(value, id);
      setError(id, message);
      if (message && !firstInvalid) {
        firstInvalid = id;
      }
    }
    return firstInvalid;
  }

  form.addEventListener('submit', function (e) {
    e.preventDefault();
    var firstInvalid = validate();
    if (firstInvalid) {
      document.getElementById(firstInvalid).focus();
      return;
    }
    // All valid
    var name = document.getElementById('name').value.trim();
    success.textContent = 'Welcome, ' + name + '!';
    success.classList.add('is-shown');
    form.hidden = true;
  });
})();
```

Wait, the requirement says "the form is hidden". I can use the `hidden` attribute on the form, or CSS. Let me use the `hidden` attribute which is accessible (it removes from accessibility tree, which is fine since success is shown). Actually, when I hide the form and show success, the screen reader will announce the success via role="status" (polite live region). Good.

But wait — using `form.hidden = true` removes the form from the accessibility tree. The success div with role="status" will be announced. Good.

However, there's a subtlety: I set success.textContent then add class. The order matters for announcement. Setting textContent first, then making it visible. Actually role="status" announces content changes. Let me set text and add class. The live region should announce.

Let me reconsider the visibility approach. I'll use CSS `#success { display: none; }` and `.is-shown { display: block; }`. Adding the class triggers display change. Good.

Now, let me reconsider: should the success message be set in HTML as a default or via JS? Since it includes the name, JS is needed. But the div must exist in HTML. Let me put a placeholder or nothing. I'll leave it empty in HTML and set via JS. Actually, let me put a default that gets overwritten, or leave empty. Let me leave it empty in HTML and set via JS.

Hmm, but if JS fails, the success won't show. That's fine for this task.

Let me reconsider the `hidden` attribute on success initially. The requirement says "Before that, #success is not visible." Using CSS display:none achieves this. I don't need the hidden attribute. But should I add `hidden` attribute initially and toggle it? If I use both CSS display:none and the hidden attribute, they're consistent. Let me just use CSS display:none and toggle via class. That's clean.

Actually, wait. Let me reconsider using the `hidden` attribute for success. The `hidden` attribute is the semantic way to hide content that's not relevant. When I want to show it, I remove the attribute. Screen readers announce role="status" content changes. Let me use the hidden attribute approach:

HTML: `<div id="success" role="status">Welcome, ...</div>` (no hidden attribute, but CSS display:none)

Hmm, if I use CSS display:none, the hidden attribute isn't needed. Let me just use CSS.

Actually, let me reconsider. There's a question of whether to set the success text in HTML or JS. If I set it in HTML, I can't include the dynamic name. So I must set it via JS. Let me set it via JS.

But actually, I could pre-populate with a static message and update it. Let me just set it via JS entirely.

Let me also double check: the requirement says the success div text should be `Welcome, <trimmed name>!`. So "Welcome, Ada Lovelace!". My JS does `'Welcome, ' + name + '!'` where name is trimmed. Good.

Now let me reconsider accessibility more carefully.

WCAG 2.1 AA requirements relevant here:
- 1.1.1 Non-text Content (N/A - no images)
- 1.3.1 Info and Relationships (N/A mostly, but labels are associated)
- 1.4.3 Contrast (Minimum) - need 4.5:1 for text. ✓ (checked colors)
- 1.4.11 Non-text Contrast - graphical objects need 3:1. The input borders and error indicators. ✓
- 2.1.1 Keyboard - all functionality via keyboard. The form is keyboard accessible. ✓
- 2.4.7 Focus Visible - focus indicators visible. ✓ (3px outline)
- 2.4.3 Focus Order - focus order follows logical order. ✓ (DOM order)
- 3.3.1 Error Identification - errors identified in text. ✓ (error messages in text)
- 3.3.2 Labels or Instructions - fields have labels. ✓
- 4.1.2 Name, Role, Value - inputs have names (text, email, password), buttons have names ("Create account"). ✓
- 4.1.3 Status Messages - role="status" for success, role="alert" for errors. ✓

Let me make sure the button has a text name. The button contains "Create account" as text, so its accessible name is "Create account". ✓

Let me make sure inputs have proper types. name is type="text", email is type="email", password and confirm are type="password". ✓

Let me reconsider the `role="alert"` on empty paragraphs. Actually, an empty live region with role="alert" might cause screen readers to announce nothing initially (good). When content is added, it announces. That's the desired behavior. But there's a subtle issue: some screen readers announce "empty" if the region has role but is empty? No, empty content means nothing announced. Good.

Actually, let me reconsider whether to use role="alert" or just leave it. The requirement doesn't mandate live regions. But for good UX and accessibility, live regions are recommended. However, I want to avoid potential issues. Let me use role="alert" on error paragraphs and role="status" on success. These are standard best practices.

Hmm, one concern: role="alert" is equivalent to aria-live="assertive". When the user submits and errors appear, assertive announcements will interrupt. This is actually the recommended behavior for form validation errors per WCAG techniques. So it's fine.

Let me also think about whether the error paragraphs should have aria-live="polite" instead. For immediate feedback on submit, assertive is appropriate. Let me use role="alert".

Now, let me reconsider the focus management. On submit with invalid fields, I move focus to the first invalid field. The requirement says "keyboard focus moves to the FIRST invalid field (in the order above)". My order array is ['name', 'email', 'password', 'confirm'], which matches the DOM order. Good.

"and nothing else happens" - so I should not show success, not do anything else. My code returns after focusing. Good.

Let me also make sure I preventDefault to avoid reload. ✓

Now, let me reconsider: when the form is valid and I show success and hide the form, should I move focus? The requirement doesn't specify. But for accessibility, moving focus to the success message would be good so screen reader users know something happened. However, role="status" will announce it. Let me consider moving focus to success. Actually, the requirement says for the invalid case "nothing else happens", but for the valid case it doesn't specify focus. Let me move focus to the success message for better UX. Actually, let me reconsider — moving focus might not be required and could complicate. But it's good practice. Let me add focus to success. Hmm, but if I move focus to a div, I need tabindex="-1" on it. Let me add that.

Actually, let me keep it simple and move focus to success for accessibility. I'll add tabindex="-1" and call focus().

Wait, but the requirement says the success div has role="status". Moving focus to it is fine. Let me add tabindex="-1".

Actually, let me reconsider. Is moving focus necessary? role="status" polite live region will announce when content changes, even without focus. But moving focus ensures the user notices. For a better experience, I'll move focus. Let me add it.

Hmm, but there's a subtlety: if I move focus to success and it's display:none then display:block, the focus moves when it becomes visible. Should be fine.

Let me finalize the JS with focus on success.

Actually, let me reconsider whether to move focus. The task is quite specific. Let me not overthink. Moving focus to the success message is a reasonable accessibility improvement and doesn't violate any requirement. I'll include it.

Let me also reconsider: after showing success, should I keep the form in the DOM but hidden? Yes, form.hidden = true hides it. The success shows. Good.

Now let me reconsider the CSS for the form hidden state. If I use form.hidden = true, the UA stylesheet sets display:none. Good. The success div shows.

Let me also add a transition? Not necessary. Let me keep it simple.

Let me reconsider the overall layout and make it look reasonable.

Let me also double-check: the requirement says each field has a visible `<label for=...>`. My labels are visible (not visually hidden). ✓

Let me reconsider the label for confirm. The input id is "confirm", label "for="confirm"". Label text "Confirm password". ✓

Now, let me reconsider the error message for confirm. The rule: "confirm: equal to password (and not empty)". So if confirm is empty, it's invalid. My getMessage for confirm: if empty, "Please confirm your password." If not equal to password, "Passwords do not match." Good. But note: if confirm is empty and password is also empty, it says "Please confirm your password." That's fine.

Wait, there's a subtle issue. What if password is empty and confirm is empty? Then confirm error is "Please confirm your password." And password error is "Please enter a password." Both invalid. First invalid is name (if name empty) or email or password. Order matters. Good.

Let me also reconsider: the requirement says password "at least 8 characters and at least one digit". My check: if empty "Please enter a password." Then length < 8, then no digit. Good. But should empty password show "Please enter a password" or the length message? The rule says "at least 8 characters". An empty password has 0 characters, which is < 8. But showing "Please enter a password" is clearer. Actually, the requirement doesn't specify the message text, just that it's non-empty. So either is fine. Let me keep "Please enter a password." for empty.

Hmm, actually, let me reconsider. The requirement says "password: at least 8 characters and at least one digit". It doesn't say "not empty" for password (unlike confirm which says "and not empty"). But an empty password trivially fails "at least 8 characters". So I could just check length and digit. But showing a specific "please enter" message is nicer. Let me keep the empty check but it's optional. Actually, to be safe and match the rules precisely, let me check length and digit. If empty, length < 8 catches it. But the message "at least 8 characters" for an empty field is slightly odd. Let me keep the empty check for clarity. It doesn't violate anything.

Actually, wait. Let me reconsider. If I have the empty check first, then for an empty password the message is "Please enter a password." That's fine and non-empty. Good.

Let me now also think about whether email should check for empty. The rule: "email: matches regex". An empty string doesn't match the regex (since it requires @ etc.), so it's invalid. My code checks empty first with "Please enter your email address." then regex. Good.

Now let me reconsider the name rule: "not empty after trimming". My check: if (!value.trim()) return error. Good.

Let me finalize.

One more accessibility consideration: the error messages use color #8b0000 (dark red) which has high contrast. But I should also ensure the error isn't conveyed by color alone. Since there's text, it's fine. Also, the input gets a border color change (aria-invalid border). That's supplementary. Good.

Let me also make sure the error text is large enough or has good contrast. Error text is 0.9rem (14.4px), which is normal text size, needs 4.5:1. #8b0000 on white is 10:1. ✓

Let me reconsider the focus outline width. 3px might be thin but combined with offset it's visible. Let me make it 3px solid with offset 1px. Actually, let me make the focus ring more prominent. Let me use a 2px outline with a 2px offset, or 3px. WCAG doesn't specify exact width, just "visible". A 3px outline is generally considered visible. Let me keep 3px. Actually, let me use a combination: outline 2px solid with offset, plus the existing border. Hmm. Let me just use a clear 3px outline. Actually, let me reconsider - some reviewers want a thicker or more visible ring. Let me use outline-width: 3px and a distinct color. That should be visible.

Let me also add focus-visible handling. Since we're not using pointer events much, :focus is fine. But :focus shows focus for mouse clicks too, which is acceptable (WCAG allows focus-visible but :focus is acceptable as long as it's visible). Actually, :focus showing on mouse click is fine for accessibility (it's more visible than focus-visible). Let me use :focus.

Now, let me write the final files.

Let me reconsider the HTML structure once more. The requirement says:
- `<main>` with `<h1>`
- `<form id="signup" novalidate>` with fields
- submit button "Create account"
- error elements `<p id="<field id>-error">` referenced by aria-describedby
- `<div id="success" role="status">`

Let me structure it cleanly.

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
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error">
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error">
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error">
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" tabindex="-1">Welcome, ...</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, I put a placeholder "Welcome, ..." in the success div. Let me leave it empty or with a default. Since JS sets it, let me leave it empty. But having role="status" with empty content is fine. Actually, let me put a default text that will be overwritten, or leave it empty. Let me leave it empty to avoid confusion. Actually, some linters might complain about empty live regions, but it's fine.

Hmm, actually, let me put a fallback. If JS is disabled... but the task uses JS. Let me leave it empty. Actually, let me reconsider — maybe I should set the text in JS only. Let me leave the div empty in HTML.

Wait, but there's a concern: an empty role="status" region. When content is added, it announces. That's fine.

Let me reconsider tabindex="-1" on success. This allows programmatic focus. Good for moving focus.

Let me reconsider whether to use aria-live="polite" AND role="alert". role="alert" implies aria-live="assertive". Having both role="alert" and aria-live="polite" is contradictory. Let me remove aria-live and just use role="alert". Or keep aria-live="polite" and remove role. Let me use role="alert" only (which sets assertive). Actually, let me use role="alert" for errors (assertive, good for immediate feedback) and role="status" for success (polite). Let me remove the redundant aria-live attributes.

Actually, let me reconsider. role="alert" is assertive. On submit, when errors appear, this will announce assertively. That's appropriate. Let me use role="alert" only.

Let me update: `<p id="name-error" class="error" role="alert"></p>`.

Now, let me reconsider the success div. role="status" is polite. When I set textContent and show it, it announces politely. Good. I'll keep role="status".

Let me also reconsider: should the success message be announced? role="status" is a live region that announces changes. When I change textContent, it announces. Good. But I also move focus to it, which further ensures awareness.

Let me finalize the JS.

```js
(function () {
  'use strict';

  var form = document.getElementById('signup');
  var success = document.getElementById('success');

  var order = ['name', 'email', 'password', 'confirm'];
  var EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function passwordError(value) {
    if (!value) return 'Please enter a password.';
    if (value.length < 8) return 'Password must be at least 8 characters.';
    if (!/\d/.test(value)) return 'Password must contain at least one digit.';
    return '';
  }

  function confirmError(value) {
    var password = document.getElementById('password').value;
    if (!value) return 'Please confirm your password.';
    if (value !== password) return 'Passwords do not match.';
    return '';
  }

  function messageFor(id, value) {
    switch (id) {
      case 'name':
        return value.trim() ? '' : 'Please enter your full name.';
      case 'email':
        if (!value.trim()) return 'Please enter your email address.';
        return EMAIL_RE.test(value) ? '' : 'Please enter a valid email address.';
      case 'password':
        return passwordError(value);
      case 'confirm':
        return confirmError(value);
      default:
        return '';
    }
  }

  function setFieldError(id, message) {
    var input = document.getElementById(id);
    var errorEl = document.getElementById(id + '-error');
    if (message) {
      input.setAttribute('aria-invalid', 'true');
      errorEl.textContent = message;
    } else {
      input.removeAttribute('aria-invalid');
      errorEl.textContent = '';
    }
  }

  function validate() {
    var firstInvalid = null;
    for (var i = 0; i < order.length; i++) {
      var id = order[i];
      var value = document.getElementById(id).value;
      var message = messageFor(id, value);
      setFieldError(id, message);
      if (message && !firstInvalid) {
        firstInvalid = id;
      }
    }
    return firstInvalid;
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();
    var firstInvalid = validate();
    if (firstInvalid) {
      document.getElementById(firstInvalid).focus();
      return;
    }
    var name = document.getElementById('name').value.trim();
    success.textContent = 'Welcome, ' + name + '!';
    success.classList.add('is-shown');
    form.hidden = true;
    success.focus();
  });
})();
```

This looks good. Let me double check the requirements once more:

1. ✓ main with h1, form id="signup" novalidate, fields with labels.
2. ✓ error elements with aria-describedby.
3. ✓ rules implemented.
4. ✓ on submit validate all, invalid gets aria-invalid and message, valid has none and empty, focus first invalid.
5. ✓ all valid: form hidden, success visible with text.
6. ✓ preventDefault, no reload.
7. ✓ accessibility: labels, contrast, focus visible, roles.

Let me reconsider requirement 4 more carefully: "a valid field has no `aria-invalid="true"` and an empty error element". My setFieldError removes aria-invalid and clears text when message is empty. ✓

"if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." My code returns after focusing. ✓ But wait, "nothing else happens" — I've already set aria-invalid and messages on all fields during validate(). Is that "something else"? No, that's the validation itself. The validation sets the error states, then focus moves. That's the expected behavior. "nothing else happens" means don't show success, don't do additional actions. ✓

Now, let me reconsider whether validate() should set errors even on fields that were previously valid. Yes, on each submit, all fields are re-validated. Valid ones get cleared. ✓

Let me reconsider the order of operations in validate(). I iterate in order, setting each field's error. The first invalid is tracked. After the loop, if firstInvalid, focus it. ✓

Now, one concern: when I focus the first invalid field, the browser moves focus. But some fields are password fields. Focusing them is fine. ✓

Let me reconsider the success focus. success.focus() moves focus to the success div. Since it has tabindex="-1", it can be focused programmatically. ✓ And role="status" announces the text. ✓

Now let me reconsider the CSS for .is-shown. I set `#success { display: none; }` and `.is-shown { display: block; }`. When the class is added, display becomes block. ✓

But wait, there might be a specificity issue. `#success { display: none }` vs `.is-shown { display: block }`. Both have same specificity (one ID vs one class). Actually #success has higher specificity (ID > class). So `#success { display: none }` would win over `.is-shown { display: block }`! That's a bug.

Let me fix this. Options:
- Use `#success.is-shown { display: block }` (ID + class, higher specificity).
- Or use `display: !important` (avoid).
- Or use a different approach.

Let me use `#success.is-shown { display: block; }`. That has specificity of one ID + one class, which beats `#success` (one ID). ✓

Let me update the CSS:
```css
#success {
  display: none;
  ...
}
#success.is-shown {
  display: block;
}
```

Good.

Alternatively, I could use the hidden attribute and toggle it. Let me reconsider. If I use form.hidden = true for the form and for success use a class. Let me keep the class approach with the corrected selector.

Actually, let me reconsider using the `hidden` attribute for success instead. I could do `success.hidden = false` to show. But initially, should success have the hidden attribute? If I add `hidden` attribute initially, then CSS display:none is redundant but consistent. When I set hidden = false, it shows. Let me use this approach to avoid specificity issues:

HTML: `<div id="success" role="status" tabindex="-1" hidden>...</div>`

Wait, but if it has hidden attribute initially, and I set textContent via JS... the hidden attribute means it's not rendered. Setting textContent still works. When I set hidden = false, it displays and announces. Hmm, but the initial hidden attribute means the placeholder text isn't shown. Good.

But actually, mixing hidden attribute with the "not visible before" requirement — the hidden attribute ensures not visible. Let me use the hidden attribute approach:

CSS: `#success { ... styling ... }` (no display:none, since hidden attribute handles

Time is up. Stop thinking and write the final answer now.