(function () {
  'use strict';

  var ROWS_PER_PAGE = 10;
  var people = window.PEOPLE || [];

  var state = {
    page: 1,
    sortKey: null,        // 'name' | 'age' | 'city'
    sortDir: 'ascending', // 'ascending' | 'descending'
    filter: ''
  };

  var tbody = document.querySelector('#people tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var thButtons = document.querySelectorAll('#people thead th button');

  function escapeHtml(str) {
    return String(str)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function matchesFilter(person) {
    if (!state.filter) return true;
    var q = state.filter.toLowerCase();
    return person.name.toLowerCase().indexOf(q) !== -1 ||
           person.city.toLowerCase().indexOf(q) !== -1;
  }

  function getVisibleRows() {
    var filtered = people.filter(matchesFilter);

    if (!state.sortKey) {
      return filtered;
    }

    var dir = state.sortDir === 'descending' ? -1 : 1;
    var key = state.sortKey;

    // Attach original index for a stable sort on equal values.
    var indexed = filtered.map(function (p, i) { return { row: p, index: i }; });

    indexed.sort(function (a, b) {
      var va = a.row[key];
      var vb = b.row[key];
      var cmp;
      if (key === 'age') {
        cmp = va - vb;
      } else {
        cmp = String(va).localeCompare(String(vb));
      }
      return cmp !== 0 ? cmp * dir : a.index - b.index;
    });

    return indexed.map(function (entry) { return entry.row; });
  }

  function render() {
    var visible = getVisibleRows();
    var total = visible.length;
    var totalPages = Math.max(1, Math.ceil(total / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    if (total === 0) {
      tbody.innerHTML = '<tr><td colspan="3">No results</td></tr>';
    } else {
      var start = (state.page - 1) * ROWS_PER_PAGE;
      var end = Math.min(start + ROWS_PER_PAGE, total);
      var parts = [];
      for (var i = start; i < end; i++) {
        var p = visible[i];
        parts.push('<tr>');
        parts.push('<td>' + escapeHtml(p.name) + '</td>');
        parts.push('<td>' + escapeHtml(p.age) + '</td>');
        parts.push('<td>' + escapeHtml(p.city) + '</td>');
        parts.push('</tr>');
      }
      tbody.innerHTML = parts.join('');
    }

    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    thButtons.forEach(function (btn) {
      var th = btn.parentNode;
      if (btn.getAttribute('data-sort') === state.sortKey) {
        th.setAttribute('aria-sort', state.sortDir);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  thButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-sort');
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === 'ascending' ? 'descending' : 'ascending';
      } else {
        state.sortKey = key;
        state.sortDir = 'ascending';
      }
      state.page = 1;
      render();
    });
  });

  filterInput.addEventListener('input', function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  prevBtn.addEventListener('click', function () {
    if (state.page > 1) {
      state.page--;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(getVisibleRows().length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page++;
      render();
    }
  });

  render();
})();
