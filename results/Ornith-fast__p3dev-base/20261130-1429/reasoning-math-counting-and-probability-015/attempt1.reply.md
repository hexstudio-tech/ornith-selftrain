## Setting Up the Problem

A standard deck has 4 suits, each containing 13 cards. I need to choose 3 cards where all three are from **different** suits.

## Counting the Choices

**Step 1: Choose which 3 suits to use.**

Since I need 3 different suits out of 4 available:
$$\binom{4}{3} = 4 \text{ ways}$$

**Step 2: Choose one card from each selected suit.**

For each of the 3 chosen suits, I pick 1 card from its 13 cards:
$$13 \times 13 \times 13 = 13^3 = 2197 \text{ ways}$$

## Total Count

Multiplying these together:
$$\binom{4}{3} \times 13^3 = 4 \times 2197 = 8788$$

ANSWER: 8788