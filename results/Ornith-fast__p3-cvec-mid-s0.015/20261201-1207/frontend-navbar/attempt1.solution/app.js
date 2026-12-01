(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  var mobileQuery = window.matchMedia('(max-width: 767px)');

  function setOpen(isOpen) {
    toggle.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    if (isOpen) {
      nav.removeAttribute('hidden');
    } else {
      nav.setAttribute('hidden', '');
    }
  }

  function isMenuOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  // Toggle open/closed on button click.
  toggle.addEventListener('click', function () {
    setOpen(!isMenuOpen());
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isMenuOpen()) {
      setOpen(false);
      toggle.focus();
    }
  });

  // On mobile, close the menu when a link is chosen.
  nav.addEventListener('click', function (event) {
    if (mobileQuery.matches && event.target.closest && event.target.closest('a')) {
      setOpen(false);
    }
  });

  // Keep the state consistent when crossing the breakpoint.
  function syncState() {
    if (!mobileQuery.matches) {
      // Desktop: the row is always shown; the toggle is hidden via CSS.
      nav.removeAttribute('hidden');
    }
    setOpen(!nav.hasAttribute('hidden'));
  }

  if (typeof mobileQuery.addEventListener === 'function') {
    mobileQuery.addEventListener('change', syncState);
  } else {
    window.addEventListener('resize', syncState);
  }

  syncState();
})();
