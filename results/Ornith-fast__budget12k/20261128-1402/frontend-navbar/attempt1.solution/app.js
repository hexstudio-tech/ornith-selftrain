(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  // 768px and wider is desktop (single row, toggle hidden);
  // up to 767px is mobile (toggle shown, list hidden until opened).
  var MOBILE_MAX_WIDTH = 767;

  function isMobile() {
    return window.innerWidth <= MOBILE_MAX_WIDTH;
  }

  function openMenu() {
    nav.classList.add('is-open');
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu() {
    nav.classList.remove('is-open');
    toggle.setAttribute('aria-expanded', 'false');
  }

  function toggleMenu() {
    if (nav.classList.contains('is-open')) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  if (toggle) {
    toggle.addEventListener('click', toggleMenu);
  }

  // Escape closes the open menu and returns focus to the toggle.
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && nav.classList.contains('is-open')) {
      closeMenu();
      if (toggle) {
        toggle.focus();
      }
    }
  });

  // Keep state consistent when crossing the breakpoint.
  window.addEventListener('resize', function () {
    if (!isMobile() && nav.classList.contains('is-open')) {
      closeMenu();
    }
  });
})();
