const PEOPLE = window.PEOPLE || [];
const ROWS_PER_PAGE = 10;

const tbody = document.querySelector('#people tbody');
const filterInput = document.getElementById('filter');
const pageInfo = document.getElementById('page-info');
const prevButton = document.getElementById('prev');
const nextButton = document.getElementById('next');
const headerButtons = Array.prototype.slice.call(
  document.querySelectorAll('#people thead button')
);

const state = {
  sortKey: null,
  sortDirection: 'ascending',
  currentPage: 1
};

function getFiltered() {
  const text = filterInput.value.toLowerCase();
  if (!text) return PEOPLE.slice();
  return PEOPLE.filter(function (person) {
    return person.name.toLowerCase().includes(text) ||
           person.city.toLowerCase().includes(text);
  });
}

function getSorted(list) {
  const { sortKey, sortDirection } = state;
  const dir = sortDirection === 'descending' ? -1 : 1;

  // Keep the original order for equal values (stable sort) by using the
  // original index as a tiebreaker that never reverses with the direction.
  const indexed = list.map(function (person, index) {
    return { person: person, index: index };
  });

  indexed.sort(function (a, b) {
    let cmp;
    if (sortKey === 'age') {
      cmp = a.person.age - b.person.age;
    } else {
      cmp = a.person[sortKey].localeCompare(b.person[sortKey]);
    }
    return cmp !== 0 ? cmp * dir : a.index - b.index;
  });

  return indexed.map(function (entry) {
    return entry.person;
  });
}

function updateSortIndicators() {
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

function render() {
  const sorted = getSorted(getFiltered());
  const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

  if (state.currentPage > totalPages) state.currentPage = totalPages;
  if (state.currentPage < 1) state.currentPage = 1;

  pageInfo.textContent = 'Page ' + state.currentPage + ' of ' + totalPages;
  prevButton.disabled = state.currentPage <= 1;
  nextButton.disabled = state.currentPage >= totalPages;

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

  updateSortIndicators();
}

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

prevButton.addEventListener('click', function () {
  if (state.currentPage > 1) {
    state.currentPage -= 1;
    render();
  }
});

nextButton.addEventListener('click', function () {
  const sorted = getSorted(getFiltered());
  const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
  if (state.currentPage < totalPages) {
    state.currentPage += 1;
    render();
  }
});

filterInput.addEventListener('input', function () {
  state.currentPage = 1;
  render();
});

render();
