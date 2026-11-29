(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function setMenu(open) {
    toggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    if (open) {
      nav.classList.add('is-open');
    } else {
      nav.classList.remove('is-open');
    }
  }

  // Toggle the mobile menu.
  toggle.addEventListener('click', function () {
    var isOpen = toggle.getAttribute('aria-expanded') === 'true';
    setMenu(!isOpen);
  });

  // Escape closes the open menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (toggle.getAttribute('aria-expanded') === 'true') {
        setMenu(false);
        toggle.focus();
      }
    }
  });

  // Closing a link (on mobile) also closes the menu. On desktop the toggle is
  // hidden, so we leave the always-visible row untouched.
  nav.addEventListener('click', function (event) {
    var link = event.target.closest && event.target.closest('a');
    if (!link) return;
    if (getComputedStyle(toggle).display !== 'none') {
      setMenu(false);
    }
  });
})();
