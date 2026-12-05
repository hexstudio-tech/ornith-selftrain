const { test, expect } = require('@playwright/test');
const AxeBuilder = require('@axe-core/playwright').default;

const NAMES = ['general', 'privacy', 'notifications', 'advanced'];
const LABELS = ['General', 'Privacy', 'Notifications', 'Advanced'];
const tab = (page, n) => page.locator(`#tab-${n}`);

async function expectSelected(page, name) {
  for (const n of NAMES) {
    const on = n === name;
    await expect(tab(page, n)).toHaveAttribute('aria-selected', String(on));
    await expect(tab(page, n)).toHaveAttribute('tabindex', on ? '0' : '-1');
    const panel = page.locator(`#panel-${n}`);
    if (on) {
      await expect(panel).toBeVisible();
      await expect(panel).not.toHaveAttribute('hidden', /.*/);
    } else {
      await expect(panel).toBeHidden();
      await expect(panel).toHaveAttribute('hidden', /.*/);
    }
  }
}

async function noViolations(page) {
  const r = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
  expect(r.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`)).toEqual([]);
}

test('structure and relations', async ({ page }) => {
  await page.goto('/index.html');
  await expect(page.locator('main h1')).toHaveText('Settings');
  const list = page.getByRole('tablist', { name: 'Settings sections' });
  await expect(list).toHaveCount(1);
  const tabs = list.getByRole('tab');
  await expect(tabs).toHaveText(LABELS);
  for (const [i, n] of NAMES.entries()) {
    await expect(tab(page, n)).toHaveJSProperty('tagName', 'BUTTON');
    await expect(tab(page, n)).toHaveAttribute('aria-controls', `panel-${n}`);
    const panel = page.locator(`section#panel-${n}[role="tabpanel"]`);
    await expect(panel).toHaveCount(1);
    await expect(panel).toHaveAttribute('aria-labelledby', `tab-${n}`);
    await expect(panel).toHaveAttribute('tabindex', '0');
    await expect(panel.locator('h2')).toHaveText(LABELS[i]);
    await expect(panel.locator('p').first()).toHaveCount(1);
  }
  await expect(tab(page, 'notifications')).toHaveAttribute('aria-disabled', 'true');
  await expectSelected(page, 'general');
});

test('clicking', async ({ page }) => {
  await page.goto('/index.html');
  await tab(page, 'advanced').click();
  await expectSelected(page, 'advanced');
  await expect(page).toHaveURL(/#advanced$/);
  await tab(page, 'notifications').click({ force: true });
  await expectSelected(page, 'advanced');
  await expect(page).toHaveURL(/#advanced$/);
  await tab(page, 'privacy').click();
  await expectSelected(page, 'privacy');
  await expect(page).toHaveURL(/#privacy$/);
});

test('arrow keys wrap and skip the disabled tab', async ({ page }) => {
  await page.goto('/index.html');
  await tab(page, 'general').focus();
  const steps = [
    ['ArrowRight', 'privacy'], ['ArrowRight', 'advanced'], ['ArrowRight', 'general'],
    ['ArrowLeft', 'advanced'], ['ArrowLeft', 'privacy'], ['ArrowLeft', 'general'],
  ];
  for (const [key, name] of steps) {
    await page.keyboard.press(key);
    await expectSelected(page, name);
    await expect(tab(page, name)).toBeFocused();
  }
});

test('Home and End', async ({ page }) => {
  await page.goto('/index.html#privacy');
  await tab(page, 'privacy').focus();
  await page.keyboard.press('End');
  await expectSelected(page, 'advanced');
  await expect(tab(page, 'advanced')).toBeFocused();
  await page.keyboard.press('Home');
  await expectSelected(page, 'general');
  await expect(tab(page, 'general')).toBeFocused();
});

test('Tab moves from the selected tab to its panel', async ({ page }) => {
  await page.goto('/index.html');
  await tab(page, 'privacy').click();
  await page.keyboard.press('Tab');
  await expect(page.locator('#panel-privacy')).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(tab(page, 'privacy')).toBeFocused();
});

test('the hash chooses the first tab', async ({ page }) => {
  for (const [hash, name] of [['#privacy', 'privacy'], ['#advanced', 'advanced'], ['#general', 'general'],
    ['#notifications', 'general'], ['#nope', 'general']]) {
    await page.goto(`/index.html${hash}`);
    await page.reload();
    await expectSelected(page, name);
  }
});

test('changing tabs adds no history entries', async ({ page }) => {
  await page.goto('/index.html');
  const before = await page.evaluate(() => history.length);
  await tab(page, 'privacy').click();
  await tab(page, 'advanced').click();
  await tab(page, 'advanced').press('ArrowLeft');
  expect(await page.evaluate(() => history.length)).toBe(before);
  await expect(page).toHaveURL(/#privacy$/);
});

test('no accessibility violations on any tab', async ({ page }) => {
  for (const name of ['general', 'privacy', 'advanced']) {
    await page.goto(`/index.html#${name}`);
    await page.reload();
    await noViolations(page);
  }
});

test('the selected tab looks different', async ({ page }) => {
  await page.goto('/index.html');
  const look = (n) => tab(page, n).evaluate((el) => {
    const s = getComputedStyle(el);
    return [s.backgroundColor, s.color, s.fontWeight, s.borderTopColor, s.borderBottomColor, s.textDecorationLine].join('|');
  });
  expect(await look('general')).not.toBe(await look('privacy'));
});
