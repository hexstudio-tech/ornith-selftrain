// Minimal enhancement — no frameworks required.
(function () {
  'use strict';

  const ctas = document.querySelectorAll('.cta');

  ctas.forEach(function (cta) {
    cta.addEventListener('click', function (e) {
      const target = cta.getAttribute('href');
      console.log('Selected plan:', target);
    });
  });

  // Respect prefers-reduced-motion.
  const mq = window.matchMedia('(prefers-reduced-motion: no-preference)');
  function applyMotion(e) {
    document.documentElement.style.setProperty(
      '--transition-duration',
      e.matches ? '0.15s' : '0s'
    );
  }
  mq.addEventListener('change', applyMotion);
  applyMotion(mq);
})();
