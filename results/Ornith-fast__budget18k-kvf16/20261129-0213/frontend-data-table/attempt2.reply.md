The root cause is clear: my `app.js` added `aria-label="Sort by Name"` to the header buttons, which **overrode their accessible name**. The tests look for `getByRole('button', { name: 'Name', exact: true })`, but the accessible name became `"Sort by Name"`, so every header-button click timed out (and the accessibility test never even got to run axe).

The requirement only mandates `aria-sort` on the `<th>` elements, not on the buttons. I'll drop the button `aria-label` so each button keeps its text as the accessible name, while keeping `aria-sort` on the `<th>`.

app.js
```javascript
(function () {
  'use strict';

  const PEOPLE = window.PEOPLE || [];
  const ROWS_PER_PAGE = 10;

  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevButton = document.getElementById('prev');
  const nextButton = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead th button'));

  let state = {
    page: 1,
    sortKey: null,   // 'name' | 'age' | 'city'
    sortDir: 'asc'   // 'asc' | 'desc'
  };

  // Tag each row with its original index so ties keep original order (stable sort).
  const indexed = PEOPLE.map((person, index) => ({ person, index }));

  function getFiltered() {
    const query = filterInput.value.trim().toLowerCase();
    if (!query) return indexed.slice();
    return indexed.filter(({ person }) =>
      person.name.toLowerCase().includes(query) ||
      person.city.toLowerCase().includes(query)
    );
  }

  function getSorted(rows) {
    if (!state.sortKey) return rows.slice();
    const key = state.sortKey;
    const dir = state.sortDir === 'asc' ? 1 : -1;
    return rows.slice().sort((a, b) => {
      let cmp;
      if (key === 'age') {
        cmp = a.person.age - b.person.age;
      } else {
        cmp = a.person[key].localeCompare(b.person[key]);
      }
      if (cmp !== 0) return cmp * dir;
      // Preserve original data order for equal values (stable sort).
      return a.index - b.index;
    });
  }

  function getTotalPages(count) {
    return count === 0 ? 1 : Math.ceil(count / ROWS_PER_PAGE);
  }

  function setAriaSort() {
    // aria-sort lives on the <th>; the button keeps its text as the accessible name.
    headerButtons.forEach((btn) => {
      const key = btn.getAttribute('data-sort');
      const th = btn.parentElement;
      if (key === state.sortKey) {
        th.setAttribute('aria-sort', state.sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    const sorted = getSorted(getFiltered());
    const totalPages = getTotalPages(sorted.length);

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.setAttribute('colspan', String(headerButtons.length));
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageRows.forEach(({ person }) => {
        const tr = document.createElement('tr');

        const tdName = document.createElement('td');
        tdName.textContent = person.name;

        const tdAge = document.createElement('td');
        tdAge.textContent = String(person.age);

        const tdCity = document.createElement('td');
        tdCity.textContent = person.city;

        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    prevButton.disabled = state.page <= 1;
    nextButton.disabled = state.page >= totalPages;

    setAriaSort();
  }

  function setSort(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === 'asc' ? 'desc' : 'asc';
    } else {
      state.sortKey = key;
      state.sortDir = 'asc';
    }
    state.page = 1;
    render();
  }

  headerButtons.forEach((btn) => {
    btn.addEventListener('click', () => setSort(btn.getAttribute('data-sort')));
  });

  prevButton.addEventListener('click', () => {
    if (!prevButton.disabled) {
      state.page -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', () => {
    if (!nextButton.disabled) {
      state.page += 1;
      render();
    }
  });

  filterInput.addEventListener('input', () => {
    state.page = 1;
    render();
  });

  render();
})();
```