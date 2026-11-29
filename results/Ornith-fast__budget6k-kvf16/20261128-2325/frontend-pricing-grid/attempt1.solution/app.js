// Progressive enhancement: announce the active pricing region to
// assistive technologies when it gains focus.
document.addEventListener('DOMContentLoaded', function () {
  var region = document.querySelector('.pricing');
  if (!region) {
    return;
  }

  region.setAttribute('aria-live', 'polite');

  region.addEventListener('focusin', function () {
    region.setAttribute('aria-label', 'Pricing plans. Basic 9 euro per month. Pro 19 euro per month, most popular. Team 49 euro per month.');
  });
});
