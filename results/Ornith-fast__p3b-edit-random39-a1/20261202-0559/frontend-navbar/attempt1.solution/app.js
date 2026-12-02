(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('header nav');
  var primaryNav = document.getElementById('primary-nav');
  var isOpen = false;

  function openMenu() {
    isOpen = true;
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu() {
    isOpen = false;
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  function toggleMenu() {
    if (isOpen) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  if (toggle) {
    toggle.addEventListener('click', toggleMenu);
  }

  // Close the menu after choosing a link (mobile UX).
  if (primaryNav) {
    primaryNav.addEventListener('click', function (event) {
      var link = event.target.closest && event.target.closest('a');
      if (link && isOpen) {
        closeMenu();
      }
    });
  }

  // Escape closes the open menu and returns keyboard focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen) {
        closeMenu();
        if (toggle) {
          toggle.focus();
        }
      }
    }
  });

  // Reset state when crossing the breakpoint so the menu can't stay "open"
  // on the desktop layout (where links are always visible).
  var desktopQuery = window.matchMedia('(min-width: 768px)');
  function handleResize(event) {
    if (event.matches && isOpen) {
      closeMenu();
    }
  }
  if (typeof desktopQuery.addEventListener === 'function') {
    desktopQuery.addEventListener('change', handleResize);
  } else if (typeof desktopQuery.addListener === 'function') {
    desktopQuery.addListener(handleResize);
  }
})();
