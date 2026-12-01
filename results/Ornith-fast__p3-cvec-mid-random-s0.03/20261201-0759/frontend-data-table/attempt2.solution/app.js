(function () {
  'use strict';

  const PEOPLE = (window.PEOPLE && window.PEOPLE.length) ? window.PEOPLE : [];
  const ROWS_PER_PAGE = 10;

  const state = {
    sortKey: null,
    sortDirection: 'ascending',
    currentPage: 1
  };

  function render() {
    const tbody = document.querySelector('#people tbody');
    if (!tbody) return;

    const filterInput = document.getElementById('filter');
    const pageInfo = document.getElementById('page-info');
    const prevButton = document.getElementById('prev');
    const nextButton = document.getElementById('next');
    const headerButtons = Array.prototype.slice.call(
      document.querySelectorAll('#people thead button')
    );

    // 1. Filter
    const text = (filterInput.value || '').toLowerCase();
    let list = PEOPLE.slice();
    if (text) {
      list = list.filter(function (person) {
        return person.name.toLowerCase().includes(text) ||
               person.city.toLowerCase().includes(text);
      });
    }

    // 2. Sort (stable via original index tiebreaker)
    const dir = state.sortDirection === 'descending' ? -1 : 1;
    const indexed = list.map(function (person, index) {
      return { person: person, index: index };
    });
    indexed.sort(function (a, b) {
      let cmp;
      if (state.sortKey === 'age') {
        cmp = a.person.age - b.person.age;
      } else {
        cmp = a.person[state.sortKey].localeCompare(b.person[state.sortKey]);
      }
      return cmp !== 0 ? cmp * dir : a.index - b.index;
    });
    const sorted = indexed.map(function (entry) {
      return entry.person;
    });

    // 3. Pagination
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.currentPage > totalPages) state.currentPage = totalPages;
    if (state.currentPage < 1) state.currentPage = 1;

    if (pageInfo) pageInfo.textContent = 'Page ' + state.currentPage + ' of ' + totalPages;
    if (prevButton) prevButton.disabled = state.currentPage <= 1;
    if (nextButton) nextButton.disabled = state.currentPage >= totalPages;

    // 4. Render rows
    tbody.innerHTML = '';

    if (sorted.length === 0) {
      const row = document.createElement('tr');
      const cell = document.createElement('td');
      cell.setAttribute('colspan', '3');
      cell.textContent = 'No results';
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      const start = (state.currentPage - 1) * ROWS_PER_PAGE;
      const end = Math.min(start + ROWS_PER_PAGE, sorted.length);
      for (let i = start; i < end; i++) {
        const person = sorted[i];
        const row = document.createElement('tr');

        const nameCell = document.createElement('td');
        nameCell.textContent = person.name;
        row.appendChild(nameCell);

        const ageCell = document.createElement('td');
        ageCell.textContent = String(person.age);
        row.appendChild(ageCell);

        const cityCell = document.createElement('td');
        cityCell.textContent = person.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      }
    }

    // 5. aria-sort indicators
    headerButtons.forEach(function (button) {
      const th = button.parentNode;
      const col = button.getAttribute('data-sort');
      if (col === state.sortKey) {
        th.setAttribute('aria-sort', state.sortDirection);
      } else {
        th.removeAttribute('aria-sort');
      }
    });
  }

  function init() {
    const headerButtons = Array.prototype.slice.call(
      document.querySelectorAll('#people thead button')
    );

    headerButtons.forEach(function (button) {
      button.addEventListener('click', function () {
        const col = button.getAttribute('data-sort');
        if (state.sortKey === col) {
          state.sortDirection =
            state.sortDirection === 'ascending' ? 'descending' : 'ascending';
        } else {
          state.sortKey = col;
          state.sortDirection = 'ascending';
        }
        state.currentPage = 1;
        render();
      });
    });

    const prevButton = document.getElementById('prev');
    const nextButton = document.getElementById('next');
    const filterInput = document.getElementById('filter');

    if (prevButton) {
      prevButton.addEventListener('click', function () {
        if (state.currentPage > 1) {
          state.currentPage -= 1;
          render();
        }
      });
    }

    if (nextButton) {
      nextButton.addEventListener('click', function () {
        const totalPages = Math.max(1, Math.ceil(
          PEOPLE.length / ROWS_PER_PAGE
        ));
        if (state.currentPage < totalPages) {
          state.currentPage += 1;
          render();
        }
      });
    }

    if (filterInput) {
      filterInput.addEventListener('input', function () {
        state.currentPage = 1;
        render();
      });
    }

    render();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
