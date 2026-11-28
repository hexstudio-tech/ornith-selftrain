const { test, expect } = require('@playwright/test');
const AxeBuilder = require('@axe-core/playwright').default;

const FIELDS = ['name', 'email', 'password', 'confirm'];
const submit = (page) => page.getByRole('button', { name: 'Create account' }).click();
async function fill(page, v) {
  for (const f of FIELDS) await page.locator(`#${f}`).fill(v[f] ?? '');
}
async function expectInvalid(page, field, invalid) {
  const input = page.locator(`#${field}`);
  const err = page.locator(`#${field}-error`);
  if (invalid) {
    await expect(input).toHaveAttribute('aria-invalid', 'true');
    await expect(err).not.toHaveText('');
  } else {
    await expect(input).not.toHaveAttribute('aria-invalid', 'true');
    await expect(err).toHaveText('');
  }
}

test.beforeEach(async ({ page }) => page.goto('/index.html'));

test('labels, describedby and initial state', async ({ page }) => {
  await expect(page.getByLabel('Full name', { exact: true })).toHaveAttribute('id', 'name');
  await expect(page.getByLabel('Email', { exact: true })).toHaveAttribute('id', 'email');
  await expect(page.getByLabel('Password', { exact: true })).toHaveAttribute('id', 'password');
  await expect(page.getByLabel('Confirm password', { exact: true })).toHaveAttribute('id', 'confirm');
  for (const f of FIELDS) {
    const ids = (await page.locator(`#${f}`).getAttribute('aria-describedby')) || '';
    expect(ids.split(/\s+/)).toContain(`${f}-error`);
    await expect(page.locator(`p#${f}-error`)).toHaveCount(1);
  }
  await expect(page.locator('#signup')).toHaveAttribute('novalidate', '');
  await expect(page.locator('#success')).toBeHidden();
});

test('empty submit marks all invalid and focuses name', async ({ page }) => {
  await submit(page);
  for (const f of FIELDS) await expectInvalid(page, f, true);
  await expect(page.locator('#name')).toBeFocused();
  await expect(page.locator('#success')).toBeHidden();
});

test('each rule individually', async ({ page }) => {
  const good = { name: 'Ada', email: 'ada@example.com', password: 'secret123', confirm: 'secret123' };
  const cases = [
    [{ ...good, name: '   ' }, 'name'],
    [{ ...good, email: 'ada@example' }, 'email'],
    [{ ...good, email: 'ada example@x.io' }, 'email'],
    [{ ...good, password: 'short1', confirm: 'short1' }, 'password'],
    [{ ...good, password: 'longenough', confirm: 'longenough' }, 'password'],
    [{ ...good, confirm: 'secret124' }, 'confirm'],
  ];
  for (const [values, bad] of cases) {
    await fill(page, values);
    await submit(page);
    for (const f of FIELDS) await expectInvalid(page, f, f === bad);
    await expect(page.locator(`#${bad}`)).toBeFocused();
    await expect(page.locator('#success')).toBeHidden();
  }
});

test('focus goes to first invalid field', async ({ page }) => {
  await fill(page, { name: 'Ada', email: 'bad', password: 'x', confirm: 'y' });
  await submit(page);
  await expect(page.locator('#email')).toBeFocused();
});

test('errors clear after correction and success shows', async ({ page }) => {
  await submit(page);
  await fill(page, { name: '  Ada Lovelace ', email: 'ada@example.com', password: 'engine1843', confirm: 'engine1843' });
  await submit(page);
  await expect(page.locator('#signup')).toBeHidden();
  const ok = page.locator('#success');
  await expect(ok).toBeVisible();
  await expect(ok).toHaveAttribute('role', 'status');
  await expect(ok).toHaveText('Welcome, Ada Lovelace!');
  expect(page.url()).toMatch(/\/index\.html$/);
});

test('no accessibility violations, with errors shown', async ({ page }) => {
  await submit(page);
  const r = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
  expect(r.violations.map((v) => v.id)).toEqual([]);
});
