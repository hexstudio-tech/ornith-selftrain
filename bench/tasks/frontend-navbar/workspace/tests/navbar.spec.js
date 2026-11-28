const { test, expect } = require('@playwright/test');
const AxeBuilder = require('@axe-core/playwright').default;

const LINKS = [['Home', '#home'], ['About', '#about'], ['Pricing', '#pricing'], ['Contact', '#contact']];
const axe = async (page) => (await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze()).violations.map((v) => v.id);

test.describe('mobile', () => {
  test.use({ viewport: { width: 375, height: 700 } });

  test('menu starts closed and toggles', async ({ page }) => {
    await page.goto('/index.html');
    const toggle = page.locator('#menu-toggle');
    await expect(toggle).toBeVisible();
    await expect(toggle).toHaveAccessibleName('Menu');
    await expect(toggle).toHaveAttribute('aria-controls', 'primary-nav');
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await expect(page.locator('#primary-nav')).toBeHidden();

    await toggle.click();
    await expect(toggle).toHaveAttribute('aria-expanded', 'true');
    const links = page.locator('#primary-nav a');
    await expect(links).toHaveCount(4);
    for (let i = 0; i < 4; i++) await expect(links.nth(i)).toBeVisible();
    const y0 = (await links.nth(0).boundingBox()).y;
    const y1 = (await links.nth(1).boundingBox()).y;
    expect(y1).toBeGreaterThan(y0 + 5);

    await toggle.click();
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await expect(page.locator('#primary-nav')).toBeHidden();
  });

  test('Escape closes the menu and returns focus', async ({ page }) => {
    await page.goto('/index.html');
    await page.locator('#menu-toggle').click();
    await page.locator('#primary-nav a').first().focus();
    await page.keyboard.press('Escape');
    await expect(page.locator('#menu-toggle')).toHaveAttribute('aria-expanded', 'false');
    await expect(page.locator('#primary-nav')).toBeHidden();
    await expect(page.locator('#menu-toggle')).toBeFocused();
  });

  test('no accessibility violations (closed and open)', async ({ page }) => {
    await page.goto('/index.html');
    expect(await axe(page)).toEqual([]);
    await page.locator('#menu-toggle').click();
    expect(await axe(page)).toEqual([]);
  });
});

test.describe('desktop', () => {
  test.use({ viewport: { width: 1280, height: 800 } });

  test('links in one row, toggle hidden', async ({ page }) => {
    await page.goto('/index.html');
    await expect(page.locator('#menu-toggle')).toBeHidden();
    await expect(page.locator('header nav[aria-label="Main"]')).toHaveCount(1);
    const links = page.locator('#primary-nav a');
    await expect(links).toHaveCount(4);
    const y = [];
    for (let i = 0; i < 4; i++) {
      await expect(links.nth(i)).toBeVisible();
      await expect(links.nth(i)).toHaveText(LINKS[i][0]);
      await expect(links.nth(i)).toHaveAttribute('href', LINKS[i][1]);
      y.push((await links.nth(i).boundingBox()).y);
    }
    expect(Math.max(...y) - Math.min(...y)).toBeLessThan(5);
    await expect(page.locator('main h1')).toHaveCount(1);
  });

  test('no accessibility violations', async ({ page }) => {
    await page.goto('/index.html');
    expect(await axe(page)).toEqual([]);
  });
});
