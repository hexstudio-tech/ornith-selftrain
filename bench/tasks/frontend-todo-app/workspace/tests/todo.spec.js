const { test, expect } = require('@playwright/test');
const AxeBuilder = require('@axe-core/playwright').default;

async function add(page, text) {
  await page.locator('#new-todo').fill(text);
  await page.locator('#new-todo').press('Enter');
}

test.beforeEach(async ({ page }) => {
  await page.goto('/index.html');
  await page.evaluate(() => localStorage.clear());
  await page.reload();
});

test('add items, trim, ignore empty, clear input', async ({ page }) => {
  await expect(page.locator('#todo-form button[type="submit"], #todo-form button:not([type])')).toHaveText('Add');
  await add(page, '  Buy milk  ');
  await add(page, '   ');
  await page.locator('#new-todo').fill('Walk dog');
  await page.locator('#todo-form').getByRole('button', { name: 'Add' }).click();
  const items = page.locator('#todo-list > li');
  await expect(items).toHaveCount(2);
  await expect(items.nth(0).locator('.text')).toHaveText('Buy milk');
  await expect(items.nth(1).locator('.text')).toHaveText('Walk dog');
  await expect(page.locator('#new-todo')).toHaveValue('');
  await expect(page.locator('#count')).toHaveText('2 items left');
});

test('toggle, count and delete', async ({ page }) => {
  await add(page, 'A');
  await add(page, 'B');
  await page.getByRole('checkbox', { name: 'A', exact: true }).check();
  await expect(page.locator('#todo-list > li').nth(0)).toHaveClass(/\bcompleted\b/);
  await expect(page.locator('#count')).toHaveText('1 item left');
  await page.getByRole('checkbox', { name: 'A', exact: true }).uncheck();
  await expect(page.locator('#todo-list > li').nth(0)).not.toHaveClass(/\bcompleted\b/);
  await expect(page.locator('#count')).toHaveText('2 items left');
  await page.getByRole('button', { name: 'Delete B', exact: true }).click();
  await expect(page.locator('#todo-list > li')).toHaveCount(1);
  await page.getByRole('button', { name: 'Delete A', exact: true }).click();
  await expect(page.locator('#count')).toHaveText('0 items left');
});

test('filters with aria-pressed', async ({ page }) => {
  await add(page, 'A');
  await add(page, 'B');
  await add(page, 'C');
  await page.getByRole('checkbox', { name: 'B', exact: true }).check();
  const btn = (f) => page.locator(`#filters button[data-filter="${f}"]`);
  await expect(btn('all')).toHaveAttribute('aria-pressed', 'true');
  await expect(btn('active')).toHaveAttribute('aria-pressed', 'false');

  await btn('active').click();
  await expect(btn('active')).toHaveAttribute('aria-pressed', 'true');
  await expect(btn('all')).toHaveAttribute('aria-pressed', 'false');
  await expect(page.locator('#todo-list > li:visible .text')).toHaveText(['A', 'C']);

  await btn('completed').click();
  await expect(page.locator('#todo-list > li:visible .text')).toHaveText(['B']);
  await expect(page.locator('#filters button[aria-pressed="true"]')).toHaveCount(1);

  await btn('all').click();
  await expect(page.locator('#todo-list > li:visible')).toHaveCount(3);
});

test('clear completed', async ({ page }) => {
  await add(page, 'A');
  await add(page, 'B');
  await add(page, 'C');
  await page.getByRole('checkbox', { name: 'A', exact: true }).check();
  await page.getByRole('checkbox', { name: 'C', exact: true }).check();
  await page.locator('#clear-completed').click();
  await expect(page.locator('#todo-list > li .text')).toHaveText(['B']);
  await expect(page.locator('#count')).toHaveText('1 item left');
});

test('persists to localStorage and restores on reload', async ({ page }) => {
  await add(page, 'Keep me');
  await add(page, 'Done one');
  await page.getByRole('checkbox', { name: 'Done one', exact: true }).check();
  const stored = await page.evaluate(() => JSON.parse(localStorage.getItem('todos')));
  expect(stored).toEqual([{ text: 'Keep me', done: false }, { text: 'Done one', done: true }]);

  await page.evaluate(() => localStorage.setItem('todos', JSON.stringify([{ text: 'From storage', done: true }, { text: 'Second', done: false }])));
  await page.reload();
  await expect(page.locator('#todo-list > li .text')).toHaveText(['From storage', 'Second']);
  await expect(page.getByRole('checkbox', { name: 'From storage', exact: true })).toBeChecked();
  await expect(page.locator('#todo-list > li').nth(0)).toHaveClass(/\bcompleted\b/);
  await expect(page.locator('#count')).toHaveText('1 item left');
});

test('no accessibility violations', async ({ page }) => {
  await add(page, 'A');
  await page.getByRole('checkbox', { name: 'A', exact: true }).check();
  const r = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
  expect(r.violations.map((v) => v.id)).toEqual([]);
});
