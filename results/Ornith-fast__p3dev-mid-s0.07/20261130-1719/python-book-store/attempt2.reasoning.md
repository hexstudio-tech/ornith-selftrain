The issue is that the tests expect integer cents (multiply by 100), not dollars. Looking at the expected values: 5560, 8120, 5120, 1600. These are in cents.

So I need to return the total in cents as an integer.