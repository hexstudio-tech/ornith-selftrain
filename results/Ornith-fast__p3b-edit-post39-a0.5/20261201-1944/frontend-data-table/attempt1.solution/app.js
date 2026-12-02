(function () {
  'use strict';

  var rowsPerPage = 10;

  var state = {
    key: null,       // current sort column: 'name' | 'age' | 'city' | null
    direction: null, // 'asc' | 'desc'
    filter: '',      // current filter text
    page: 1          // current page (1-based)
  };

  function matchesFilter(person) {
    if (!state.filter) return true;
    var q = state.filter.toLowerCase();
    return person.name.toLowerCase().includes(q) ||
           person.city.toLowerCase().includes(q);
  }

  function compare(a, b) {
    var result;
    if (state.key === 'age') {
      result = a.age - b.age;
    } else {
      result = a[state.key].localeCompare(b[state.key]);
    }
    return state.direction === 'desc' ? -result : result;
  }

  function computeVisible() {
    var data = PEOPLE.filter(matchesFilter);
    if (state.key) {
      // slice() creates a copy; Array.prototype.sort is stable, so equal
      // values keep their original (post-filter) data order.
      data = data.slice().sort(compare);
    }
    return data;
  }

  function updateAriaSort() {
    var ths = document.querySelectorAll('#people thead th');
    ths.forEach(function (th) {
      var btn = th.querySelector('button');
      var key = btn ? btn.getAttribute('data-sort') : null;
      if (state.key && key === state.key) {
        th.setAttribute('aria-sort', state.direction === 'desc' ? 'descending' : 'ascending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    var data = computeVisible();
    var totalPages = Math.max(1, Math.ceil(data.length / rowsPerPage));
    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var tbody = document.querySelector('#people tbody');
    tbody.innerHTML = '';

    if (data.length === 0) {
      var tr = document.createElement('tr');
      var td = document.createElement('td');
      td.className = 'no-results';
      td.setAttribute('colspan', '3');
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      var start = (state.page - 1) * rowsPerPage;
      var slice = data.slice(start, start + rowsPerPage);
      for (var i = 0; i < slice.length; i++) {
        var person = slice[i];
        var row = document.createElement('tr');

        var nameCell = document.createElement('td');
        nameCell.textContent = person.name;
        row.appendChild(nameCell);

        var ageCell = document.createElement('td');
        ageCell.textContent = String(person.age);
        row.appendChild(ageCell);

        var cityCell = document.createElement('td');
        cityCell.textContent = person.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      }
    }

    document.getElementById('page-info').textContent =
      'Page ' + state.page + ' of ' + totalPages;

    var prev = document.getElementById('prev');
    var next = document.getElementById('next');
    prev.disabled = state.page <= 1;
    next.disabled = state.page >= totalPages;

    updateAriaSort();
  }

  function sortByKey(key) {
    if (state.key === key) {
      state.direction = state.direction === 'desc' ? 'asc' : 'desc';
    } else {
      state.key = key;
      state.direction = 'asc';
    }
    state.page = 1;
    render();
  }

  function onFilterInput() {
    state.filter = document.getElementById('filter').value;
    state.page = 1;
    render();
  }

  function goToPage(page) {
    var data = computeVisible();
    var totalPages = Math.max(1, Math.ceil(data.length / rowsPerPage));
    if (page < 1 || page > totalPages) return;
    state.page = page;
    render();
  }

  function init() {
    var thButtons = document.querySelectorAll('#people thead th button');
    thButtons.forEach(function (btn) {
      btn.addEventListener('click', function () {
        sortByKey(btn.getAttribute('data-sort'));
      });
    });

    document.getElementById('filter').addEventListener('input', onFilterInput);
    document.getElementById('prev').addEventListener('click', function () {
      goToPage(state.page - 1);
    });
    document.getElementById('next').addEventListener('click', function () {
      goToPage(state.page + 1);
    });

    render();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
