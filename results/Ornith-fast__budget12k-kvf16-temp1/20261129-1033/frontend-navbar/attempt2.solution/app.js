(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var desktopQuery = window.matchMedia('(min-width: 768px)');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    if (restoreFocus) {
      restoreFocus.focus();
    }
  }

  // Toggle the menu open/closed on click.
  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and restores focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if ((event.key === 'Escape' || event.key === 'Esc') && isOpen()) {
      closeMenu(toggle);
    }
  });

  // Reset toggle state when resized into the desktop layout.
  function onBreakpointChange() {
    if (desktopQuery.matches && isOpen()) {
      toggle.setAttribute('aria-expanded', 'false');
    }
  }

  if (typeof desktopQuery.addEventListener === 'function') {
    desktopQuery.addEventListener('change', onBreakpointChange);
  } else if (typeof desktopQuery.addListener === 'function') {
    desktopQuery.addListener(onBreakpointChange);
  }
  window.addEventListener('resize', onBreakpointChange);
})();
