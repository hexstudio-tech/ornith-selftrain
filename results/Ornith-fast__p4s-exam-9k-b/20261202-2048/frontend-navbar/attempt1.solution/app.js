(function () {
  "use strict";

  var toggle = document.getElementById("menu-toggle");
  var nav = document.getElementById("primary-nav");
  var header = document.querySelector(".site-header");

  // Guard in case the elements are missing.
  if (!toggle || !header) {
    return;
  }

  function isOpen() {
    return toggle.getAttribute("aria-expanded") === "true";
  }

  function openMenu() {
    toggle.setAttribute("aria-expanded", "true");
    header.classList.add("is-open");
  }

  function closeMenu() {
    toggle.setAttribute("aria-expanded", "false");
    header.classList.remove("is-open");
  }

  // Toggle open/closed on click.
  toggle.addEventListener("click", function () {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  // Close the menu and refocus the toggle when Escape is pressed.
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape" && isOpen()) {
      closeMenu();
      toggle.focus();
    }
  });
})();
