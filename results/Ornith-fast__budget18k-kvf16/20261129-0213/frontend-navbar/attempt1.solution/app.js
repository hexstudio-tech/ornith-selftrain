(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('nav[aria-label="Main"]');
  var list = document.getElementById('primary-nav');

  function isDesktop() {
    return window.matchMedia('(min-width: 768px)').matches;
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
    if (restoreFocus) {
      toggle.focus();
    }
  }

  // Toggle open/closed on click
  toggle.addEventListener('click', function () {
    if (toggle.getAttribute('aria-expanded') === 'true') {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns focus to the toggle
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      e.preventDefault();
      closeMenu(true);
    }
  });

  // Keep state consistent when crossing the breakpoint:
  // on desktop the list is always visible and the button hidden.
  window.addEventListener('resize', function () {
    if (isDesktop()) {
      closeMenu(false);
    }
  });
})();
