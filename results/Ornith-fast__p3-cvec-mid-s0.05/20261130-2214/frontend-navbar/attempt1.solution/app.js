(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) return;

  function setOpen(open) {
    toggle.setAttribute('aria-expanded', String(open));
    nav.classList.toggle('is-open', open);
  }

  toggle.addEventListener('click', function () {
    var open = toggle.getAttribute('aria-expanded') === 'true';
    setOpen(!open);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });

  // Close the menu when a link is activated (useful on mobile).
  nav.addEventListener('click', function (e) {
    if (e.target.closest && e.target.closest('a')) {
      setOpen(false);
    }
  });

  // Keep state consistent when crossing the breakpoint.
  function syncState() {
    var open = window.matchMedia('(min-width: 768px)').matches;
    toggle.setAttribute('aria-expanded', String(open));
    nav.classList.toggle('is-open', open);
  }

  window.addEventListener('resize', syncState);
  syncState();
})();
