We have a system:
- $|25 + 20i - z| = 5$: this is a circle centered at $25 + 20i$ with radius 5.
- $|z - 4 - k| = |z - 3i - k|$: this is the perpendicular bisector condition.

Let me work out the second equation. Let $z = x + yi$.

$|z - 4 - k| = |z - 3i - k|$

$z - 4 - k = (x - 4 - k) + yi$
$z - 3i - k = (x - k) + (y - 3)i$

$|z - 4 - k|^2 = (x - 4 - k)^2 + y^2$
$|z - 3i - k|^2 = (x - k)^2 + (y - 3)^2$

Setting equal:
$(x - 4 - k)^2 + y^2 = (x - k)^2 + (y - 3)^2$

Expand:
$(x - k)^2 - 8(x-k) + 16 + y^2 = (x - k)^2 + (y-3)^2$

Wait let me expand carefully.

$(x - 4 - k)^2 = ((x-k) - 4)^2 = (x-k)^2 - 8(x-k) + 16$

$(y-3)^2 = y^2 - 6y + 9$

So:
$(x-k)^2 - 8(x-k) + 16 + y^2 = (x-k)^2 + y^2 - 6y + 9$

$-8(x-k) + 16 = -6y + 9$

$-8x + 8k + 16 = -6y + 9$

$-8x + 8k + 16 + 6y - 9 = 0$

$-8x + 6y + 8k + 7 = 0$

So the line is $-8x + 6y + 8k + 7 = 0$, or $8x - 6y - 8k - 7 = 0$.

This is a line (perpendicular bisector). We need the line to intersect the circle at exactly one point, meaning the line is tangent to the circle.

Wait, but actually the system has exactly one solution means the line and circle intersect at exactly one point. That happens when the line is tangent to the circle.

The circle has center $(25, 20)$ and radius 5.

Distance from center to line = radius.

Line: $8x - 6y - 8k - 7 = 0$.

Distance from $(25, 20)$:
$\frac{|8(25) - 6(20) - 8k - 7|}{\sqrt{8^2 + 6^2}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$

Set equal to 5:
$\frac{|73 - 8k|}{10} = 5$

$|73 - 8k| = 50$

$73 - 8k = 50$ or $73 - 8k = -50$

$8k = 23$ or $8k = 123$

$k = 23/8$ or $k = 123/8$

Sum = $(23 + 123)/8 = 146/8 = 73/4$.

So $m + n = 73 + 4 = 77$.

Wait, let me double-check. The sum of all possible values of $k$ is $73/4$. $m = 73$, $n = 4$, relatively prime. $m + n = 77$.

Hmm, but wait. Let me reconsider. The problem says "exactly one complex solution $z$". The intersection of a line and circle can be 0, 1, or 2 points. Exactly one means tangent. So we get two values of $k$, and their sum is $73/4$.

Actually wait, I should double check whether there could be other cases. The perpendicular bisector is always a line (unless the two points coincide, but $4 + k$ and $3i + k$ are different points for all real $k$). So it's always a line. Exactly one solution = tangent.

So sum of $k$ values = $73/4$, $m+n = 77$.

Let me verify the computation once more.

Line: $8x - 6y - 8k - 7 = 0$.

Center $(25, 20)$.

$8 \cdot 25 = 200$. $6 \cdot 20 = 120$. $200 - 120 = 80$. $80 - 7 = 73$. So numerator $|73 - 8k|$. Denominator $\sqrt{64 + 36} = \sqrt{100} = 10$.

$|73 - 8k| = 50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum $= 146/8 = 73/4$. 

$m + n = 77$.

The answer is 77.