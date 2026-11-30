## Setting Up the Problem

A standard deck has **4 suits** (hearts, diamonds, clubs, spades), each containing **13 cards**.

I need to choose 3 cards, all from **different suits**.

## Step 1: Choose the Suits

Select 3 of the 4 suits:
$$\binom{4}{3} = 4 \text{ ways}$$

## Step 2: Choose a Card from Each Suit

For each of the 3 chosen suits, pick 1 card from its 13 cards:
$$13 \times 13 \times 13 = 13^3 = 2197 \text{ ways}$$

## Step 3: Multiply

$$\binom{4}{3} \times 13^3 = 4 \times 2197 = 8788$$

**Verification:** Each card is guaranteed to come from a distinct suit, and since order doesn't matter, no overcounting occurs.

ANSWER: 8788