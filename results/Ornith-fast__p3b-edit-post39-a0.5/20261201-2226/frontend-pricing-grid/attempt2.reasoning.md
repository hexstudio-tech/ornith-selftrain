The test failure is:

```
[3/8] tests/pricing.spec.js:43:3 › desktop 1280 › three equal columns on one row

    Error: expect(received).toBeLessThan(expected)
    Expected: < 2
    Received:   421.5
      45 |     const b = await boxes(page);
      46 |     expect(Math.abs(b[0].y - b[1].y)).toBeLessThan(2);
    > 47 |     expect(Math.abs(b[1].y - b[2].y)).toBeLessThan(2);
```

So the test checks that all three cards have the same top y position (b[0].y, b[1].y, b[2].y). b[0].y and b[1].y are within 2px, but b[2].y is 421.5px off from b[1].y.

Wait, this means the third card (Team) is positioned much lower than the first two. This is because in the tablet breakpoint (640px to 1023px), I have:

```css
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
  .pricing > .card:nth-child(3) {
    grid-column: 1 / -1;
  }
}

@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
}
```

The problem is that the media query `min-width: 1024px` only sets `grid-template-columns`, but doesn't remove the `grid-column: 1 / -1` from the third card. Since media queries cascade, both media queries apply at 1280px, so the third card still has `grid-column: 1 / -1`, making it span the full width and go to the next row.

So at 1280px, the layout is:
- Row 1: Basic, Pro
- Row 2: Team (full width)

That's why the third card is 421.5px lower.

I need to fix this. The issue is the `grid-column: 1 / -1` rule needs to be overridden at 1024px. When there are 3 columns, the third card should span just one column (its default).

Let me fix the CSS:

```css
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
  .pricing > .card:nth-child(3) {
    grid-column: 1 / -1;
  }
}

@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
  .pricing > .card:nth-child(3) {
    grid-column: auto;
  }
}
```

This will reset the third card's column span to auto at 1024px and wider.

Let me verify the other tests pass. The structure test, featured card, cta touch target, accessibility, tablet, mobile, narrow all pass. Only the desktop 1280 three-column test fails.

So the fix is straightforward. Let me update the CSS.

Let me double-check the requirement: "viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px)". Yes, so all three cards need to be on one row with equal width and height.

The height equality: since I use `align-items: stretch`, all cards in a grid row will stretch to the same height. Good.

Let me also verify the test for heights. The test only checks `b[0].y`, `b[1].y`, `b[2].y` for y-position and width. But the requirement says equal height too. With `align-items: stretch`, heights will match. Good.

Now let me write the fix. I'll just update the style.css file.

Actually, let me reconsider whether I should also handle the case more robustly. The `grid-column: 1 / -1` on the third child at tablet, and reset at desktop. That's the cleanest approach.

Let me update style.css.