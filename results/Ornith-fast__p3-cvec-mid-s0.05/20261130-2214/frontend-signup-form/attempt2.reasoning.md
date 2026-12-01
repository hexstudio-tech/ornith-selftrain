The test expects `#signup` to be hidden when valid. My code hides `#success` but doesn't hide `#signup`. Let me update the submit handler to hide the form.

The test:
```
await expect(page.locator('#signup')).toBeHidden();
const ok = page.locator('#success');
await expect(ok).toBeVisible();
```

So I need to hide `#signup` and show `#success`.

Let me update app.js to hide the form.