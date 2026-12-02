(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  // Click toggles the menu open/closed.
  toggle.addEventListener('click', function () {
    if (nav.classList.contains('is-open')) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && nav.classList.contains('is-open')) {
      closeMenu();
      toggle.focus();
    }
  });

  // When the viewport is wide enough that the toggle is hidden, the links are
  // always shown as a horizontal row, so reset the mobile menu state.
  var wide = window.matchMedia('(min-width: 768px)');

  function handleViewportChange() {
    if (wide.matches) {
      closeMenu();
    }
  }

  if (typeof wide.addEventListener === 'function') {
    wide.addEventListener('change', handleViewportChange);
  } else if (typeof wide.addListener === 'function') {
    wide.addListener(handleViewportChange); // legacy Safari
  }

  // Handle the case where the page first loads already in the wide viewport.
  if (wide.matches) {
    closeMenu();
  }
})();
