// app.js — optional enhancement hooks live here.
//
// The pricing section is fully functional with HTML + CSS alone, so no
// JavaScript is strictly required. A small progressive-enhancement hook is
// included for future use (e.g. analytics, dynamic pricing).

(function () {
  "use strict";

  function init() {
    var featured = document.querySelector(".card.featured");
    if (featured) {
      // The featured card is already marked visually and semantically;
      // this is a placeholder for any JS-driven behaviour.
      featured.dataset.enhanced = "true";
    }
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
