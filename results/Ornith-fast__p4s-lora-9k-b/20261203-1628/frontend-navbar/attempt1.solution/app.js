(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  if (!toggle) return;

  var nav = toggle.closest('nav');
  var list = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    if (nav) nav.classList.remove('is-open');
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    if (nav) nav.classList.add('is-open');
  }

  function toggleMenu() {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  // Toggle open/closed
  toggle.addEventListener('click', toggleMenu);

  // Escape closes the menu and returns focus to the toggle
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen()) {
        closeMenu();
        toggle.focus();
      }
    }
  });

  // Close the menu when a link is activated (mobile UX)
  if (list) {
    list.addEventListener('click', function (event) {
      var link = event.target.closest && event.target.closest('a');
      if (link && isOpen()) {
        closeMenu();
      }
    });
  }

  // Keep state consistent when crossing the breakpoint
  var desktopQuery = window.matchMedia('(min-width: 768px)');
  var lastDesktop = desktopQuery.matches;
  desktopQuery.addEventListener('change', function () {
    var nowDesktop = desktopQuery.matches;
    if (nowDesktop !== lastDesktop) {
      closeMenu();
      lastDesktop = nowDesktop;
    }
  });
})();
