(function () {
  'use strict';

  var PEOPLE = window.PEOPLE;
  var ROWS_PER_PAGE = 10;

  // State
  var currentPage = 1;
  var sortKey = null;        // 'name' | 'age' | 'city' | null
  var sortDirection = 'asc'; // 'asc' | 'desc'
  var filterText = '';

  // Elements
  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.from(table.querySelectorAll('thead th button'));

  function getFilteredData() {
    var term = filterText.toLowerCase();
    return PEOPLE
      .filter(function (person, index) {
        var matches = filterText === '' ||
          person.name.toLowerCase().includes(term) ||
          person.city.toLowerCase().includes(term);
        return matches ? { person: person, originalIndex: index } : null;
      })
      .filter(function (item) { return item !== null; });
  }

  function compare(a, b) {
    var result;
    if (sortKey === 'age') {
      result = a.person.age - b.person.age;
    } else {
      result = a.person[sortKey].localeCompare(b.person[sortKey]);
    }
    return sortDirection === 'asc' ? result : -result;
  }

  function getSortedData() {
    var data = getFilteredData();
    if (sortKey) {
      data = data.slice().sort(function (x, y) {
        var c = compare(x, y);
        return c !== 0 ? c : x.originalIndex - y.originalIndex;
      });
    }
    return data;
  }

  function renderRows(items) {
    tbody.innerHTML = '';
    if (items.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.colSpan = 3;
      emptyCell.textContent = 'No results';
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
      return;
    }
    items.forEach(function (entry) {
      var person = entry.person;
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
    });
  }

  function render() {
    var data = getSortedData();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageItems = data.slice(start, start + ROWS_PER_PAGE);

    renderRows(pageItems);

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;
    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= totalPages;

    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var key = btn.getAttribute('data-sort');
      if (key === sortKey) {
        th.setAttribute('aria-sort', sortDirection === 'asc' ? 'ascending' : 'descending');
      } else {
        th.removeAttribute('aria-sort');
      }
    });
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDirection = sortDirection === 'asc' ? 'desc' : 'asc';
      } else {
        sortKey = key;
        sortDirection = 'asc';
      }
      currentPage = 1;
      render();
    });
  });

  filterInput.addEventListener('input', function () {
    filterText = filterInput.value;
    currentPage = 1;
    render();
  });

  prevButton.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(getSortedData().length / ROWS_PER_PAGE));
    if (currentPage < totalPages) {
      currentPage += 1;
      render();
    }
  });

  render();
})();
