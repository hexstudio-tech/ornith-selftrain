(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var DESKTOP_QUERY = window.matchMedia('(min-width: 768px)');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function isDesktop() {
    return DESKTOP_QUERY.matches;
  }

  // Keep aria-hidden in sync with the visual state so assistive
  // technology does not expose the hidden list on mobile.
  function updateAriaHidden() {
    if (isDesktop() || isOpen()) {
      nav.setAttribute('aria-hidden', 'false');
    } else {
      nav.setAttribute('aria-hidden', 'true');
    }
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    updateAriaHidden();
  }

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    updateAriaHidden();
    if (restoreFocus && restoreFocus !== true) {
      restoreFocus.focus();
    }
  }

  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen() && !isDesktop()) {
        closeMenu(toggle);
      }
    }
  });

  // Clicking outside the menu (mobile) closes it.
  document.addEventListener('click', function (event) {
    if (isOpen() && !isDesktop() &&
        !nav.contains(event.target) &&
        !toggle.contains(event.target)) {
      closeMenu(false);
    }
  });

  // Reset toggle state when resized into desktop layout.
  function onBreakpointChange() {
    if (isDesktop()) {
      toggle.setAttribute('aria-expanded', 'false');
      nav.setAttribute('aria-hidden', 'false');
    }
  }

  if (typeof DESKTOP_QUERY.addEventListener === 'function') {
    DESKTOP_QUERY.addEventListener('change', onBreakpointChange);
  } else if (typeof DESKTOP_QUERY.addListener === 'function') {
    DESKTOP_QUERY.addListener(onBreakpointChange);
  }
  window.addEventListener('resize', onBreakpointChange);

  updateAriaHidden();
})();
