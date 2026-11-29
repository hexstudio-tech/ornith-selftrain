(function () {
  "use strict";

  var toggle = document.getElementById("menu-toggle");
  var nav = document.getElementById("primary-nav");
  var body = document.body;

  function isMenuOpen() {
    return toggle.getAttribute("aria-expanded") === "true";
  }

  function openMenu() {
    if (isMenuOpen()) {
      return;
    }
    toggle.setAttribute("aria-expanded", "true");
    nav.classList.add("is-open");
    body.classList.add("menu-open");
  }

  function closeMenu(returnFocus) {
    if (!isMenuOpen()) {
      return;
    }
    toggle.setAttribute("aria-expanded", "false");
    nav.classList.remove("is-open");
    body.classList.remove("menu-open");
    if (returnFocus !== false) {
      toggle.focus();
    }
  }

  toggle.addEventListener("click", function () {
    if (isMenuOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  // Close on Escape and return focus to the toggle.
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape" && isMenuOpen()) {
      event.preventDefault();
      closeMenu(true);
    }
  });

  // Reset to the desktop state (always-open row) when the viewport grows.
  window.addEventListener("resize", function () {
    if (window.innerWidth >= 768) {
      closeMenu(false);
    }
  });
})();
