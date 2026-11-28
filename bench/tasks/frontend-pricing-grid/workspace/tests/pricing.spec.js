const { test, expect } = require('@playwright/test');
const AxeBuilder = require('@axe-core/playwright').default;

const PLANS = ['Basic', 'Pro', 'Team'];
const boxes = async (page) => {
  const cards = page.locator('.pricing > .card');
  await expect(cards).toHaveCount(3);
  return Promise.all([0, 1, 2].map((i) => cards.nth(i).boundingBox()));
};

test('structure and content', async ({ page }) => {
  await page.goto('/index.html');
  await expect(page.locator('main h1')).toHaveText('Pricing');
  expect(await page.locator('.pricing').evaluate((el) => getComputedStyle(el).display)).toBe('grid');
  const cards = page.locator('.pricing > article.card');
  await expect(cards).toHaveCount(3);
  for (let i = 0; i < 3; i++) {
    const c = cards.nth(i);
    const slug = PLANS[i].toLowerCase();
    await expect(c.locator('h2')).toHaveText(PLANS[i]);
    await expect(c.locator('p.price')).toHaveCount(1);
    expect(await c.locator('ul > li').count()).toBeGreaterThanOrEqual(3);
    await expect(c.locator('a.cta')).toHaveAttribute('href', `#signup-${slug}`);
    await expect(c.locator('a.cta')).toHaveText(`Choose ${PLANS[i]}`);
  }
});

test('featured card', async ({ page }) => {
  await page.goto('/index.html');
  const cards = page.locator('.pricing > .card');
  await expect(cards.nth(1)).toHaveClass(/\bfeatured\b/);
  await expect(page.locator('.card.featured')).toHaveCount(1);
  await expect(cards.nth(1).locator('.badge')).toHaveText('Most popular');
  await expect(cards.nth(1).locator('.badge')).toBeVisible();
  const bw = (i) => cards.nth(i).evaluate((el) => parseFloat(getComputedStyle(el).borderTopWidth));
  expect(await bw(1)).toBeGreaterThanOrEqual(3);
  expect(await bw(0)).toBeLessThan(3);
  expect(await bw(2)).toBeLessThan(3);
});

test.describe('desktop 1280', () => {
  test.use({ viewport: { width: 1280, height: 900 } });
  test('three equal columns on one row', async ({ page }) => {
    await page.goto('/index.html');
    const b = await boxes(page);
    expect(Math.abs(b[0].y - b[1].y)).toBeLessThan(2);
    expect(Math.abs(b[1].y - b[2].y)).toBeLessThan(2);
    expect(b[0].x).toBeLessThan(b[1].x);
    expect(b[1].x).toBeLessThan(b[2].x);
    expect(Math.abs(b[0].width - b[1].width)).toBeLessThanOrEqual(2);
    expect(Math.abs(b[1].width - b[2].width)).toBeLessThanOrEqual(2);
    expect(Math.abs(b[0].height - b[1].height)).toBeLessThanOrEqual(2);
    expect(Math.abs(b[1].height - b[2].height)).toBeLessThanOrEqual(2);
  });
  test('cta touch target', async ({ page }) => {
    await page.goto('/index.html');
    const ctas = page.locator('.cta');
    for (let i = 0; i < 3; i++) {
      const bb = await ctas.nth(i).boundingBox();
      expect(bb.height).toBeGreaterThanOrEqual(44);
      expect(bb.width).toBeGreaterThanOrEqual(44);
    }
  });
  test('no accessibility violations', async ({ page }) => {
    await page.goto('/index.html');
    const r = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(r.violations.map((v) => v.id)).toEqual([]);
  });
});

test.describe('tablet 800', () => {
  test.use({ viewport: { width: 800, height: 1000 } });
  test('two columns', async ({ page }) => {
    await page.goto('/index.html');
    const b = await boxes(page);
    expect(Math.abs(b[0].y - b[1].y)).toBeLessThan(2);
    expect(b[1].x).toBeGreaterThan(b[0].x);
    expect(b[2].y).toBeGreaterThan(b[0].y + b[0].height - 1);
  });
});

test.describe('mobile 375', () => {
  test.use({ viewport: { width: 375, height: 800 } });
  test('one column', async ({ page }) => {
    await page.goto('/index.html');
    const b = await boxes(page);
    const w = (await page.locator('.pricing').boundingBox()).width;
    expect(b[1].y).toBeGreaterThan(b[0].y + b[0].height - 1);
    expect(b[2].y).toBeGreaterThan(b[1].y + b[1].height - 1);
    for (const x of b) expect(x.width).toBeGreaterThanOrEqual(0.9 * w);
  });
});

test.describe('narrow 320', () => {
  test.use({ viewport: { width: 320, height: 800 } });
  test('no horizontal scroll', async ({ page }) => {
    await page.goto('/index.html');
    await expect(page.locator('.pricing > .card')).toHaveCount(3);
    const [sw, cw] = await page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
    expect(sw).toBeLessThanOrEqual(cw);
  });
});
