// Progressive enhancement for the pricing "Choose" links.
// The anchors point to placeholder fragments (#signup-basic, etc.) that do
// not exist yet. If a target is missing, prevent the default hash jump
// (which would otherwise change the URL without scrolling anywhere) and
// log the selection instead. If the target later exists, navigation works
// normally.
(function () {
  "use strict";

  function handleCtaClick(event) {
    var link = event.target.closest ? event.target.closest("a.cta") : null;
    if (!link) {
      return;
    }

    var href = link.getAttribute("href");
    if (href && href.charAt(0) === "#" && !document.getElementById(href.slice(1))) {
      event.preventDefault();
      if (window.console) {
        console.log("Plan selected:", link.textContent.trim());
      }
    }
  }

  document.addEventListener("click", handleCtaClick, false);
})();
