// app.js
// Optional enhancement: enable smooth in-page scrolling for anchor links,
// unless the user has requested reduced motion (which CSS also enforces).
(function () {
  if ('scrollBehavior' in document.documentElement.style) {
    var prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (!prefersReduced) {
      document.documentElement.style.scrollBehavior = 'smooth';
    }
  }
})();
