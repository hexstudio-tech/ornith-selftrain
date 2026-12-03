(function () {
  'use strict';

  var data = (window.PEOPLE || []).map(function (item, index) {
    return { item: item, order: index };
  });

  var ROWS_PER_PAGE = 10;

  var state = {
    filter: '',
    sortKey: null,
    sortDir: 'ascending',
    page: 1
  };

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(table.querySelectorAll('thead th button'));

  function getFiltered() {
    var q = (state.filter || '').trim().toLowerCase();
    if (!q) {
      return data.slice();
    }
    return data.filter(function (entry) {
      var name = entry.item.name.toLowerCase();
      var city = entry.item.city.toLowerCase();
      return name.indexOf(q) !== -1 || city.indexOf(q) !== -1;
    });
  }

  function getSorted(list) {
    if (!state.sortKey) {
      return list;
    }
    var key = state.sortKey;
    var dir = state.sortDir === 'ascending' ? 1 : -1;
    var arr = list.slice();
    arr.sort(function (a, b) {
      var cmp;
      if (key === 'age') {
        cmp = a.item.age - b.item.age;
      } else {
        cmp = a.item[key].localeCompare(b.item[key]);
      }
      if (cmp !== 0) {
        return cmp * dir;
      }
      // Stable: equal values keep original data order regardless of direction.
      return a.order - b.order;
    });
    return arr;
  }

  function updateAriaSort() {
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute('data-sort');
      btn.parentElement.setAttribute('aria-sort', key === state.sortKey ? state.sortDir : 'none');
    });
  }

  function render() {
    var sorted = getSorted(getFiltered());
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

    if (state.page > totalPages) {
      state.page = totalPages;
    }
    if (state.page < 1) {
      state.page = 1;
    }

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageItems = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';
    if (pageItems.length === 0) {
      var tr = document.createElement('tr');
      var td = document.createElement('td');
      td.colSpan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageItems.forEach(function (entry) {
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

    updateAriaSort();
  }

  headerButtons.forEach(function (btn) {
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
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(getSorted(getFiltered()).length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
