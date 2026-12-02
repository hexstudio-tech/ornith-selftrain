// JavaScript is optional for this task: the pricing section works with HTML + CSS only.
//
// Small, harmless enhancement: reinforce the "most popular" context for
// assistive technology users by labelling the featured card. The visible badge
// already shows this to sighted users.
(function () {
  "use strict";

  var featured = document.querySelector(".card.featured");
  if (featured && !featured.hasAttribute("aria-label")) {
    featured.setAttribute("aria-label", "Pro plan, most popular");
  }
})();
