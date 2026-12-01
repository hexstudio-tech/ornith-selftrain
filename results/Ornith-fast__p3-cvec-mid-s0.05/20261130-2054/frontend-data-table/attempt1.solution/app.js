(function () {
  "use strict";

  const ROWS_PER_PAGE = 10;

  const state = {
    rows: window.PEOPLE.map((person, index) => ({ ...person, _index: index })),
    sortKey: null,
    sortDir: "ascending",
    filter: "",
    page: 1,
    total: 0,
    totalPages: 1,
  };

  const table = document.getElementById("people");
  const tbody = table.querySelector("tbody");
  const filterInput = document.getElementById("filter");
  const pageInfo = document.getElementById("page-info");
  const prevBtn = document.getElementById("prev");
  const nextBtn = document.getElementById("next");
  const thButtons = Array.from(table.querySelectorAll("thead th button"));

  function matchesFilter(person) {
    const q = state.filter.toLowerCase();
    return (
      person.name.toLowerCase().includes(q) ||
      person.city.toLowerCase().includes(q)
    );
  }

  function compare(a, b) {
    let result;
    if (state.sortKey === "age") {
      result = a.age - b.age;
    } else {
      result = a[state.sortKey].localeCompare(b[state.sortKey]);
    }
    return state.sortDir === "ascending" ? result : -result;
  }

  function computeSorted() {
    const filtered = state.rows.filter(matchesFilter);

    let sorted;
    if (state.sortKey) {
      sorted = filtered
        .map((person, order) => ({ person, order }))
        .sort((x, y) => {
          const c = compare(x.person, y.person);
          return c !== 0 ? c : x.order - y.order;
        })
        .map((x) => x.person);
    } else {
      sorted = filtered.map((p) => p.person);
    }

    state.total = sorted.length;
    state.totalPages = Math.max(1, Math.ceil(state.total / ROWS_PER_PAGE));
    if (state.page > state.totalPages) state.page = state.totalPages;
    return sorted;
  }

  function render() {
    const sorted = computeSorted();
    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageRows.length === 0) {
      const tr = document.createElement("tr");
      const td = document.createElement("td");
      td.colSpan = 3;
      td.textContent = "No results";
      tr.append(td);
      tbody.append(tr);
    } else {
      for (const person of pageRows) {
        const tr = document.createElement("tr");

        const name = document.createElement("td");
        name.textContent = person.name;

        const age = document.createElement("td");
        age.textContent = String(person.age);

        const city = document.createElement("td");
        city.textContent = person.city;

        tr.append(name, age, city);
        tbody.append(tr);
      }
    }

    pageInfo.textContent = `Page ${state.page} of ${state.totalPages}`;
    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= state.totalPages;

    thButtons.forEach((btn) => {
      const key = btn.getAttribute("data-sort");
      if (key === state.sortKey) {
        btn.setAttribute("aria-sort", state.sortDir);
        btn.dataset.arrow = state.sortDir === "ascending" ? "▲" : "▼";
      } else {
        btn.removeAttribute("aria-sort");
        btn.dataset.arrow = "▲▼";
      }
    });
  }

  function sort(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
    } else {
      state.sortKey = key;
      state.sortDir = "ascending";
    }
    state.page = 1;
    render();
  }

  thButtons.forEach((btn) => {
    btn.addEventListener("click", () => sort(btn.getAttribute("data-sort")));
  });

  let filterTimer;
  filterInput.addEventListener("input", () => {
    clearTimeout(filterTimer);
    filterTimer = setTimeout(() => {
      state.filter = filterInput.value.trim();
      state.page = 1;
      render();
    }, 0);
  });

  prevBtn.addEventListener("click", () => {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener("click", () => {
    if (state.page < state.totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
