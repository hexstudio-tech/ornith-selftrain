(function () {
  'use strict';

  var ROWS_PER_PAGE = 10;

  // Preserve original order via an index for stable sorting.
  var people = Array.prototype.map.call(window.PEOPLE, function (p, i) {
    return { name: p.name, age: p.age, city: p.city, _index: i };
  });

  var sortMeta = {
    name: 'string',
    age: 'number',
    city: 'string'
  };

  // DOM references
  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll('thead th button')
  );

  // State
  var currentPage = 1;
  var sortKey = null; // null => original data order
  var sortDir = 'ascending';

  function getFilteredData() {
    var q = (filterInput.value || '').trim().toLowerCase();
    if (!q) {
      return people.slice();
    }
    return people.filter(function (p) {
      return p.name.toLowerCase().includes(q) ||
             p.city.toLowerCase().includes(q);
    });
  }

  function getSortedData(data) {
    var items = data.slice();
    if (!sortKey) {
      return items.sort(function (a, b) { return a._index - b._index; });
    }
    var type = sortMeta[sortKey];
    var dir = sortDir === 'descending' ? -1 : 1;
    return items.sort(function (a, b) {
      var cmp;
      if (type === 'number') {
        cmp = a.age - b.age;
      } else {
        cmp = a[sortKey].localeCompare(b[sortKey]);
      }
      if (cmp !== 0) {
        return cmp * dir;
      }
      // Stable: preserve original data order for equal values.
      return a._index - b._index;
    });
  }

  function totalPages(data) {
    if (data.length === 0) {
      return 1;
    }
    return Math.ceil(data.length / ROWS_PER_PAGE);
  }

  function render() {
    var sorted = getSortedData(getFilteredData());
    var total = totalPages(sorted);

    if (currentPage > total) currentPage = total;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageItems = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageItems.length === 0) {
      var trNo = document.createElement('tr');
      trNo.className = 'no-results';
      var tdNo = document.createElement('td');
      tdNo.colSpan = 3;
      tdNo.textContent = 'No results';
      trNo.appendChild(tdNo);
      tbody.appendChild(trNo);
    } else {
      for (var i = 0; i < pageItems.length; i++) {
        var row = pageItems[i];
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = row.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement('td');
        tdAge.textContent = String(row.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement('td');
        tdCity.textContent = row.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      }
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + total;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= total;

    // Update aria-sort + aria-pressed on header buttons.
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute('data-sort');
      var th = btn.parentNode;
      if (sortKey === key) {
        th.setAttribute('aria-sort', sortDir);
        btn.setAttribute('aria-pressed', 'true');
        btn.setAttribute('aria-label', key + ' column, sorted ' + sortDir);
      } else {
        th.removeAttribute('aria-sort');
        btn.removeAttribute('aria-pressed');
        btn.setAttribute('aria-label', key + ' column, not sorted. Click to sort ascending.');
      }
    });
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'ascending' ? 'descending' : 'ascending';
      } else {
        sortKey = key;
        sortDir = 'ascending';
      }
      currentPage = 1;
      render();
    });
  });

  prevBtn.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    var total = totalPages(getSortedData(getFilteredData()));
    if (currentPage < total) {
      currentPage += 1;
      render();
    }
  });

  filterInput.addEventListener('input', function () {
    currentPage = 1;
    render();
  });

  render();
})();
