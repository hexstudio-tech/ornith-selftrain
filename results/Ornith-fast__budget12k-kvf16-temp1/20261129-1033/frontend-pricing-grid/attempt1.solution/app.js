/*
 * The pricing section is fully functional with plain HTML + CSS.
 * This file is intentionally minimal: it only wires up a tiny,
 * non-intrusive enhancement that keeps the section accessible and
 * does not change the markup or layout.
 */
(function () {
  "use strict";

  // Ensure the interactive CTA links are reachable and focusable even
  // if JavaScript is toggled on a page that started without them.
  function ensureCtaFocusability() {
    document.querySelectorAll(".cta").forEach(function (cta) {
      if (!cta.hasAttribute("tabindex")) {
        cta.setAttribute("tabindex", "0");
      }
    });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", ensureCtaFocusability);
  } else {
    ensureCtaFocusability();
  }
})();
