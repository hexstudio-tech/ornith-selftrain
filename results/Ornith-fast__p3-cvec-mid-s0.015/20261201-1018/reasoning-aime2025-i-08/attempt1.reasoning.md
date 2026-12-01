We have a system:
- $|25 + 20i - z| = 5$: this is a circle centered at $25 + 20i$ with radius 5.
- $|z - 4 - k| = |z - 3i - k|$: this is the perpendicular bisector condition.

Let me write $z = x + yi$.

The second equation: $|z - (4 + k)| = |z - (k + 3i)|$.

So $z$ is equidistant from $4 + k$ (point $(4+k, 0)$) and $k + 3i$ (point $(k, 3)$).

The perpendicular bisector: points equidistant from $A = (4+k, 0)$ and $B = (k, 3)$.

Midpoint: $\left(\frac{4+k+k}{2}, \frac{0+3}{2}\right) = \left(\frac{4+2k}{2}, \frac{3}{2}\right) = (2+k, 3/2)$.

Direction $AB = (k - (4+k), 3 - 0) = (-4, 3)$.

The perpendicular bisector is the line through midpoint perpendicular to $AB$.

The line: $-4(x - (2+k)) + 3(y - 3/2) = 0$.

Wait, the perpendicular bisector has normal vector $AB = (-4, 3)$.

So the line is $-4(x - (2+k)) + 3(y - 3/2) = 0$.

$-4x + 4(2+k) + 3y - 9/2 = 0$
$-4x + 8 + 4k + 3y - 9/2 = 0$
$-4x + 3y + 8 + 4k - 9/2 = 0$
$-4x + 3y + 4k + 7/2 = 0$

Multiply by 2: $-8x + 6y + 8k + 7 = 0$.

So the line is $-8x + 6y + 8k + 7 = 0$, i.e., $8x - 6y - 8k - 7 = 0$, i.e., $8x - 6y = 8k + 7$.

Now the circle: center $(25, 20)$, radius 5.

We need the system to have exactly one solution, meaning the line is tangent to the circle.

Wait, but we need to be careful. The line and circle intersect. For exactly one solution, the line must be tangent to the circle.

Distance from center $(25, 20)$ to line $8x - 6y - 8k - 7 = 0$ equals radius 5.

Distance $= \frac{|8 \cdot 25 - 6 \cdot 20 - 8k - 7|}{\sqrt{8^2 + 6^2}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$.

Set equal to 5: $\frac{|73 - 8k|}{10} = 5$, so $|73 - 8k| = 50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum of values: $23/8 + 123/8 = 146/8 = 73/4$.

Hmm, so $m/n = 73/4$, $m + n = 77$.

Wait, but let me double check whether both give exactly one solution. Since the line is tangent to the circle, there's exactly one intersection point. So both values of $k$ give exactly one solution.

But wait, I should double-check the second equation interpretation. Let me re-examine.

$|z - 4 - k| = |z - 3i - k|$.

$z - 4 - k = (x - 4 - k) + yi$. $|z - 4 - k|^2 = (x - 4 - k)^2 + y^2$.

$z - 3i - k = (x - k) + (y - 3)i$. $|z - 3i - k|^2 = (x-k)^2 + (y-3)^2$.

Set equal:
$(x - 4 - k)^2 + y^2 = (x - k)^2 + (y-3)^2$.

Expand LHS: $(x-k)^2 - 8(x-k) + 16 + y^2$. Wait let me be careful.

$(x - 4 - k) = (x - k) - 4$. So $(x-4-k)^2 = (x-k)^2 - 8(x-k) + 16$.

LHS $= (x-k)^2 - 8(x-k) + 16 + y^2$.

RHS $= (x-k)^2 + (y-3)^2 = (x-k)^2 + y^2 - 6y + 9$.

Set equal:
$-8(x-k) + 16 + y^2 = -6y + 9$
$-8x + 8k + 16 = -6y + 9$
$-8x + 8k + 16 + 6y - 9 = 0$
$-8x + 6y + 8k + 7 = 0$

Great, matches. So $8x - 6y = 8k + 7$.

Distance from $(25, 20)$: $|8(25) - 6(20) - (8k+7)|/10 = |200 - 120 - 8k - 7|/10 = |73 - 8k|/10 = 5$.

$|73 - 8k| = 50$.

$k = 23/8$ or $k = 123/8$.

Sum $= 146/8 = 73/4$.

$m + n = 73 + 4 = 77$.

Wait, let me reconsider. The problem says "exactly one complex solution". A line tangent to a circle gives exactly one intersection. So both values work.

But hold on, I should double check that the line is not entirely within considerations. Actually, let me reconsider whether there might be additional subtleties. The circle has center $(25, 20)$ and radius 5. The line always has slope $8/6 = 4/3$ (from $8x - 6y = c$, $y = (8x - c)/6 = (4/3)x - c/6$).

For each $k$, we get a specific line. The line is tangent when distance = 5. Two values of $k$.

Both give exactly one solution. So sum is $73/4$.

Actually wait, I need to reconsider. Let me reconsider whether the problem intends something more subtle.

Actually, the answer is $77$.

Hmm, let me reconsider. Actually let me reconsider whether the answer might involve the line intersecting the circle at one point in a different way. No, a line and circle: 0, 1 (tangent), or 2 intersection points. Exactly one means tangent.

So $m + n = 77$.

Actually, let me reconsider the sum. $23/8 + 123/8 = 146/8$. $\gcd(146, 8)$: $146 = 2 \cdot 73$, $8 = 2^3$. GCD = 2. So $146/8 = 73/4$. $m = 73$, $n = 4$, $\gcd = 1$. $m + n = 77$.

The answer is 77.