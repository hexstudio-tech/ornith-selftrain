## Setting Up the Problem

I need to choose 3 cards from a deck, where all three are of **different suits**.

**Step 1: Choose which 3 suits to use.**

There are 4 suits (hearts, diamonds, clubs, spades), and I need to pick 3 of them:
$$\binom{4}{3} = 4 \text{ ways}$$

**Step 2: Choose one card from each selected suit.**

Each suit has 13 cards, and I pick exactly one card from each of the 3 chosen suits:
$$13 \times 13 \times 13 = 13^3 = 2197 \text{ ways}$$

**Step 3: Multiply (since order doesn't matter — each combination of 3 suits and 3 cards is counted exactly once).**

$$4 \times 2197 = 8788$$

## Answer

ANSWER: 8788