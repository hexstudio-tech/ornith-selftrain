## Setting Up the Problem

**Equation 1:** $|25 + 20i - z| = 5$ is a circle centered at $(25, 20)$ with radius 5.

**Equation 2:** $|z - 4 - k| = |z - 3i - k|$ is the perpendicular bisector.

Let $z = x + yi$.

**Expanding Equation 2:**
$$(x - 4 - k)^2 + y^2 = (x - k)^2 + (y - 3)^2$$

Using $u = x - k$ for the $x$-terms:
$$(u-4)^2 - u^2 = -8(x-k) + 16$$
$$y^2 - (y-3)^2 = 6y - 9$$

Combining:
$$-8(x-k) + 16 + 6y - 9 = 0 \implies -8x + 6y + 8k + 7 = 0$$

## Tangency Condition

For exactly one solution, the line must be **tangent** to the circle, so the distance from center $(25, 20)$ equals 5:

$$\frac{|-8(25) + 6(20) + 8k + 7|}{\sqrt{(-8)^2 + 6^2}} = 5$$

**Computing the numerator:**
$$-8(25) + 6(20) + 8k + 7 = -200 + 120 + 8k + 7 = 8k - 73$$

**Denominator:** $\sqrt{64 + 36} = 10$

$$\frac{|8k - 73|}{10} = 5 \implies |8k - 73| = 50$$

## Solving

$$8k - 73 = 50 \implies k = \frac{123}{8}$$
$$8k - 73 = -50 \implies k = \frac{23}{8}$$

**Sum:**
$$\frac{123}{8} + \frac{23}{8} = \frac{146}{8} = \frac{73}{4}$$

Since $\gcd(73, 4) = 1$, we have $m = 73$, $n = 4$.

$$m + n = 77$$

ANSWER: 77