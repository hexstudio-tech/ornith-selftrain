// app.js
// The pricing section meets every requirement with HTML + CSS alone.
// This file is kept for optional progressive enhancement. It performs
// only safe, non-breaking work and leaves room for future interactivity
// (e.g. analytics on CTA clicks).

(function () {
  'use strict';

  // Ensure the grid exists before touching it (defensive, harmless).
  var pricing = document.querySelector('.pricing');
  if (pricing) {
    pricing.setAttribute('data-ready', 'true');
  }
})();
