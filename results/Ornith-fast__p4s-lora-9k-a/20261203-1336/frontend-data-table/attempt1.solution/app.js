(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;
  const PEOPLE = window.PEOPLE || [];

  // State
  let currentPage = 1;
  let sortColumn = null;
  let sortDirection = 'ascending';

  // DOM references
  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevButton = document.getElementById('prev');
  const nextButton = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead button'));

  function getFilteredData() {
    const text = filterInput.value.toLowerCase();
    if (!text) {
      return PEOPLE.map(function (person, index) {
        return { person: person, index: index };
      });
    }
    return PEOPLE.filter(function (person) {
      const name = person.name.toLowerCase();
      const city = person.city.toLowerCase();
      return name.includes(text) || city.includes(text);
    }).map(function (person, index) {
      return { person: person, index: index };
    });
  }

  function getSortedData(filtered) {
    if (!sortColumn) {
      return filtered;
    }
    const direction = sortDirection === 'ascending' ? 1 : -1;
    return filtered.slice().sort(function (a, b) {
      let comparison;
      if (sortColumn === 'age') {
        comparison = a.person.age - b.person.age;
      } else {
        comparison = a.person[sortColumn].localeCompare(b.person[sortColumn]);
      }
      if (comparison !== 0) {
        return comparison * direction;
      }
      // Stable sort: preserve original data order for equal values.
      return a.index - b.index;
    });
  }

  function updateAriaSort() {
    headerButtons.forEach(function (button) {
      const column = button.getAttribute('data-sort');
      const th = button.parentElement;
      if (column === sortColumn) {
        th.setAttribute('aria-sort', sortDirection);
      } else {
        th.removeAttribute('aria-sort');
      }
    });
  }

  function render() {
    const filtered = getFilteredData();
    const sorted = getSortedData(filtered);
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

    // Keep the current page within valid bounds.
    if (currentPage > totalPages) {
      currentPage = totalPages;
    }
    if (currentPage < 1) {
      currentPage = 1;
    }

    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const pageData = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageData.length === 0) {
      const row = document.createElement('tr');
      const cell = document.createElement('td');
      cell.setAttribute('colspan', '3');
      cell.textContent = 'No results';
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      pageData.forEach(function (entry) {
        const person = entry.person;
        const row = document.createElement('tr');

        const nameCell = document.createElement('td');
        nameCell.textContent = person.name;

        const ageCell = document.createElement('td');
        ageCell.textContent = String(person.age);

        const cityCell = document.createElement('td');
        cityCell.textContent = person.city;

        row.appendChild(nameCell);
        row.appendChild(ageCell);
        row.appendChild(cityCell);
        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;

    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= totalPages;

    updateAriaSort();
  }

  function toggleSort(column) {
    if (sortColumn === column) {
      sortDirection = sortDirection === 'ascending' ? 'descending' : 'ascending';
    } else {
      sortColumn = column;
      sortDirection = 'ascending';
    }
    currentPage = 1;
    render();
  }

  function handleFilter() {
    currentPage = 1;
    render();
  }

  function goToPage(page) {
    currentPage = page;
    render();
  }

  headerButtons.forEach(function (button) {
    button.addEventListener('click', function () {
      toggleSort(button.getAttribute('data-sort'));
    });
  });

  filterInput.addEventListener('input', handleFilter);
  prevButton.addEventListener('click', function () {
    goToPage(currentPage - 1);
  });
  nextButton.addEventListener('click', function () {
    goToPage(currentPage + 1);
  });

  render();
})();
