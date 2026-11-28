(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var DESSKTOP_MEDIA = window.matchMedia('(min-width: 768px)');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function setOpen(isOpenState) {
    toggle.setAttribute('aria-expanded', String(isOpenState));
  }

  function openMenu() {
    setOpen(true);
  }

  function closeMenu() {
    setOpen(false);
  }

  // Toggle open/close on click.
  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      closeMenu();
      toggle.focus();
      event.preventDefault();
    }
  });

  // Closing the menu after a link is activated (mobile UX nicety).
  nav.addEventListener('click', function (event) {
    var link = event.target.closest && event.target.closest('a');
    if (link && isOpen()) {
      closeMenu();
    }
  });

  // Keep ARIA state consistent once the layout switches to desktop,
  // where the toggle is hidden and the nav is always visible.
  function onLayoutChange() {
    if (DESKTOP_MEDIA.matches) {
      closeMenu();
    }
  }

  if (DESKTOP_MEDIA.addEventListener) {
    DESSKTOP_MEDIA.addEventListener('change', onLayoutChange);
  } else if (DESKTOP_MEDIA.addListener) {
    DESSKTOP_MEDIA.addListener(onLayoutChange); // legacy Safari support
  }
})();
