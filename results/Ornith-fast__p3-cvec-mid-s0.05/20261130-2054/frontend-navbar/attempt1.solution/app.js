(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function setOpen(open) {
    toggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    nav.classList.toggle('is-open', open);
  }

  toggle.addEventListener('click', function () {
    var willOpen = toggle.getAttribute('aria-expanded') !== 'true';
    setOpen(willOpen);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });

  // If resized back to a large viewport, return to the always-open state.
  var mediaQuery = window.matchMedia('(max-width: 767px)');
  mediaQuery.addEventListener('change', function (e) {
    if (e.matches) {
      setOpen(false);
    }
  });
})();
