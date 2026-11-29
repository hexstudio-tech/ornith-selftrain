(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function openMenu() {
    nav.classList.add('is-open');
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu() {
    nav.classList.remove('is-open');
    toggle.setAttribute('aria-expanded', 'false');
  }

  toggle.addEventListener('click', function () {
    if (toggle.getAttribute('aria-expanded') === 'true') {
      closeMenu();
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      closeMenu();
      toggle.focus();
    }
  });

  // Keep state consistent when the breakpoint changes.
  window.addEventListener('resize', function () {
    if (window.matchMedia('(min-width: 768px)').matches) {
      // Desktop: links are always visible regardless of toggle state.
      toggle.setAttribute('aria-expanded', 'true');
    } else {
      // Mobile: the list must be hidden until the toggle is used.
      closeMenu();
    }
  });
})();
