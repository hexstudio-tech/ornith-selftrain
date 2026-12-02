(function () {
  'use strict';

  var ROWS_PER_PAGE = 10;
  var data = window.PEOPLE || [];

  // State
  var state = {
    page: 1,
    filter: '',
    sortColumn: null,   // 'name' | 'age' | 'city' | null
    direction: 'ascending'
  };

  // Elements
  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(table.querySelectorAll('thead th button'));

  // Build a list of {item, index} so we can keep the original data order
  // as a stable tie-breaker for equal values.
  function indexed() {
    return data.map(function (item, index) {
      return { item: item, index: index };
    });
  }

  function getFilteredData() {
    var term = state.filter.toLowerCase();
    return indexed().filter(function (entry) {
      return entry.item.name.toLowerCase().includes(term) ||
             entry.item.city.toLowerCase().includes(term);
    });
  }

  function getSortedData(filtered) {
    if (!state.sortColumn) {
      return filtered;
    }
    var column = state.sortColumn;
    var direction = state.direction;
    var sorted = filtered.slice();
    sorted.sort(function (a, b) {
      var result;
      if (column === 'age') {
        result = a.item.age - b.item.age;
      } else {
        result = a.item[column].localeCompare(b.item[column]);
      }
      if (direction === 'descending') {
        result = -result;
      }
      if (result === 0) {
        return a.index - b.index; // stable: preserve original order
      }
      return result;
    });
    return sorted;
  }

  function render() {
    var sorted = getSortedData(getFilteredData());
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

    if (state.page > totalPages) {
      state.page = totalPages;
    }

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    // Rows
    if (pageRows.length === 0) {
      tbody.innerHTML = '<tr><td colspan="3">No results</td></tr>';
    } else {
      tbody.innerHTML = '';
      pageRows.forEach(function (entry) {
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = entry.item.name;

        var tdAge = document.createElement('td');
        tdAge.textContent = String(entry.item.age);

        var tdCity = document.createElement('td');
        tdCity.textContent = entry.item.city;

        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      });
    }

    // Page info
    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    // Navigation buttons
    prevButton.disabled = state.page <= 1;
    nextButton.disabled = state.page >= totalPages;

    // aria-sort on header cells
    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var col = btn.getAttribute('data-sort');
      if (col === state.sortColumn) {
        th.setAttribute('aria-sort', state.direction);
        btn.setAttribute('aria-pressed', 'true');
      } else {
        th.removeAttribute('aria-sort');
        btn.removeAttribute('aria-pressed');
      }
    });
  }

  filterInput.addEventListener('input', function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var col = btn.getAttribute('data-sort');
      if (state.sortColumn === col) {
        state.direction = state.direction === 'ascending' ? 'descending' : 'ascending';
      } else {
        state.sortColumn = col;
        state.direction = 'ascending';
      }
      state.page = 1;
      render();
    });
  });

  prevButton.addEventListener('click', function () {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(getSortedData(getFilteredData()).length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
