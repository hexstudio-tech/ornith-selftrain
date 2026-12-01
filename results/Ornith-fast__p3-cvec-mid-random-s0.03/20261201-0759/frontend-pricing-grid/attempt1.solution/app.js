/* Progressive enhancement (no frameworks, no external files).
 * Adds accessible selected-state feedback to the plan buttons. */
(function () {
  "use strict";

  var buttons = document.querySelectorAll(".cta");

  buttons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      var currentlyPressed = btn.getAttribute("aria-pressed") === "true";
      var nextPressed = !currentlyPressed;

      btn.setAttribute("aria-pressed", String(nextPressed));
      btn.classList.toggle("is-selected", nextPressed);
    });
  });
})();
