(function () {
  'use strict';

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var tbody = document.querySelector('#people tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');

  var ths = Array.prototype.slice.call(document.querySelectorAll('#people thead th'));
  var buttons = Array.prototype.slice.call(
    document.querySelectorAll('#people thead th button')
  );

  // Keep original order index for stable sorting.
  var indexed = PEOPLE.map(function (item, i) {
    return { item: item, index: i };
  });

  var state = {
    page: 1,
    sortKey: null, // 'name' | 'age' | 'city' | null
    sortDir: 'asc', // 'asc' | 'desc'
    filter: ''
  };

  function matchesFilter(entry) {
    var q = state.filter.toLowerCase();
    if (!q) return true;
    return (
      entry.item.name.toLowerCase().includes(q) ||
      entry.item.city.toLowerCase().includes(q)
    );
  }

  function compareEntries(a, b) {
    var c;
    if (state.sortKey === 'age') {
      c = a.item.age - b.item.age;
    } else {
      c = a.item[state.sortKey].toLowerCase().localeCompare(
        b.item[state.sortKey].toLowerCase()
      );
    }
    // Stable tie-break keeps original data order for equal values.
    return c === 0 ? a.index - b.index : c;
  }

  function getFilteredSorted() {
    var data = indexed.filter(matchesFilter);
    if (state.sortKey) {
      var dir = state.sortDir === 'desc' ? -1 : 1;
      data = data.slice().sort(function (a, b) {
        var c = compareEntries(a, b) * dir;
        return c === 0 ? a.index - b.index : c;
      });
    }
    return data;
  }

  function render() {
    var data = getFilteredSorted();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageData = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageData.length === 0) {
      var tr = document.createElement('tr');
      var td = document.createElement('td');
      td.className = 'no-results';
      td.colSpan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageData.forEach(function (entry) {
        var row = document.createElement('tr');
        var nameCell = document.createElement('td');
        nameCell.textContent = entry.item.name;
        var ageCell = document.createElement('td');
        ageCell.textContent = String(entry.item.age);
        var cityCell = document.createElement('td');
        cityCell.textContent = entry.item.city;
        row.appendChild(nameCell);
        row.appendChild(ageCell);
        row.appendChild(cityCell);
        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    ths.forEach(function (th, i) {
      var col = buttons[i].getAttribute('data-col');
      if (col === state.sortKey) {
        th.setAttribute(
          'aria-sort',
          state.sortDir === 'asc' ? 'ascending' : 'descending'
        );
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  buttons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var col = btn.getAttribute('data-col');
      if (state.sortKey === col) {
        state.sortDir = state.sortDir === 'asc' ? 'desc' : 'asc';
      } else {
        state.sortKey = col;
        state.sortDir = 'asc';
      }
      state.page = 1;
      render();
    });
  });

  prevBtn.addEventListener('click', function () {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(getFilteredSorted().length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  filterInput.addEventListener('input', function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  render();
})();
