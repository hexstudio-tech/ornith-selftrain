const { test, expect } = require('@playwright/test');
const AxeBuilder = require('@axe-core/playwright').default;

const rows = (page) => page.locator('#people tbody tr');
const people = (page) => page.evaluate(() => window.PEOPLE.map((p) => ({ ...p })));
async function expectRows(page, list) {
  await expect(rows(page)).toHaveCount(list.length);
  const got = await rows(page).evaluateAll((trs) => trs.map((tr) => [...tr.querySelectorAll('td')].map((td) => td.textContent.trim())));
  expect(got).toEqual(list.map((p) => [p.name, String(p.age), p.city]));
}
const header = (page, name) => page.locator('#people thead th').filter({ has: page.getByRole('button', { name, exact: true }) });

test.beforeEach(async ({ page }) => page.goto('/index.html'));

test('structure and first page', async ({ page }) => {
  await expect(page.locator('#people caption')).toHaveCount(1);
  const ths = page.locator('#people thead th[scope="col"]');
  await expect(ths).toHaveCount(3);
  await expect(ths.locator('button')).toHaveText(['Name', 'Age', 'City']);
  await expect(page.getByLabel('Filter', { exact: true })).toHaveAttribute('id', 'filter');
  const data = await people(page);
  expect(data.length).toBe(25);
  await expectRows(page, data.slice(0, 10));
  await expect(page.locator('#page-info')).toHaveText('Page 1 of 3');
  await expect(page.locator('#prev')).toBeDisabled();
  await expect(page.locator('#next')).toBeEnabled();
});

test('pagination', async ({ page }) => {
  const data = await people(page);
  await page.locator('#next').click();
  await expectRows(page, data.slice(10, 20));
  await expect(page.locator('#page-info')).toHaveText('Page 2 of 3');
  await page.locator('#next').click();
  await expectRows(page, data.slice(20));
  await expect(page.locator('#next')).toBeDisabled();
  await page.locator('#prev').click();
  await expect(page.locator('#page-info')).toHaveText('Page 2 of 3');
});

test('sort by age numeric asc/desc with aria-sort', async ({ page }) => {
  const data = await people(page);
  await page.locator('#next').click();
  await page.getByRole('button', { name: 'Age', exact: true }).click();
  const asc = [...data].sort((a, b) => a.age - b.age);
  await expectRows(page, asc.slice(0, 10));
  await expect(page.locator('#page-info')).toHaveText('Page 1 of 3');
  await expect(header(page, 'Age')).toHaveAttribute('aria-sort', 'ascending');
  for (const n of ['Name', 'City']) expect(['none', null]).toContain(await header(page, n).getAttribute('aria-sort'));
  await page.getByRole('button', { name: 'Age', exact: true }).click();
  await expectRows(page, [...asc].reverse().slice(0, 10));
  await expect(header(page, 'Age')).toHaveAttribute('aria-sort', 'descending');
});

test('sort by city is stable, then switch to name', async ({ page }) => {
  const data = await people(page);
  await page.getByRole('button', { name: 'City', exact: true }).click();
  const byCity = data.map((p, i) => [p, i]).sort((a, b) => a[0].city.localeCompare(b[0].city) || a[1] - b[1]).map((x) => x[0]);
  await expectRows(page, byCity.slice(0, 10));
  await page.getByRole('button', { name: 'Name', exact: true }).click();
  await expectRows(page, [...data].sort((a, b) => a.name.localeCompare(b.name)).slice(0, 10));
  await expect(header(page, 'Name')).toHaveAttribute('aria-sort', 'ascending');
  expect(['none', null]).toContain(await header(page, 'City').getAttribute('aria-sort'));
});

test('filter by name or city, keeps sort, resets page', async ({ page }) => {
  const data = await people(page);
  await page.locator('#next').click();
  await page.locator('#filter').fill('ROME');
  const rome = data.filter((p) => p.name.toLowerCase().includes('rome') || p.city.toLowerCase().includes('rome'));
  expect(rome.length).toBeGreaterThan(0);
  await expectRows(page, rome.slice(0, 10));
  await expect(page.locator('#page-info')).toHaveText(`Page 1 of ${Math.max(1, Math.ceil(rome.length / 10))}`);

  await page.getByRole('button', { name: 'Age', exact: true }).click();
  await page.getByRole('button', { name: 'Age', exact: true }).click();
  await page.locator('#filter').fill('an');
  const an = data.filter((p) => p.name.toLowerCase().includes('an') || p.city.toLowerCase().includes('an'))
    .sort((a, b) => b.age - a.age);
  await expectRows(page, an.slice(0, 10));
  await expect(page.locator('#page-info')).toHaveText(`Page 1 of ${Math.ceil(an.length / 10)}`);
});

test('no results', async ({ page }) => {
  await page.locator('#filter').fill('zzzz');
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).first()).toHaveText('No results');
  await expect(page.locator('#page-info')).toHaveText('Page 1 of 1');
  await expect(page.locator('#prev')).toBeDisabled();
  await expect(page.locator('#next')).toBeDisabled();
});

test('no accessibility violations', async ({ page }) => {
  await page.getByRole('button', { name: 'Name', exact: true }).click();
  const r = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
  expect(r.violations.map((v) => v.id)).toEqual([]);
});
