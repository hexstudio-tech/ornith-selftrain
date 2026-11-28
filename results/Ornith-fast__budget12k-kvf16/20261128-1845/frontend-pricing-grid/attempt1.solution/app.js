// Progressive enhancement for the pricing section.
// The section is fully functional with HTML + CSS alone. This script only
// improves UX: it stops the browser from jumping to the top of the page when a
// "Choose" link points at a signup anchor (#signup-basic, etc.) that does not
// exist on the page yet.
(function () {
  'use strict';

  function preventEmptyAnchorJump(event) {
    if (!event.target.closest('.cta')) {
      return;
    }
    event.preventDefault();
  }

  function init() {
    var pricing = document.querySelector('.pricing');
    if (pricing) {
      pricing.addEventListener('click', preventEmptyAnchorJump);
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
