## Setting Up the Problem

A standard deck has 4 suits (hearts, diamonds, clubs, spades), each containing 13 cards. I need to choose 3 cards that are all from **different** suits.

## Step 1: Choose the Suits

Since all 3 cards must be from different suits, I need to select which 3 of the 4 suits will be represented:

$$\binom{4}{3} = 4 \text{ ways}$$

## Step 2: Choose a Card from Each Suit

For each of the 3 chosen suits, I pick one of the 13 cards:

$$13 \times 13 \times 13 = 13^3 = 2197 \text{ ways}$$

## Step 3: Multiply

$$\binom{4}{3} \times 13^3 = 4 \times 2197 = 8788$$

ANSWER: 8788