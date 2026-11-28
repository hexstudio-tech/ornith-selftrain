(function () {
  'use strict';

  var data = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll('thead th button')
  );

  var state = {
    filter: '',
    sortKey: null,
    sortDir: null, // 'ascending' | 'descending'
    page: 1
  };

  function getFiltered() {
    var q = state.filter.trim().toLowerCase();
    var out = [];
    for (var i = 0; i < data.length; i++) {
      var row = data[i];
      var entry = { name: row.name, age: row.age, city: row.city, _origIndex: i };
      if (!q ||
          entry.name.toLowerCase().indexOf(q) !== -1 ||
          entry.city.toLowerCase().indexOf(q) !== -1) {
        out.push(entry);
      }
    }
    return out;
  }

  function getSorted(rows) {
    if (!state.sortKey) {
      return rows;
    }
    var key = state.sortKey;
    var dir = state.sortDir === 'descending' ? -1 : 1;
    var sorted = rows.slice();
    sorted.sort(function (a, b) {
      var cmp;
      if (key === 'age') {
        cmp = a.age - b.age;
      } else {
        cmp = a[key].localeCompare(b[key]);
      }
      if (cmp !== 0) {
        return cmp * dir;
      }
      // Stable: preserve original data order for equal values.
      return a._origIndex - b._origIndex;
    });
    return sorted;
  }

  function render() {
    var sorted = getSorted(getFiltered());
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageRows.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.textContent = 'No results';
      emptyCell.setAttribute('colspan', String(headerButtons.length));
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
    } else {
      for (var i = 0; i < pageRows.length; i++) {
        var r = pageRows[i];
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = r.name;

        var tdAge = document.createElement('td');
        tdAge.textContent = String(r.age);

        var tdCity = document.createElement('td');
        tdCity.textContent = r.city;

        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      }
    }

    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var key = btn.getAttribute('data-sort');
      if (key === state.sortKey && state.sortDir) {
        th.setAttribute('aria-sort', state.sortDir);
        th.classList.add('is-sorted');
      } else {
        th.removeAttribute('aria-sort');
        th.classList.remove('is-sorted');
      }
    });
  }

  function applySort(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === 'ascending' ? 'descending' : 'ascending';
    } else {
      state.sortKey = key;
      state.sortDir = 'ascending';
    }
    state.page = 1;
    render();
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      applySort(btn.getAttribute('data-sort'));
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
    var totalPages = Math.max(1, Math.ceil(
      getSorted(getFiltered()).length / ROWS_PER_PAGE
    ));
    if (state.page < totalPages) {
      state.page++;
      render();
    }
  });

  render();
})();
