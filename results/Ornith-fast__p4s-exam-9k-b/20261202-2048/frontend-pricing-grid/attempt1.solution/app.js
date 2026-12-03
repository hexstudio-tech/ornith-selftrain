// Lightweight enhancement (no frameworks): announce the chosen plan
// to assistive technology via the polite live region.
document.addEventListener("DOMContentLoaded", function () {
  var status = document.getElementById("plan-status");
  var links = document.querySelectorAll(".pricing .cta");

  links.forEach(function (link) {
    link.addEventListener("click", function (event) {
      event.preventDefault();
      if (status) {
        status.textContent = "You chose " + link.textContent.trim() + ".";
      }
    });
  });
});
