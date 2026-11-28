// Progressive enhancement only — the page is fully functional without JavaScript.
// Example: announce the featured plan to assistive tech via aria-label.
(function () {
  try {
    var featured = document.querySelector('.card.featured');
    if (featured && typeof featured.setAttribute === 'function') {
      featured.setAttribute('aria-label', 'Pro plan, most popular');
    }
  } catch (e) {
    /* ignore — non-essential */
  }
})();
