(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var navList = document.getElementById('primary-nav');

  if (!toggle || !navList) {
    return;
  }

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu(focusToggle) {
    toggle.setAttribute('aria-expanded', 'false');
    if (focusToggle) {
      toggle.focus();
    }
  }

  // Click toggles the menu open/closed.
  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns keyboard focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      closeMenu(true);
    }
  });
})();
