(function () {
  'use strict';

  var people = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var state = {
    sortColumn: null,          // 'name' | 'age' | 'city'
    sortDirection: 'ascending', // 'ascending' | 'descending'
    filterText: '',
    currentPage: 1
  };

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');

  var headerButtons = {
    name: table.querySelector('thead [data-column="name"]'),
    age: table.querySelector('thead [data-column="age"]'),
    city: table.querySelector('thead [data-column="city"]')
  };

  // Preserve original order for stable sorting.
  var indexedPeople = people.map(function (person, index) {
    return {
      name: person.name,
      age: person.age,
      city: person.city,
      _index: index
    };
  });

  function getFilteredPeople() {
    if (!state.filterText) {
      return indexedPeople.slice();
    }
    var text = state.filterText.toLowerCase();
    return indexedPeople.filter(function (person) {
      return person.name.toLowerCase().includes(text) ||
             person.city.toLowerCase().includes(text);
    });
  }

  function getSortedPeople(filtered) {
    if (!state.sortColumn) {
      return filtered.slice();
    }
    var column = state.sortColumn;
    var direction = state.sortDirection === 'descending' ? -1 : 1;
    return filtered.slice().sort(function (a, b) {
      var result;
      if (column === 'age') {
        result = a.age - b.age;
      } else {
        result = a[column].localeCompare(b[column]);
      }
      if (result !== 0) {
        return result * direction;
      }
      // Stable: keep original data order for ties.
      return a._index - b._index;
    });
  }

  function getDerivedData() {
    var filtered = getFilteredPeople();
    var sorted = getSortedPeople(filtered);
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    return { filtered: filtered, sorted: sorted, totalPages: totalPages };
  }

  function render() {
    var data = getDerivedData();
    var totalPages = data.totalPages;

    if (state.currentPage > totalPages) {
      state.currentPage = totalPages;
    }

    var start = (state.currentPage - 1) * ROWS_PER_PAGE;
    var end = start + ROWS_PER_PAGE;
    var pageItems = data.sorted.slice(start, end);

    tbody.innerHTML = '';

    if (pageItems.length === 0) {
      var row = document.createElement('tr');
      var cell = document.createElement('td');
      cell.className = 'no-results';
      cell.textContent = 'No results';
      cell.colSpan = 3;
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      pageItems.forEach(function (person) {
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = person.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement('td');
        tdAge.textContent = String(person.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement('td');
        tdCity.textContent = person.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = 'Page ' + state.currentPage + ' of ' + totalPages;

    prevButton.disabled = state.currentPage <= 1;
    nextButton.disabled = state.currentPage >= totalPages;

    Object.keys(headerButtons).forEach(function (column) {
      var th = headerButtons[column].parentElement;
      if (column === state.sortColumn) {
        th.setAttribute('aria-sort', state.sortDirection);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function toggleSort(column) {
    if (state.sortColumn === column) {
      state.sortDirection =
        state.sortDirection === 'ascending' ? 'descending' : 'ascending';
    } else {
      state.sortColumn = column;
      state.sortDirection = 'ascending';
    }
    state.currentPage = 1;
    render();
  }

  filterInput.addEventListener('input', function () {
    state.filterText = filterInput.value;
    state.currentPage = 1;
    render();
  });

  prevButton.addEventListener('click', function () {
    if (state.currentPage > 1) {
      state.currentPage -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var data = getDerivedData();
    if (state.currentPage < data.totalPages) {
      state.currentPage += 1;
      render();
    }
  });

  headerButtons.name.addEventListener('click', function () { toggleSort('name'); });
  headerButtons.age.addEventListener('click', function () { toggleSort('age'); });
  headerButtons.city.addEventListener('click', function () { toggleSort('city'); });

  render();
})();
