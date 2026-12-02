// The CTAs link to #signup-* anchors that do not exist on this page.
// Intercept the clicks so the browser does not jump to a missing target,
// and announce the selection to assistive-technology users.
document.addEventListener('click', function (event) {
  var target = event.target.closest && event.target.closest('a.cta');
  if (!target) {
    return;
  }
  event.preventDefault();

  var status = document.getElementById('live-status');
  if (status) {
    status.textContent = target.textContent.trim() + ' selected.';
  }
});
