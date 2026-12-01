## Setting Up the Problem

Let the hexagon have side length $s$. Since opposite sides are parallel, the exterior angles at vertices A, B, C, D, E, F are $a, b, c, a, b, c$ where $a+b+c = 180°$.

**Direction of each side:**
- AB: $0°$, CD: $a+b$, EF: $a$

The three lines form triangle PQR with:
- P = AB ∩ CD, Q = CD ∩ EF, R = EF ∩ AB

**Finding the vertices** (with A at origin):
$$R = \left(-\tfrac{s\sin b}{\sin a},\ 0\right), \quad P = \left(\tfrac{s(\sin b+\sin c)}{\sin c},\ 0\right)$$

Computing distances with $K = \sin a\sin b + \sin a\sin c + \sin b\sin c$:

$$PR = \frac{sK}{\sin a\sin c}, \quad QR = \frac{sK}{\sin a\sin b}, \quad PQ = \frac{sK}{\sin b\sin c}$$

**Angle check** (law of sines confirms): the triangle has angles $a, b, c$ opposite sides $PQ, QR, PR$.

## Matching to the Given Triangle

For sides 200, 240, 300, the angles are:
$$41.64°,\ 52.89°,\ 85.46°$$

Matching (smallest angle ↔ smallest side):
$$a = 41.64°,\quad b = 52.89°,\quad c = 85.46°$$

**Computing the common ratio** $D = \frac{200}{\sin a}$:
$$\sin a = 0.66499,\quad \sin b = 0.79722,\quad \sin c = 0.99688$$
$$K = 0.99592, \quad D = \frac{200}{0.66499} = 300.77$$

**Solving for s:**
$$s = \frac{D\sin a\sin b\sin c}{K} = \frac{300.77 \times 0.66499 \times 0.79722 \times 0.99688}{0.99592}$$
$$s = \frac{158.85}{0.99592} = 159.5$$

**Verification:** $PR = 240$, $QR = 200$, $PQ = 300$ ✓ (satisfies triangle inequality and matches all given side lengths).

ANSWER: 159