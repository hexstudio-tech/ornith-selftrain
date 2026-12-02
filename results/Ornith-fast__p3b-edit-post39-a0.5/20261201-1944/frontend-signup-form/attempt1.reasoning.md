Let me build a complete accessible sign-up form. I need to edit all three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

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
   - if anything invalid, focus moves to FIRST invalid field (in order above)

5. When all valid: form hidden, `<div id="success" role="status">` becomes visible with "Welcome, <trimmed name>!"

6. Page must not reload on submit.

7. No WCAG 2 A/AA violations (colour contrast included), while errors shown.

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
        <input type="text" id="name" name="name" autocomplete="name" aria-describedby="name-error">
        <p id="name-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error">
        <p id="email-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error">
        <p id="password-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status" hidden>Welcome, ...</div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the success div needs to be hidden before and visible after. I'll use CSS to control visibility. Let me use `hidden` attribute or a CSS class. The requirement says "Before that, `#success` is not visible." I'll make it hidden by default via CSS (`display: none`) and then remove that when shown. Actually, let me use the `hidden` attribute initially, and toggle it. But the requirement says the form is hidden and success becomes visible. Let me handle the visibility in CSS.

Let me think about the visibility approach. I'll set `#success { display: none; }` in CSS and then in app.js add a class or change style to show it. Actually simpler: use `hidden` attribute. But then when I want to show, I remove it. Let me just use CSS display control.

Let me use a class-based approach. Actually, let me keep it simple with the `hidden` attribute.

Actually, the requirement is specific: `<div id="success" role="status">` becomes visible. Let me use CSS to hide it initially and show it after. I'll use `display: none` in CSS and toggle via a class `is-hidden` or just set display.

Let me structure it so the CSS has:
```css
#success {
  display: none;
}
#success.is-visible {
  display: block;
}
```

And in JS, add class `is-visible` and remove from form.

For the form, hide with `display: none` too.

Let me think about accessibility:
- `role="alert"` on error messages is good for screen readers when the message appears.
- `aria-describedby` linking to error elements.
- `aria-invalid` toggled on invalid fields.
- Focus management to first invalid field.

For colour contrast, I need to make sure:
- Text colours have sufficient contrast (4.5:1 for normal text).
- Error messages are accessible. Using `role="alert"` and a colour that has good contrast.
- Focus indicators must be visible.

Let me pick colours carefully. I'll use a dark text on light background for good contrast.

Let me design:
- Background: #f4f6f8 (light grey)
- Card: #ffffff
- Text: #1a1a1a (very dark, high contrast)
- Primary text: #1a1a1a
- Labels: #1a1a1a
- Input border: #666666 (need contrast against white - #666666 on white is about 5.7:1, OK)
- Error colour: #b00020 (dark red, good contrast on white) or use #a00018. Let me check #b00020 on white: it's a dark red. Contrast ratio around 5.9:1. Good for text.
- Actually let me use a darker error to be safe: #8b0000 or #a00018.

Let me use error colour #a00018 which has good contrast.

Actually, for accessibility beyond colour, I should not rely only on colour for errors. Using `role="alert"` and text messages handles that.

Let me make sure the focus outline is visible. I'll add `:focus-visible` outline.

Let me now write the CSS.

```css
:root {
  --bg: #f4f6f8;
  --card-bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #666666;
  --error: #a00018;
  --focus: #0056d6;
  --success: #0a5c23;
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
  line-height: 1.5;
}

main {
  max-width: 28rem;
  margin: 0 auto;
  background: var(--card-bg);
  padding: 2rem;
  border-radius: 0.5rem;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
}

h1 {
  margin-top: 0;
  font-size: 1.5rem;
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
  font: inherit;
  color: var(--text);
  background: #fff;
  padding: 0.6rem 0.75rem;
  border: 2px solid var(--border);
  border-radius: 0.375rem;
}

input:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

button {
  font: inherit;
  font-weight: 600;
  color: #fff;
  background: var(--focus);
  padding: 0.75rem 1rem;
  border: 2px solid transparent;
  border-radius: 0.375rem;
  cursor: pointer;
}

button:focus-visible {
  outline: 3px solid var(--text);
  outline-offset: 2px;
}

button:hover {
  background: #0043a8;
}

.error {
  margin: 0;
  color: var(--error);
  min-height: 1.25em;
  font-size: 0.95rem;
}

.error:empty {
  min-height: 0;
  margin: 0;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

#success {
  margin-top: 1.25rem;
  padding: 1rem;
  background: #e7f3ec;
  color: var(--success);
  border: 2px solid var(--success);
  border-radius: 0.375rem;
  font-weight: 600;
  display: none;
}

#success.is-visible {
  display: block;
}

form.is-hidden {
  display: none;
}
```

Wait, there's an issue with `.error:empty { min-height: 0; }`. When empty, the min-height should be 0 so it doesn't take space. But actually keeping a consistent min-height helps avoid layout shift. However, the requirement says valid field has empty error element. Having min-height:0 when empty is fine. Actually, let me reconsider - if I keep min-height always, then when valid there's empty space. That's fine too but let me set it to 0 when empty to avoid confusion. Actually, let me keep the min-height so the layout is stable and there's room for the error. Hmm, but when empty it would show blank space. Let me just remove min-height on empty. That's cleaner.

Now the JS.

```js
(function () {
  "use strict";

  var form = document.getElementById("signup");
  var success = document.getElementById("success");

  var fields = [
    {
      id: "name",
      validate: function (value) {
        if (value.trim() === "") {
          return "Please enter your full name.";
        }
        return "";
      }
    },
    {
      id: "email",
      validate: function (value) {
        var emailRe = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
        if (!emailRe.test(value)) {
          return "Please enter a valid email address.";
        }
        return "";
      }
    },
    {
      id: "password",
      validate: function (value) {
        if (value.length < 8 || !/\d/.test(value)) {
          return "Password must be at least 8 characters and include a digit.";
        }
        return "";
      }
    },
    {
      id: "confirm",
      validate: function (value, formEl) {
        var password = formEl.querySelector("#password").value;
        if (value === "" || value !== password) {
          return "Passwords must match.";
        }
        return "";
      }
    }
  ];

  function setError(field, message) {
    var input = document.getElementById(field.id);
    var errorEl = document.getElementById(field.id + "-error");
    if (message) {
      input.setAttribute("aria-invalid", "true");
      errorEl.textContent = message;
    } else {
      input.removeAttribute("aria-invalid");
      errorEl.textContent = "";
    }
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();

    var firstInvalid = null;

    fields.forEach(function (field) {
      var input = document.getElementById(field.id);
      var message = field.validate(input.value, form);
      setError(field, message);
      if (message && !firstInvalid) {
        firstInvalid = input;
      }
    });

    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    // All valid
    var name = document.getElementById("name").value.trim();
    form.classList.add("is-hidden");
    success.textContent = "Welcome, " + name + "!";
    success.classList.add("is-visible");
  });
})();
```

Wait, there's a subtle issue. The requirement says "a valid field has no `aria-invalid="true"` and an empty error element". My setError handles that. Good.

Also, the confirm validation needs the password value. I pass `form` as second argument. Good.

Let me double check the focus. The requirement says focus moves to the FIRST invalid field in the order above (name, email, password, confirm). My fields array is in that order, and I track firstInvalid. Good.

Now, one thing: when the form is submitted and there are errors, should I clear the success message? The success div starts hidden, so it's fine. But if the user fixes and resubmits, the form is already hidden. That's fine per requirements.

Let me reconsider the visibility of success. Initially `#success` has `display: none`. After validation passes, I add `is-visible` class which sets `display: block`. Good. And form gets `is-hidden` with `display: none`. Good.

Now let me reconsider accessibility concerns:
1. Colour contrast:
   - Text #1a1a1a on white: very high contrast. Good.
   - Error #a00018 on white: Let me compute. #a00018 = rgb(160, 0, 24). Relative luminance... Let me approximate. Actually, this is a fairly dark red. The contrast ratio against white (#ffffff) should be well above 4.5. Let me verify roughly.
     - R=160/255=0.627, G=0, B=24/255=0.094.
     - Linearize: 
       - R: ((0.627+0.055)/1.055)^2.4 = (0.684/1.055)^2.4 = (0.6483)^2.4. ln(0.6483)=-0.4335, *2.4=-1.040, e^-1.040=0.3535.
       - G: 0.
       - B: ((0.094+0.055)/1.055)^2.4 = (0.141/1.055)^2.4 = (0.1337)^2.4. ln(0.1337)=-2.012, *2.4=-4.829, e^-4.829=0.008.
     - L = 0.2126*0.3535 + 0.7152*0 + 0.0722*0.008 = 0.0751 + 0 + 0.000578 = 0.0757.
     - Contrast with white (L=1.0): (1.0+0.05)/(0.0757+0.05) = 1.05/0.1257 = 8.35. 
     - So 8.35:1 contrast. Excellent.
   - Button text white on #0056d6: Let me check #0056d6 = rgb(0, 86, 214).
     - R=0, G=86/255=0.337, B=214/255=0.839.
     - R: 0.
     - G: ((0.337+0.055)/1.055)^2.4 = (0.392/1.055)^2.4 = (0.3716)^2.4. ln(0.3716)=-0.990, *2.4=-2.376, e^-2.376=0.0929.
     - B: ((0.839+0.055)/1.055)^2.4 = (0.894/1.055)^2.4 = (0.8474)^2.4. ln(0.8474)=-0.1655, *2.4=-0.397, e^-0.397=0.6726.
     - L = 0.2126*0 + 0.7152*0.0929 + 0.0722*0.6726 = 0 + 0.06644 + 0.04856 = 0.115.
     - Contrast with white: (1.05)/(0.115+0.05) = 1.05/0.165 = 6.36. Good, above 4.5.
   - Success text #0a5c23 on #e7f3ec background: Let me check. #0a5c23 = rgb(10, 92, 35).
     - This is dark green. On light green #e7f3ec.
     - Let me compute luminance of #0a5c23: R=10/255=0.039, G=92/255=0.361, B=35/255=0.137.
       - R: 0.
       - G: ((0.361+0.055)/1.055)^2.4 = (0.416/1.055)^2.4 = (0.3943)^2.4. ln(0.3943)=-0.9307, *2.4=-2.234, e^-2.234=0.1072.
       - B: ((0.137+0.055)/1.055)^2.4 = (0.192/1.055)^2.4 = (0.182)^2.4. ln(0.182)=-1.704, *2.4=-4.09, e^-4.09=0.0167.
       - L = 0 + 0.7152*0.1072 + 0.0722*0.0167 = 0.07667 + 0.001206 = 0.0779.
     - #e7f3ec = rgb(231, 243, 236). R=231/255=0.906, G=243/255=0.953, B=236/255=0.925.
       - R: ((0.906+0.055)/1.055)^2.4 = (0.961/1.055)^2.4 = (0.9109)^2.4. ln(0.9109)=-0.0933, *2.4=-0.224, e^-0.224=0.799.
       - G: ((0.953+0.055)/1.055)^2.4 = (1.008/1.055)^2.4 = (0.9554)^2.4. ln(0.9554)=-0.0456, *2.4=-0.1095, e^-0.1095=0.896.
       - B: ((0.925+0.055)/1.055)^2.4 = (0.98/1.055)^2.4 = (0.929)^2.4. ln(0.929)=-0.0737, *2.4=-0.177, e^-0.177=0.838.
       - L = 0.2126*0.799 + 0.7152*0.896 + 0.0722*0.838 = 0.1699 + 0.6408 + 0.0605 = 0.871.
     - Contrast: (0.871+0.05)/(0.0779+0.05) = 0.921/0.1279 = 7.2. Good.
   - Muted text #4a4a4a on white: 
     - #4a4a4a = rgb(74,74,74). 74/255=0.29.
     - ((0.29+0.055)/1.055)^2.4 = (0.345/1.055)^2.4 = (0.327)^2.4. ln(0.327)=-1.117, *2.4=-2.68, e^-2.68=0.0686.
     - L = 0.0686 (all channels equal).
     - Contrast: (1.05)/(0.0686+0.05) = 1.05/0.1186 = 8.85. Good.
   - Input border #666666: borders aren't text, but the placeholder... I don't have placeholders. The border colour #666666 on white has contrast ~5.7:1, which is fine for UI components (3:1 for UI components/graphics). Good.

2. Focus indicators: I have `:focus-visible` outlines that are high contrast. Good.

3. The error uses `role="alert"` which announces to screen readers. Good.

4. Labels are associated with inputs via `for`/`id`. Good.

5. `aria-describedby` links input to error. Good.

6. `aria-invalid` toggled. Good.

One thing about the error message element being empty initially - I have `role="alert"`. An empty alert region is fine. When it gets content, AT announces it. Good.

Let me reconsider: should the error messages have `role="alert"`? The requirement says `<p id="<field id>-error">`. It doesn't say I can't add attributes. Adding `role="alert"` is an enhancement and doesn't violate. But wait - `role="alert"` on a `<p>` is valid (alert is a valid role for text containers). Actually, the ARIA spec says role="alert" should be used on elements. It's applied to live regions. It's fine.

Actually, let me reconsider whether to use `role="alert"`. Some validators might complain about semantic roles on certain elements, but `<p>` with `role="alert"` is acceptable. It creates an assertive live region. This is the recommended pattern for form validation errors. I'll keep it.

Hmm, but actually there's a consideration: if a screen reader user has the error text in the DOM (empty) and then it fills, `role="alert"` announces it. Good.

Let me also think about the initial state - the success div should be hidden. I use `display: none` via CSS. Good. The requirement says "Before that, `#success` is not visible." Using `display:none` means it's not visible. Good.

Now let me also double-check: the form uses `novalidate` so the browser doesn't do its own validation which would conflict. Good.

Let me also handle the case where focus should move. I call `firstInvalid.focus()`. Good.

Let me reconsider the order of validation and focus. The requirement: "if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens." My code sets errors on all fields, then focuses firstInvalid. That's fine - setting error messages is expected ("validate all fields"). "nothing else happens" means don't show success or submit. Good.

Now, one more consideration: should I clear the error fields' aria-invalid on re-validation? Yes, my setError does that based on validity. Good.

Let me also make sure the success message uses trimmed name. `document.getElementById("name").value.trim()`. Good.

Let me reconsider the CSS for the error min-height. When error is empty, I set min-height: 0 and margin 0. When it has content, min-height 1.25em. This prevents layout shift. Good.

Actually, wait. Let me reconsider. If I set `.error:empty { min-height: 0; }`, but the `.error` has `min-height: 1.25em` by default. When empty, min-height becomes 0. That's fine.

Let me also think about whether the button needs `type="submit"`. Yes, I have it. Default button type is submit anyway, but explicit is better.

Let me reconsider the overall structure once more and finalize.

Actually, I realize I should double check: the requirement says each field has a visible `<label for=...>`. I have labels. Good. And the labels are "Full name", "Email", "Password", "Confirm password". Good.

Let me also make sure the h1 is present. Yes.

Let me also add a visually hidden skip? No, not required.

Let me reconsider: The requirement says "The page must not reload or navigate on submit." `event.preventDefault()` handles that. Good.

Now let me also think about whether I should validate on input for better UX. The requirement only requires validation on submit. I'll keep it simple and only validate on submit. Actually, adding live validation could be nice but might introduce complexity and potential issues. Let me stick to submit-only as required.

Wait, but there's a subtlety. If I only validate on submit, the first submit shows all errors. That matches requirement 4. Good.

Let me finalize the files.

Actually, let me reconsider the focus-visible for the error input border. When aria-invalid is true, I change border to error colour. This provides a non-colour-independent... well it's still colour. But combined with role="alert" and text message, it's fine. The message itself is the primary indicator.

Let me also make sure that when a field is invalid, there's a clear visual. The red border + red text message. Good.

Let me reconsider one accessibility point: WCAG 1.4.1 Use of Colour - errors should not be indicated by colour alone. My error messages include text, so it's fine. The border colour change is supplementary. Good.

WCAG 3.3.1 Error Identification - error messages identify in text which field. My messages say "Please enter your full name", "Please enter a valid email address", etc. These identify the field. Good.

WCAG 3.3.2 Labels or Instructions - labels present. Good.

WCAG 2.4.7 Focus Visible - focus outlines present. Good.

WCAG 1.3.1 Info and Relationships - labels associated, aria-describedby. Good.

WCAG 4.1.2 Name, Role, Value - inputs have names (labels), role (textbox), buttons have names. Good.

Let me also add `autocomplete` attributes for good measure (name, email, new-password). These are helpful and don't hurt.

Now, let me reconsider the success div. The requirement says `<div id="success" role="status">`. role="status" is a polite live region. When content changes, AT may announce it (polite). That's fine for a success message. Some might prefer role="status" vs role="alert". The requirement explicitly says role="status", so I'll use that. Good.

But wait - with role="status" (polite), the message might not announce until the user pauses. That's acceptable. The requirement mandates role="status" so I'll follow it.

Let me write the final files.

Let me reconsider the title. The TODO title should be replaced. I'll use "Create your account".

Let me also reconsider: should the success message be set in HTML or JS? The requirement says it becomes visible with text "Welcome, <trimmed name>!". Since the name is dynamic, I set it in JS. Good. I'll leave the div empty in HTML and set textContent in JS. Actually, I could put placeholder but better to set in JS. Let me leave it empty.

Hmm, but if JavaScript fails to load, the success won't show. That's fine - it's progressive enhancement. The form works without JS? Actually no, without JS the form would submit and reload. But the requirement is about JS validation. Let me not worry about no-JS fallback beyond the form's default. Actually, with `novalidate`, the form would do basic email validation server-side... but there's no server. The requirement is client-side validation with JS. I'll assume JS is present.

Let me finalize.

Actually, let me reconsider the `.error:empty` rule. There might be an issue: when the form is first loaded, errors are empty, so min-height 0. When user submits and errors show, min-height 1.25em. When valid, empty again, min-height 0. This is fine.

But actually, I want to make sure that having `min-height: 1.25em` on non-empty errors doesn't cause issues. It's fine.

Let me write everything out now.

One more: I should ensure the input text colour has good contrast. Input text #1a1a1a on white #fff. Great contrast. Good. Placeholder - I have none. Good.

Let me also double-check the button hover state contrast. Hover bg #0043a8 = rgb(0, 67, 168). White text. 
- G=67/255=0.263, B=168/255=0.659.
- G: ((0.263+0.055)/1.055)^2.4 = (0.318/1.055)^2.4 = (0.3014)^2.4. ln(0.3014)=-1.20, *2.4=-2.88, e^-2.88=0.0561.
- B: ((0.659+0.055)/1.055)^2.4 = (0.714/1.055)^2.4 = (0.6768)^2.4. ln(0.6768)=-0.3905, *2.4=-0.937, e^-0.937=0.392.
- L = 0.7152*0.0561 + 0.0722*0.392 = 0.04012 + 0.0283 = 0.0684.
- Contrast with white: 1.05/(0.0684+0.05) = 1.05/0.1184 = 8.87. Good.

Now let me also verify the default button #0056d6 contrast again - I computed 6.36. Good.

Alright, let me also make sure the focus outline on the button (dark #1a1a1a outline) is visible against the blue. Yes, dark outline on blue is visible. Good.

And input focus outline #0056d6 (blue) on white input - visible. Good.

Let me write the final versions.

Actually, I want to reconsider whether to use `role="alert"` on the error paragraphs. There's a potential WCAG concern: some automated checkers (like axe) might flag `role="alert"` if... no, it's fine. Actually axe recommends using role="alert" or aria-live for error messages. It's good practice.

But hold on — there's a subtle issue. If I use `role="alert"` and the element starts empty, that's fine. When it gets text, AT announces. Good.

However, I realize that having `role="alert"` combined with the fact that these are the error messages referenced by aria-describedby is the standard pattern. Good.

Let me finalize.

Let me reconsider: should error messages be inside the field div but after input? Yes. And aria-describedby on input points to them. Good.

Let me write it all out.

Actually, I realize I should double-check the requirement: "a valid field has no `aria-invalid="true"` and an empty error element". My code removes aria-invalid when valid and sets error text to "". Good.

Also "an invalid field gets `aria-invalid="true"` and a non-empty message in its error element". Good.

Let me also make sure I don't leave stale aria-invalid. Since I call setError for every field on every submit, stale states are cleared. Good.

Final code. Let me also add a small nicety: focus management is done.

Let me write the files.

For index.html, I'll keep the structure clean.

Let me reconsider the success div placement. It should be inside main, after the form. When form is hidden, success shows. Good.

Let me write:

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
        <p id="name-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="email">Email</label>
        <input type="email" id="email" name="email" autocomplete="email" aria-describedby="email-error">
        <p id="email-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="password">Password</label>
        <input type="password" id="password" name="password" autocomplete="new-password" aria-describedby="password-error">
        <p id="password-error" class="error" role="alert"></p>
      </div>
      <div class="field">
        <label for="confirm">Confirm password</label>
        <input type="password" id="confirm" name="confirm" autocomplete="new-password" aria-describedby="confirm-error">
        <p id="confirm-error" class="error" role="alert"></p>
      </div>
      <button type="submit">Create account</button>
    </form>
    <div id="success" role="status"></div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

This looks good.

Now the CSS and JS as above. Let me refine.

Let me reconsider the success background and text contrast once more - I computed 7.2 for #0a5c23 on #e7f3ec. Good. But let me double check #e7f3ec is a light enough background. It's rgb(231,243,236), quite light. L=0.871. And text L=0.0779. Contrast 7.2. Good.

Actually, let me reconsider - maybe I should just use the success text colour on a plain white background to be safe. But the light green background with dark green text is a common accessible pattern. 7.2:1 is fine. I'll keep it. Actually, let me simplify and reduce risk: use dark green text (#0a5c23) on white background with a green border. Contrast of #0a5c23 on white = 7.2 (computed earlier for white). Wait, I computed #0a5c23 on white earlier? Let me recompute. #0a5c23 L=0.0779. White L=1.0. Contrast = 1.05/(0.0779+0.05) = 1.05/0.1279 = 8.2. Good. So even on white it's fine. Let me use white background for success to be safe and simple, with green border and dark green text. Actually the light green bg is fine too. Let me keep the light green for visual clarity but it's optional. I'll keep it.

Hmm, let me just go with white background + green border + dark green text for maximum safety. Actually the tinted background helps convey "success" visually. Either works. I'll use the light green.

Let me finalize all files.

Let me reconsider the JS once more for correctness with the confirm password needing password value. I pass `form` element. In validate, `form.querySelector("#password").value`. Good.

Actually, I can simplify by querying password directly. But passing form is clean. Let me keep.

Let me also make sure the IIFE doesn't cause issues. It's fine.

Let me write final.

Actually, I want to reconsider whether to validate on input for better UX. The requirement only requires validation on submit. I'll keep it simple and only validate on submit. Actually, adding live validation could be nice but might introduce complexity and potential issues. Let me stick to submit-only as required.

Wait, but there's a subtlety. If I only validate on submit, the first submit shows all errors. That matches requirement 4. Good.

Let me finalize the files.