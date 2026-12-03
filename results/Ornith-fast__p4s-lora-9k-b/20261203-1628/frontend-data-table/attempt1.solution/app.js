(() => {
  'use strict';

  const data = window.PEOPLE || [];
  const ROWS_PER_PAGE = 10;

  const tbody = document.querySelector('#people tbody');
  const filterInput = document.querySelector('#filter');
  const pageInfo = document.querySelector('#page-info');
  const prevBtn = document.querySelector('#prev');
  const nextBtn = document.querySelector('#next');
  const headerButtons = Array.from(document.querySelectorAll('#people thead button'));

  let currentPage = 1;
  let sortKey = null;
  let sortDir = 'ascending';

  // Preserve original order for stable sorting.
  const indexed = data.map((item, index) => ({ item, index }));

  function getFiltered() {
    const query = filterInput.value.trim().toLowerCase();
    if (!query) return indexed.slice();
    return indexed.filter(({ item }) =>
      item.name.toLowerCase().includes(query) ||
      item.city.toLowerCase().includes(query)
    );
  }

  function getSorted(list) {
    if (!sortKey) return list.slice();
    const direction = sortDir === 'ascending' ? 1 : -1;
    return list
      .slice()
      .sort((a, b) => {
        let cmp;
        if (sortKey === 'age') {
          cmp = a.item.age - b.item.age;
        } else {
          cmp = a.item[sortKey].localeCompare(b.item[sortKey]);
        }
        // Stable: keep original order for equal values.
        return cmp !== 0 ? cmp * direction : a.index - b.index;
      });
  }

  function applyAriaSort() {
    headerButtons.forEach((button) => {
      const th = button.parentElement;
      if (button.getAttribute('data-sort') === sortKey) {
        th.setAttribute('aria-sort', sortDir);
      } else {
        th.removeAttribute('aria-sort');
      }
    });
  }

  function render() {
    const sorted = getSorted(getFiltered());
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (currentPage > totalPages) currentPage = totalPages;

    tbody.innerHTML = '';

    if (sorted.length === 0) {
      const row = document.createElement('tr');
      const cell = document.createElement('td');
      cell.colSpan = 3;
      cell.textContent = 'No results';
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      const start = (currentPage - 1) * ROWS_PER_PAGE;
      const pageItems = sorted.slice(start, start + ROWS_PER_PAGE);
      for (const { item } of pageItems) {
        const row = document.createElement('tr');

        const nameCell = document.createElement('td');
        nameCell.textContent = item.name;
        row.appendChild(nameCell);

        const ageCell = document.createElement('td');
        ageCell.textContent = String(item.age);
        row.appendChild(ageCell);

        const cityCell = document.createElement('td');
        cityCell.textContent = item.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      }
    }

    pageInfo.textContent = `Page ${currentPage} of ${totalPages}`;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;

    applyAriaSort();
  }

  function goToPage(page) {
    const sorted = getSorted(getFiltered());
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    currentPage = Math.min(Math.max(1, page), totalPages);
    render();
  }

  prevBtn.addEventListener('click', () => goToPage(currentPage - 1));
  nextBtn.addEventListener('click', () => goToPage(currentPage + 1));

  filterInput.addEventListener('input', () => {
    currentPage = 1;
    render();
  });

  headerButtons.forEach((button) => {
    button.addEventListener('click', () => {
      const key = button.getAttribute('data-sort');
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

  render();
})();
