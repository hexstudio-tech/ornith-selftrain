// Progressive enhancement only. No frameworks, no external dependencies.
(function () {
  'use strict';

  // Announce the highlighted plan to assistive technology.
  var featured = document.querySelector('.card.featured');
  if (featured) {
    featured.setAttribute('aria-label', 'Pro plan, most popular choice');
  }

  // Smooth, accessible in-page scrolling for hash links (no-op if target missing).
  document.querySelectorAll('a[href^="#"]').forEach(function (link) {
    link.addEventListener('click', function (event) {
      var id = link.getAttribute('href').slice(1);
      var target = id ? document.getElementById(id) : null;

      if (target) {
        event.preventDefault();
        target.scrollIntoView({ behavior: 'smooth' });
        if (!target.hasAttribute('tabindex')) {
          target.setAttribute('tabindex', '-1');
        }
        target.focus({ preventScroll: true });
      }
    });
  });
})();
