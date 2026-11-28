const toggle = document.getElementById('menu-toggle');
const list = document.getElementById('primary-nav');

function setOpen(open) {
  toggle.setAttribute('aria-expanded', String(open));
  list.classList.toggle('open', open);
}

toggle.addEventListener('click', () => setOpen(toggle.getAttribute('aria-expanded') !== 'true'));
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
    setOpen(false);
    toggle.focus();
  }
});
