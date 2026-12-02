(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu(returnFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    if (returnFocus) {
      toggle.focus();
    }
  }

  function toggleMenu() {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  }

  // Click the toggle to open/close.
  toggle.addEventListener('click', toggleMenu);

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen()) {
        closeMenu(true);
      }
    }
  });

  // Closing when a link is chosen (useful for in-page anchors).
  nav.addEventListener('click', function (event) {
    if (event.target && event.target.closest('a')) {
      closeMenu(false);
    }
  });
})();
