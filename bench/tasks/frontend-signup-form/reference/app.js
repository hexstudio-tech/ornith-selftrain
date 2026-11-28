const form = document.getElementById('signup');
const val = (id) => document.getElementById(id).value;
const RULES = {
  name: () => (val('name').trim() ? '' : 'Enter your full name.'),
  email: () => (/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(val('email')) ? '' : 'Enter a valid email address.'),
  password: () => (val('password').length >= 8 && /\d/.test(val('password')) ? '' : 'Use at least 8 characters, including a digit.'),
  confirm: () => (val('confirm') && val('confirm') === val('password') ? '' : 'Passwords do not match.'),
};

form.addEventListener('submit', (e) => {
  e.preventDefault();
  let firstInvalid = null;
  for (const [id, rule] of Object.entries(RULES)) {
    const msg = rule();
    const input = document.getElementById(id);
    document.getElementById(`${id}-error`).textContent = msg;
    if (msg) {
      input.setAttribute('aria-invalid', 'true');
      firstInvalid ??= input;
    } else {
      input.removeAttribute('aria-invalid');
    }
  }
  if (firstInvalid) return firstInvalid.focus();
  form.hidden = true;
  const ok = document.getElementById('success');
  ok.textContent = `Welcome, ${val('name').trim()}!`;
  ok.hidden = false;
});
