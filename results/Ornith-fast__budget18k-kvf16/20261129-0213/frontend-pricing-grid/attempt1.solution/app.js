// app.js — optional progressive enhancement (no frameworks).
// Adds smooth scrolling for internal anchor links when the target exists.
(function () {
  'use strict';

  function onClick(event) {
    var node = event.target;
    if (!(node instanceof Element)) return;

    var link = node.closest('a.cta');
    if (!link) return;

    var id = link.getAttribute('href');
    if (!id || id.charAt(0) !== '#') return;

    event.preventDefault();

    var target = id === '#' ? null : document.querySelector(id);
    if (target) {
      target.scrollIntoView({ behavior: 'smooth' });
    }
  }

  document.addEventListener('click', onClick);
})();
