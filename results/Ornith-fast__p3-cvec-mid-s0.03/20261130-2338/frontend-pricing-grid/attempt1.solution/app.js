// Minimal enhancement for the pricing section.
// Keeps the page accessible and adds a small, non-intrusive interaction.
(function () {
  'use strict';

  function init() {
    var cards = document.querySelectorAll('.card');

    cards.forEach(function (card) {
      var cta = card.querySelector('.cta');
      if (cta) {
        // Ensure the link is announced as a button-like control.
        cta.setAttribute('role', 'link');
        cta.addEventListener('click', function (event) {
          var plan = (card.querySelector('h2') || {}).textContent || 'plan';
          console.log('Selected plan: ' + plan);
        });
      }
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
