// No JavaScript is required for the pricing layout.
// This file is intentionally kept minimal and harmless.
(function () {
  "use strict";

  // Ensure focus styles remain usable for keyboard users even if a browser
  // does not support :focus-visible natively.
  document.addEventListener("keydown", function (e) {
    if (e.key === "Tab") {
      document.body.classList.add("keyboard-nav");
    }
  });
})();
