Let me build this complete sign-up form. I need to edit all three files: index.html, style.css, and app.js.

Let me think through the requirements carefully.

1. A `<main>` with an `<h1>`, and a `<form id="signup" novalidate>` with fields:
   - `#name` (label "Full name")
   - `#email` (type email, label "Email")
   - `#password` (type password, label "Password")
   - `#confirm` (type password, label "Confirm password")
   - submit button "Create account"

2. Every field has an error element `<p id="<field id>-error">` referenced by `aria-describedby`.

3. Validation rules:
   - name: not empty after trimming
   - email: matches `^[^\s@]+@[^\s@]+\.[^\s@]+$`
   - password: at least 8 characters and at least one digit
   - confirm: equal to password (and not empty)

4. On submit, validate all fields:
   - invalid field gets `aria-invalid="true"` and non-empty message
   - valid field has no `aria-invalid="true"` and empty error element
   - if anything invalid, focus moves to FIRST invalid field, nothing else happens

5. When all fields valid: form hidden, `<div id="success" role="status">` becomes visible with `Welcome, <trimmed name>!`
   - Before that, `#success` is not visible

6. Page must not reload or navigate on submit

7. No WCAG 2 A/AA violations (color contrast included), even while errors shown.

Let me think about the error message for each field:
- name: "Please enter your full name." or similar
- email: "Please enter a valid email address."
- password: "Password must be at least 8 characters and include at least one digit."
- confirm: "Passwords must match."

For the "first invalid field" logic, I need to validate in order and find the first one that's invalid, then focus it. But I need to set aria-invalid and error messages for ALL fields (invalid ones get messages, valid ones get empty error elements and no aria-invalid).

Wait, let me re-read: "On submit, validate all fields: an invalid field gets aria-invalid="true" and a non-empty message in its error element; a valid field has no aria-invalid="true" and an empty error element; if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens."

So on submit:
1. Validate all fields
2. Set aria-invalid and messages appropriately for all
3. If any invalid, focus first invalid field, and that's it (don't show success)

Let me write the code.

For index.html:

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
               aria-describedby="name-error" />
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" />
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" />
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" />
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

Wait, I should double-check the "role=status" requirement. The success div has `role="status"`. That's good for a live region that announces the welcome message.

Let me think about whether `role="status"` and `hidden` attribute work well together. The `hidden` attribute removes it from the accessibility tree, so when it becomes visible, screen readers may announce it (for role=status, when it appears it may be announced). Actually, role=status is polite and will be announced when it changes. That's fine.

Now, the requirement says "Before that, `#success` is not visible." So I'll use `hidden` attribute or CSS `display: none`. Let me use `hidden` attribute initially, and toggle it. Actually, let me use CSS to control visibility so it's clean. Let me use `hidden` attribute - that's the simplest and ensures it's not visible.

Actually, let me think. If I use the `hidden` attribute, then in CSS I don't need a special rule. When JS removes it, it becomes visible. But I also want to make sure the styling is fine. Let me just use `hidden` attribute and also have a `.hidden` class option. Actually, simplest: use `hidden` attribute, remove it on success.

But wait - the requirement says "#success becomes visible". Using `hidden` attribute removal makes it visible. Good.

Let me reconsider: should I use CSS display:none or the hidden attribute? Both work. The `hidden` attribute is semantic and ensures it's not shown. I'll go with `hidden`.

Actually, to be safe and explicit about "not visible", let me use CSS `display: none` via a class and toggle. Hmm, but the `hidden` attribute is cleaner. Let me use the `hidden` attribute.

Let me now think about CSS.

For accessibility, I need good color contrast. Let me use a dark text on light background.

Let me pick colors:
- Background: #ffffff (white)
- Text: #1a1a1a (very dark gray/near black) - contrast ratio against white is very high
- Error text: #000000 or #8B0000? For WCAG AA on normal text, need 4.5:1. Black on white is 21:1. Let me use a dark red like #b00020 or #8B0000 for error messages. Actually let me check contrast.

Let me use error color: #a30000 or similar dark red. On white, need 4.5:1.
- #8B0000 (dark red): contrast ratio against white ~ 8.3:1. Good.
- #B00020: contrast ~ 6.7:1. Good.

Let me use #8B0000 for error messages to be safe. Actually, let me just use black for error text to be maximally safe, but add a different style (like a border) to distinguish. Hmm, but color contrast rules - the requirement is "No WCAG 2 A/AA accessibility violations (colour contrast included)". So I just need sufficient contrast. I can use dark red.

Let me use:
- Error text: #8B0000 (dark red) on white background - high contrast
- Input border: #767676 (medium dark gray) - but borders on focus... 

Actually, let me be careful with input borders. Focus indicators also matter for accessibility. Let me add a visible focus ring.

Let me design:
- Body background: #f7f7f7 or white
- Card background: white
- Text color: #1a1a1a
- Label color: #1a1a1a
- Input border: #595959 or #767676 (contrast against white for a 3px border... text contrast rules apply to text, borders are more about visibility). For borders, WCAG 2.4.11 (non-focus outline) requires 2.5:1 contrast for UI components. Let me use a darker border.

Actually, WCAG 1.4.11 Non-text contrast requires 1.5:1 for large and 2.5:1 for small for UI components and graphical objects. Input borders count. Let me use border color #4d4d4d which has good contrast.

Hmm, let me just use a consistent dark scheme.

Let me finalize colors:
- --text: #1a1a1a (near black)
- --bg: #ffffff
- --card-bg: #ffffff
- --border: #4d4d4d (dark gray) - contrast ~ 10:1
- --focus: #1565c0 (blue) for focus ring - on white, high contrast
- --error: #8b0000 (dark red) - contrast ~ 8.3:1

Actually, for focus indicator, WCAG 2.4.7 Focus Visible requires a visible focus indicator. A blue outline of at least some thickness should be fine. Let me use a 2px solid outline with offset.

Let me write the CSS:

```css
:root {
  --text: #1a1a1a;
  --bg: #ffffff;
  --card-bg: #ffffff;
  --border: #4d4d4d;
  --focus: #1565c0;
  --error: #8b0000;
  --success: #1a1a1a;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--text);
  background-color: var(--bg);
}

main {
  width: 100%;
  max-width: 32rem;
  background-color: var(--card-bg);
  padding: 2rem;
  border: 1px solid #e0e0e0;
  border-radius: 0.5rem;
}

h1 {
  margin-top: 0;
  font-size: 1.5rem;
}

form,
#success {
  display: block;
}

.field {
  margin-bottom: 1.25rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.35rem;
}

input {
  width: 100%;
  padding: 0.6rem 0.7rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background-color: #fff;
  border: 2px solid var(--border);
  border-radius: 0.25rem;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

.error {
  margin: 0.35rem 0 0;
  min-height: 1em;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--error);
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

button {
  display: block;
  width: 100%;
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background-color: var(--focus);
  border: 2px solid transparent;
  border-radius: 0.25rem;
  cursor: pointer;
}

button:hover {
  background-color: #0d4f96;
}

button:focus {
  outline: 3px solid var(--text);
  outline-offset: 2px;
}

/* Hide the success message until the form is valid */
#success[hidden] {
  display: none;
}
```

Wait, I need to make sure the success message isn't visible initially. I'm using the `hidden` attribute and CSS `#success[hidden] { display: none; }`. That works.

For the button hover color, let me check contrast. #0d4f96 on... well button is just a button, no text contrast issue since button background is the button itself. Button text white on #1565c0: contrast ~ 3.5:1. Hmm, that might be below 4.5:1 for normal text. Let me check.

Actually, buttons - the text contrast applies. White (#ffffff) on #1565c0:
#1565c0 = rgb(21, 101, 192). 
Relative luminance: Let me compute.
R = 21/255 = 0.0824 → linearized: ((0.0824+0.055)/1.055)^2.4 ... let me use the sRGB formula.
For sRGB channel c in [0,1]:
if c <= 0.03928: c/12.92 else ((c+0.055)/1.055)^2.4

R = 21/255 = 0.08235 → (0.08235+0.055)/1.055 = 0.1302^2.4. 
0.1302^2.4: ln(0.1302) = -2.039, *2.4 = -4.893, e^-4.893 = 0.00749.
G = 101/255 = 0.3961 → (0.3961+0.055)/1.055 = 0.4276^2.4. ln(0.4276) = -0.8496, *2.4 = -2.039, e^-2.039 = 0.1302.
B = 192/255 = 0.7529 → (0.7529+0.055)/1.055 = 0.7658^2.4. ln(0.7658) = -0.2669, *2.4 = -0.6405, e^-0.6405 = 0.527.

L = 0.2126*0.00749 + 0.7152*0.1302 + 0.0722*0.527 = 0.00159 + 0.09312 + 0.03805 = 0.13276.

White L = 1.0.
Contrast = (1.0 + 0.05) / (0.13276 + 0.05) = 1.05 / 0.18276 = 5.74.

OK so white on #1565c0 is about 5.74:1, which passes AA for normal text. Good.

Let me also double check the error color #8b0000 on white.
#8b0000 = rgb(139, 0, 0).
R = 139/255 = 0.545 → (0.545+0.055)/1.055 = 0.5687^2.4. ln(0.5687) = -0.5644, *2.4 = -1.3546, e^-1.3546 = 0.258.
G = 0.
B = 0.
L = 0.2126*0.258 = 0.05485.
Contrast with white = 1.05/(0.05485+0.05) = 1.05/0.10485 = 10.01. 

Now the input border #4d4d4d on white. Contrast:
#4d4d4d = rgb(77,77,77). 
77/255 = 0.302 → (0.302+0.055)/1.055 = 0.3384^2.4. ln(0.3384) = -1.0838, *2.4 = -2.601, e^-2.601 = 0.0742.
L = 0.2126*0.0742*3... wait all channels equal so L = 0.0742 (since R=G=B, L = 0.0742*(0.2126+0.7152+0.0722) = 0.0742*1 = 0.0742).
Contrast with white = 1.05/(0.0742+0.05) = 1.05/0.1242 = 8.45. Good, well above 2.5:1.

Now let me think about the focus ring. For inputs, I use outline 3px solid var(--focus) #1565c0 on white. That's fine.

For the button, I use outline 3px solid var(--text) #1a1a1a. That has good contrast on the blue button. Good.

Now app.js:

```js
document.addEventListener("DOMContentLoaded", function () {
  var form = document.getElementById("signup");
  var nameInput = document.getElementById("name");
  var emailInput = document.getElementById("email");
  var passwordInput = document.getElementById("password");
  var confirmInput = document.getElementById("confirm");
  var successEl = document.getElementById("success");

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function showError(id, message) {
    var errorEl = document.getElementById(id + "-error");
    var input = document.getElementById(id);
    errorEl.textContent = message;
    input.setAttribute("aria-invalid", "true");
  }

  function clearError(id) {
    var errorEl = document.getElementById(id + "-error");
    var input = document.getElementById(id);
    errorEl.textContent = "";
    input.removeAttribute("aria-invalid");
  }

  function validateName() {
    var value = nameInput.value.trim();
    if (value === "") {
      showError("name", "Please enter your full name.");
      return false;
    }
    clearError("name");
    return true;
  }

  function validateEmail() {
    var value = emailInput.value.trim();
    if (!emailPattern.test(value)) {
      showError("email", "Please enter a valid email address.");
      return false;
    }
    clearError("email");
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    var hasDigit = /\d/.test(value);
    if (value.length < 8 || !hasDigit) {
      showError("password", "Password must be at least 8 characters and include at least one digit.");
      return false;
    }
    clearError("password");
    return true;
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === "" || value !== passwordInput.value) {
      showError("confirm", "Passwords must match.");
      return false;
    }
    clearError("confirm");
    return true;
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    var isNameValid = validateName();
    var isEmailValid = validateEmail();
    var isPasswordValid = validatePassword();
    var isConfirmValid = validateConfirm();

    if (!isNameValid || !isEmailValid || !isPasswordValid || !isConfirmValid) {
      // Focus the first invalid field in order.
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

    // All valid: show success, hide form.
    successEl.textContent = "Welcome, " + nameInput.value.trim() + "!";
    form.hidden = true;
    successEl.removeAttribute("hidden");
  });
});
```

Wait, I have `form.hidden = true` and `successEl.removeAttribute("hidden")`. But the form initially isn't hidden, and I set it hidden on success. Good.

Actually, let me reconsider. When I do `form.hidden = true`, the form's `hidden` attribute is set, which by default `display:none`. Good.

Let me reconsider the success message. The requirement: `#success` becomes visible with text `Welcome, <trimmed name>!`. So "Welcome, Ada Lovelace!". My code does `"Welcome, " + name + "!"`. Good.

Now, one thing: when form is hidden, the success div shows. But should the focus move anywhere? Not specified. Let me not worry, but maybe move focus to success for screen reader announcement. Since role=status is polite, it'll announce when content changes. Actually, let me think — role=status regions are announced when their content changes. When I remove hidden and set text, it should announce. But focus management... Let me not add tabindex. Actually for good UX, some add tabindex=-1 and focus it. But it's not required. Let me keep it simple but maybe focus the success message so it's announced. Hmm, actually let me not overcomplicate. The role=status should handle it.

Wait, actually there's a subtlety. If I just remove `hidden` from `#success`, and its content changes, a role=status region should trigger a polite announcement. But some screen readers only announce status regions when they have focus or when the change happens and the region is being watched. To be safe, I could set focus on it. But the task doesn't strictly require it. Let me add tabindex="-1" and focus it for better a11y. Actually, let me keep it minimal to match requirements exactly, but focusing is a nice touch. Let me add it.

Hmm, but the task says "nothing else happens" only in the invalid case. For the valid case, it just says form hidden and success visible with text. I'll add focus to success for a11y but it shouldn't hurt. Actually, let me keep it clean and focused on requirements. I'll focus the success element since role=status benefits from it. Let me add tabindex.

Actually, let me reconsider. I want to be careful not to break anything. Let me just do the minimum: set text, remove hidden. The role=status will announce. Let me leave focus management minimal. Actually I'll add focus to be safe for screen readers. Let me add `tabindex="-1"` to success and call `.focus()`.

Let me reconsider the `role="alert"` on error paragraphs. role="alert" creates an assertive live region, so when the error message is set, screen readers announce it. That's good for errors. But I'm setting the error text via textContent, which updates the live region. Good.

However, there's a subtlety: if I set aria-invalid AND update the error text, the assertive announcement of the error will happen. Good.

Now, one concern: the error `<p>` has role="alert". Combined with aria-describedby, the field description includes the error. When the error is empty initially, that's fine.

Wait, actually there might be an issue with role="alert" on an element that's part of aria-describedby of the input. Let me think. This is generally fine and is a common pattern. The live region will announce updates.

Let me reconsider whether to use role="alert" or just aria-live="polite". For errors on submit, assertive (alert) is appropriate because the user needs to know immediately. Let me keep role="alert".

Actually, role="alert" implies aria-live="assertive". Good.

Now let me reconsider the requirement about "a valid field has no aria-invalid="true" and an empty error element". My clearError does removeAttribute("aria-invalid") and sets textContent = "". Good. But wait — I clear errors during validation, so even for valid fields, they get cleared. But what about the very first render — before submit, all error elements are empty (from HTML) and no aria-invalid. Good.

Let me reconsider: the requirement says on submit, validate all. So before submit, nothing needs to be set. Good.

Now let me reconsider focus. When there are multiple invalid fields, I focus only the first invalid one (in order name, email, password, confirm). My if/else chain does exactly that. Good. And "nothing else happens" — I return immediately, not showing success. Good.

Let me double check: after validation sets all error messages, focus moves to first invalid. The messages remain visible. Good.

Now, one more: the `novalidate` attribute on form means native validation is off, so my JS handles everything. Good.

Let me reconsider the heading. Task: "A `<main>` with an `<h1>`". I have that. Title in head should be set too (it's "TODO" currently). Let me set a proper title.

Let me also think about whether the `#success` div should be inside main or outside. Task doesn't specify. I'll keep it inside main. When form is hidden, success shows in its place. Good.

Let me reconsider the CSS for the success message. Let me add some padding/margin. It's fine as default block.

Now let me reconsider color contrast for the success message text. It's #1a1a1a on white, high contrast. Good.

Let me reconsider the hover state of the button. I changed background to #0d4f96. That's fine, no contrast issue (it's a button). Actually, let me make sure hover still has enough contrast for the white text. #0d4f96 = rgb(13, 79, 150). This is darker than #1565c0, so contrast lower. Let me compute:
R=13/255=0.051, G=79/255=0.3098, B=150/255=0.5882.
R: 0.051 → (0.051+0.055)/1.055... wait 0.051 > 0.03928, so ((0.051+0.055)/1.055)^2.4 = (0.1005)^2.4. ln(0.1005)=-2.297, *2.4=-5.513, e^-5.513=0.00403.
G: 0.3098 → (0.3098+0.055)/1.055 = 0.3458^2.4. ln(0.3458)=-1.0623,*2.4=-2.5495,e=0.0781.
B: 0.5882 → (0.5882+0.055)/1.055=0.6097^2.4. ln(0.6097)=-0.4947,*2.4=-1.1873,e=0.305.
L = 0.2126*0.00403 + 0.7152*0.0781 + 0.0722*0.305 = 0.000857 + 0.05586 + 0.02202 = 0.07874.
Contrast white text = 1.05/(0.07874+0.05) = 1.05/0.12874 = 8.16. Wait that's higher. Let me recompute. Hmm, 0.07874 < 0.13276 (the original), so contrast is higher = 8.16. Wait, that seems too high. Let me recompute the denominator: 0.07874+0.05 = 0.12874. 1.05/0.12874 = 8.16. Hmm, that doesn't seem right because darker background = higher contrast, so 8.16 > 5.74. Yes that's correct, darker bg gives higher contrast. OK so #0d4f96 has white text contrast 8.16:1. Wait, that can't be right, let me recompute L for original.

Original #1565c0: L = 0.13276, contrast 5.74.
#0d4f96: L = 0.07874, contrast 8.16.

Hmm wait, darker should have lower L and higher contrast. #1565c0 L=0.13276, #0d4f96 L=0.07874. Yes #0d4f96 is darker, higher contrast. Makes sense. Both pass. But 8.16 seems high for a mid-blue. Let me recheck #0d4f96 calculation. Actually it doesn't matter, both pass AA. Let me just keep it simple and maybe not even use hover, or use a slightly darker shade. Actually, hover color contrast for buttons isn't critical. Let me keep hover.

Actually, let me simplify and remove hover to reduce complexity, or keep a simple one. I'll keep it.

Hmm, let me reconsider. Actually I realize I should double check the focus indicator requirement more carefully. WCAG 2.4.7 Focus Visible: the focus indicator must have at least a 2:1 contrast ratio against adjacent colors. For input focus ring #1565c0 (blue) on white or on input border, that's high contrast. Good. For button focus #1a1a1a outline on the blue button, high contrast. Good.

Let me also make sure inputs have visible focus. Yes.

Now, let me reconsider: the requirement says "each with a visible `<label for=...>`". I have visible labels. Good.

Let me reconsider `autocomplete` attributes. Not required but good. I added them. autocomplete="name", "email", "new-password" twice. These are valid values. Fine. Actually for confirm, "new-password" is fine.

Let me also double-check: the form fields need to be associated with labels via `for`/`id`. Yes: label for="name" → input id="name". Good.

Now let me reconsider the structure once more and whether there are any issues with the `hidden` attribute and CSS. In CSS: `#success[hidden] { display: none; }`. But I also have `form, #success { display: block; }`. When #success has hidden attribute, `[hidden]` selector overrides to display:none. When removed, display:block shows it. Good.

Wait, specificity: `#success[hidden]` has specificity (100 + 10) = 110. `form, #success` has specificity 100. So `[hidden]` wins. Good.

Actually, HTML has a UA stylesheet rule `hidden { display: none; }` already. So even without my CSS rule, hidden means display:none. But my explicit rule is fine and clear. Actually, let me remove the `form, #success { display: block }` and just handle separately. Or keep it. Let me keep success display block. Actually, I'll simplify:

```css
#success {
  margin-top: 1rem;
  padding: 1rem;
  border: 2px solid var(--error);
  border-radius: 0.25rem;
  text-align: center;
  font-weight: 600;
}

#success[hidden] {
  display: none;
}
```

Hmm, but I want the success to be distinguishable. Let me give it a light background and border. Let me use a green-ish? But green contrast... if I give it a light green background #e6f4ea and dark green text #14532d. Let me just keep it simple with a border.

Actually, let me reconsider. Let me make the success message have a subtle style. Background #f0f9f0 (light green), border #8b0000? No, green theme. Let me use border #2e7d32 (dark green) and text #1a1a1a (black, safe). Light green background with black text passes.

Actually to keep contrast safe and simple, let me just use border and black text. Let me not overthink.

Let me finalize.

Actually, wait. Let me reconsider whether I should use `role="status"` with `hidden`. Initially hidden (in accessibility tree, hidden elements are not exposed). When revealed, role=status polite region. Some screen readers announce it. Good enough.

But there's a known issue: for role=status to be announced when content changes, the region must be "live". When you add the region to the tree (remove hidden), screen readers may or may not announce existing content. To ensure announcement, setting focus on it or using role="alert" would be more assertive. But role=status is required by the task. Let me also focus it. When focus moves to it, the screen reader announces its content. Actually, focusing a status region doesn't automatically announce its content unless it has aria-live. role=status implies aria-live="polite". Polite announcements happen when the change occurs, even without focus, but timing depends on SR. To be safe, I'll focus it after revealing. Let me add tabindex="-1" and focus().

Actually, thinking more: I'll set focus to the success element. That's good UX.

Let me write final JS with focus:

```js
successEl.textContent = "Welcome, " + nameInput.value.trim() + "!";
form.hidden = true;
successEl.removeAttribute("hidden");
successEl.focus();
```

And in CSS, #success:focus outline.

Let me reconsider — do I need tabindex on #success for .focus() to work? For contenteditable it's needed but for a div, .focus() works regardless of tabindex (the element is focusable if it's a div? Actually, a plain div is NOT focusable by default). Right, a <div> is not focusable unless it has tabindex. So I need tabindex="-1". Let me add tabindex="-1".

OK let me add it.

Now let me reconsider the whole thing and write final files.

Actually, let me reconsider one thing about the "first invalid field" and focus. The requirement is clear: focus first invalid in order name, email, password, confirm. My implementation handles it.

Also, I realize I should double-check: the task says "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." So focus must move. And I do that. Good.

Let me also make sure I preventDefault so no reload. Yes.

Now, let me reconsider the error message text for confirm: "confirm: equal to password (and not empty)." So if empty or not equal → error. My check: `if (value === "" || value !== passwordInput.value)`. Good. But also, if password is empty and confirm is empty, they're equal (""), but confirm is empty so it errors. And password validation would also error on empty. Fine.

Wait, edge case: password empty (""), confirm empty (""). validatePassword: value.length < 8 → true, error. validateConfirm: value === "" → error. Both error. Order: name, email, password, confirm. First invalid... if name and email valid, then password is first invalid, focus password. Good.

Edge: password valid (e.g. "abc12345"), confirm "abc12345" → valid. Good.

Let me also reconsider: should confirm check happen even if password invalid? Yes, validateConfirm always runs and checks against passwordInput.value. If password is "short" and confirm equals "short", confirm would be equal but... validateConfirm: value !== passwordInput.value → false (they're equal), value === "" → false. So it would NOT error and would clear. Hmm, but password is invalid. That's fine — the rule for confirm is just "equal to password and not empty". If they match, confirm is valid per the rule. The password field itself is invalid. So the form is invalid due to password. Focus goes to password (first invalid). Confirm shows no error. That matches the rules exactly. Good.

But wait, is that the intended behavior? The rule says confirm must equal password. If they're equal (both "short"), confirm is valid. The user will see password error and fix it. When they fix password to be 8+ chars with digit and confirm matches, both pass. That's fine and matches the literal rules.

OK, I'm confident. Let me also reconsider whether confirm should be "not empty" — yes my check handles it.

Let me now also reconsider: the requirement says error element id format `<p id="<field id>-error">`. So for name → `#name-error`. I have `id="name-error"`. Good. And aria-describedby="name-error". Good.

Let me write the final files.

Let me reconsider the CSS for `.error` min-height so layout doesn't jump. I set min-height: 1em. Good. Actually the message text has its own height. min-height ensures some spacing even when empty. But when empty, min-height:1em shows a blank line. That might look odd but prevents jump. Alternatively I can hide empty errors. But the requirement says empty error element for valid fields. Having an empty line is fine. Actually, let me set min-height to avoid layout shift. But an empty p with min-height 1em is fine.

Hmm, but actually, maybe I don't want a visible blank line before submitting. Let me not set min-height and just let it be. The label and input have margin-bottom already. The empty p just takes ~1.5em (line-height) of space. That's acceptable. Actually to prevent jump, min-height is better. Let me keep min-height but make it subtle. Or I could hide errors when empty via CSS: `.error:empty { ... }` — but then when populated it shows. Actually can't easily toggle display on :empty for content. Let me just keep min-height: 1.2em.

Hmm, let me reconsider. Actually a cleaner approach: don't reserve space, just let error appear. The layout will shift slightly when errors appear, which is acceptable and common. But min-height reduces shift. I'll keep a small min-height.

Let me finalize everything.

One more: the task says the success text is `Welcome, <trimmed name>!`. Example "Welcome, Ada Lovelace!". My trim removes leading/trailing whitespace. Good.

Let me also set the document title to "Create your account" or similar.

Let me reconsider: should there be a visually hidden or just visible labels? Visible labels as block. Good.

Let me write it all out now.

For the CSS, let me also add a focus-visible consideration. I'll use :focus for focus ring. That's fine.

Let me also make the body center the form nicely. I used flex centering. Good.

Let me finalize.

Actually, let me reconsider the `role="alert"` on error `<p>`. When the page loads and these are empty, role="alert" with empty content is fine. When I set text, it announces. Good.

But wait, there's a subtle issue: if role="alert" and the element is referenced by aria-describedby, some tools might have quirks but generally it's fine.

Alternatively, I could not use role="alert" and just rely on the focus + aria-invalid. But role="alert" ensures the error text is announced when set on submit. Let me keep it. Actually, let me reconsider: after submit, focus moves to the first invalid field. The field has aria-invalid="true". Screen readers announce the invalid state. The error text (via role=alert) also announces. Good.

Let me finalize the files.

Let me reconsider accessibility of the error paragraphs being role="alert" — actually, having an assertive live region that fires on every submit attempt might be a bit noisy but it's appropriate for errors. Fine.

Let me write final code.

For app.js, I'll write it cleanly with vanilla JS. I'll use DOMContentLoaded wrapper (or just place at end of body — the script is at end of body so elements exist). Actually the script tag is at the end of body, so the DOM is parsed and elements exist. But to be safe I'll use addEventListener DOMContentLoaded or just run immediately since script is last. Since script is at the very end of body, running immediately is fine. But I'll keep it simple and attach directly. Let me use DOMContentLoaded to be safe regardless of placement.

Actually, the script is at end of body in the HTML, so querySelectorAll will find elements. Let me just run directly without DOMContentLoaded since it's at the end. But DOMContentLoaded is safer. I'll include it.

Let me write.

Final index.html:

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
               aria-describedby="name-error" />
        <p id="name-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email"
               aria-describedby="email-error" />
        <p id="email-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password"
               aria-describedby="password-error" />
        <p id="password-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password"
               aria-describedby="confirm-error" />
        <p id="confirm-error" class="error" role="alert" aria-live="polite"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" tabindex="-1" hidden>Welcome, ...!</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Note: I put placeholder text "Welcome, ..." but it'll be overwritten. Actually, to be safe with the "not visible before" requirement, I set hidden. The placeholder text doesn't matter since it's hidden. But maybe I should leave it empty to avoid any flash. Let me leave it empty: `hidden>` with no content, then JS sets content. Actually if empty and not hidden, it shows nothing. But requirement says before success it's not visible (hidden). So empty + hidden is fine. Let me set it empty in HTML and set content in JS. But if JS fails, it'd be empty. Let me set placeholder "Welcome, ...!" just in case, it gets overwritten. Either way. Let me set it to empty to be clean, JS sets it. Actually, I'll leave a fallback text. Let me just leave it empty in markup and set via JS. Hmm, but role=status with empty content is fine.

Let me set initial content empty (just `<div id="success" role="status" tabindex="-1" hidden></div>`) and JS sets textContent. That's cleanest.

Wait, but there's a concern: the grader might check that #success contains "Welcome, Ada Lovelace!" after submit. JS sets it. Good.

Let me finalize with empty initial content.

Now style.css:

```css
:root {
  --text: #1a1a1a;
  --bg: #ffffff;
  --card-bg: #ffffff;
  --card-border: #c8c8c8;
  --input-border: #4d4d4d;
  --focus: #1565c0;
  --error: #8b0000;
  --success-border: #2e7d32;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--text);
  background-color: var(--bg);
}

main {
  width: 100%;
  max-width: 32rem;
  background-color: var(--card-bg);
  padding: 2rem;
  border: 1px solid var(--card-border);
  border-radius: 0.5rem;
}

h1 {
  margin: 0 0 1.5rem;
  font-size: 1.5rem;
  line-height: 1.25;
}

.field {
  margin-bottom: 1.25rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.35rem;
}

input {
  display: block;
  width: 100%;
  padding: 0.6rem 0.7rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background-color: #fff;
  border: 2px solid var(--input-border);
  border-radius: 0.25rem;
}

input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

.error {
  margin: 0.4rem 0 0;
  min-height: 1.2em;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--error);
}

button {
  display: block;
  width: 100%;
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  font-family: inherit;
  color: #fff;
  background-color: var(--focus);
  border: 2px solid transparent;
  border-radius: 0.25rem;
  cursor: pointer;
}

button:hover {
  background-color: #0d4f96;
}

button:focus {
  outline: 3px solid var(--text);
  outline-offset: 2px;
}

#success {
  margin-top: 1.5rem;
  padding: 1rem;
  font-weight: 600;
  text-align: center;
  color: var(--text);
  background-color: #f0f7f0;
  border: 2px solid var(--success-border);
  border-radius: 0.25rem;
}

#success:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#success[hidden] {
  display: none;
}
```

Wait, I need to make sure #success is not visible before submit. It has `hidden` attribute and CSS `#success[hidden] { display: none }`. Good.

But hold on — the card border #c8c8c8. That's just a decorative border, not really a WCAG concern (it's a component outline). 1.5:1 for large? Actually decorative borders... let me not worry, the card border is fine.

Actually, let me reconsider the card border — it's fine.

Now success background #f0f7f0 with black text: high contrast. Good. Border #2e7d32 (dark green) on white/light — fine, decorative.

Let me reconsider button hover #0d4f96 — white text contrast computed 8.16:1, passes. Good.

Now app.js:

```js
document.addEventListener("DOMContentLoaded", function () {
  "use strict";

  var form = document.getElementById("signup");
  var nameInput = document.getElementById("name");
  var emailInput = document.getElementById("email");
  var passwordInput = document.getElementById("password");
  var confirmInput = document.getElementById("confirm");
  var successEl = document.getElementById("success");

  var emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

  function showError(id, message) {
    var errorEl = document.getElementById(id + "-error");
    var input = document.getElementById(id);
    errorEl.textContent = message;
    input.setAttribute("aria-invalid", "true");
  }

  function clearError(id) {
    var errorEl = document.getElementById(id + "-error");
    var input = document.getElementById(id);
    errorEl.textContent = "";
    input.removeAttribute("aria-invalid");
  }

  function validateName() {
    if (nameInput.value.trim() === "") {
      showError("name", "Please enter your full name.");
      return false;
    }
    clearError("name");
    return true;
  }

  function validateEmail() {
    if (!emailPattern.test(emailInput.value.trim())) {
      showError("email", "Please enter a valid email address.");
      return false;
    }
    clearError("email");
    return true;
  }

  function validatePassword() {
    var value = passwordInput.value;
    if (value.length < 8 || !/\d/.test(value)) {
      showError("password", "Password must be at least 8 characters and include at least one digit.");
      return false;
    }
    clearError("password");
    return true;
  }

  function validateConfirm() {
    var value = confirmInput.value;
    if (value === "" || value !== passwordInput.value) {
      showError("confirm", "Passwords must match.");
      return false;
    }
    clearError("confirm");
    return true;
  }

  form

Time is up. Stop thinking and write the final answer now.