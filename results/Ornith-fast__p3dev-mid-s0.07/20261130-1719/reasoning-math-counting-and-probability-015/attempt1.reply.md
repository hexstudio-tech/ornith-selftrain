## Setting Up the Problem

A standard deck has **4 suits** (hearts, diamonds, clubs, spades), each with **13 cards**. I need to choose 3 cards, all of different suits.

**Step 1: Choose the 3 suits**

I need to pick which 3 of the 4 suits will be represented:
$$\binom{4}{3} = 4 \text{ ways}$$

**Step 2: Choose one card from each selected suit**

For each of the 3 chosen suits, I pick 1 card from its 13 options:
$$13 \times 13 \times 13 = 13^3 = 2197 \text{ ways}$$

**Step 3: Multiply**

$$\binom{4}{3} \times 13^3 = 4 \times 2197 = 8788$$

ANSWER: 8788