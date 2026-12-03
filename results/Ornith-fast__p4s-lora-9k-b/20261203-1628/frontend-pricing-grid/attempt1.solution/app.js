// Progressive enhancement only. Layout, responsiveness and styling are
// handled entirely by CSS; this just flags JS availability for any future
// enhancements and keeps the page working without it.
(function () {
  "use strict";
  try {
    document.documentElement.classList.add("js");
  } catch (e) {
    /* no-op */
  }
})();
