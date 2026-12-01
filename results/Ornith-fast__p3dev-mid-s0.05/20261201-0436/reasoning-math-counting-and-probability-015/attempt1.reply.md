## Setting Up the Problem

Since all three cards must be of **different suits**, I'll work in two steps.

**Step 1: Choose the 3 suits**

From the 4 available suits, select 3:
$$\binom{4}{3} = 4 \text{ ways}$$

**Step 2: Choose one card from each selected suit**

Each suit has 13 cards, and I pick exactly one from each of the 3 chosen suits:
$$13 \times 13 \times 13 = 13^3 = 2197 \text{ ways}$$

## Total Count

$$\binom{4}{3} \times 13^3 = 4 \times 2197 = 8788$$

**Verification (alternative approach):**
- Pick card 1: 52 choices
- Pick card 2 (different suit from card 1): 39 choices  
- Pick card 3 (different suit from cards 1 and 2): 26 choices

$$\frac{52 \times 39 \times 26}{3!} = \frac{52728}{6} = 8788 ✓$$

ANSWER: 8788