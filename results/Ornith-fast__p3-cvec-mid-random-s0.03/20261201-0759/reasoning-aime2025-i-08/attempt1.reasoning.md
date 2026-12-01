We have a circle $|25 + 20i - z| = 5$, centered at $25 + 20i$ with radius $5$.

The second equation $|z - 4 - k| = |z - 3i - k|$ represents the perpendicular bisector of the points $4 + k$ and $3i + k$.

Let me write $z = x + yi$.

$|z - 4 - k| = |z - 3i - k|$ means the distance from $z$ to $4 + k$ (a real point) equals the distance from $z$ to $k + 3i$.

$|z - (4+k)|^2 = |z - (k + 3i)|^2$

$(x - (4+k))^2 + y^2 = x^2 + (y - 3)^2$

Wait, let me be careful. $z - (4+k) = (x - 4 - k) + yi$. So $|z - (4+k)|^2 = (x-4-k)^2 + y^2$.

$z - (k + 3i) = (x - k) + (y-3)i$. So $|z - (k+3i)|^2 = (x-k)^2 + (y-3)^2$.

Setting equal:
$(x - 4 - k)^2 + y^2 = (x - k)^2 + (y-3)^2$

Expand left: $(x-k)^2 - 8(x-k) + 16 + y^2$

Wait, $x - 4 - k = (x - k) - 4$. So $(x-4-k)^2 = (x-k)^2 - 8(x-k) + 16$.

Left side: $(x-k)^2 - 8(x-k) + 16 + y^2$.

Right side: $(x-k)^2 + (y-3)^2 = (x-k)^2 + y^2 - 6y + 9$.

Cancel $(x-k)^2 + y^2$:
$-8(x-k) + 16 = -6y + 9$
$-8(x-k) + 16 + 6y - 9 = 0$
$-8(x-k) + 6y + 7 = 0$
$-8x + 8k + 6y + 7 = 0$
$8x - 6y - 8k - 7 = 0$
$8x - 6y = 8k + 7$

So the line is $8x - 6y = 8k + 7$.

This is a line with slope $8/6 = 4/3$.

Now we need this line to intersect the circle $|z - (25+20i)| = 5$ (center $(25, 20)$, radius $5$) in exactly one point.

Wait, but "exactly one complex solution $z$" - the system has exactly one solution means the line is tangent to the circle.

Actually wait, let me reconsider. The problem says "exactly one complex solution $z$". Hmm, but actually we should think about whether the line could intersect the circle at 0, 1, or 2 points.

For exactly one solution, the line must be tangent to the circle.

Distance from center $(25, 20)$ to line $8x - 6y - (8k+7) = 0$:

$\frac{|8 \cdot 25 - 6 \cdot 20 - (8k + 7)|}{\sqrt{8^2 + 6^2}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$

Set equal to radius $5$:
$\frac{|73 - 8k|}{10} = 5$
$|73 - 8k| = 50$
$73 - 8k = 50$ or $73 - 8k = -50$
$8k = 23$ or $8k = 123$
$k = 23/8$ or $k = 123/8$

Sum: $23/8 + 123/8 = 146/8 = 73/4$.

So $m = 73$, $n = 4$, $\gcd(73, 4) = 1$. $m + n = 77$.

Wait, let me double check the problem. It says "exactly one complex solution". Hmm, this is a bit odd phrasing. Let me reconsider.

Actually, I wonder if there's something more subtle. Let me re-read.

"Let $k$ be a real number such that the system ... has exactly one complex solution $z$."

So we want the line to be tangent to the circle, giving exactly one intersection point. That gives two values of $k$, sum $73/4$.

Hmm wait, but actually let me reconsider whether the problem intends for us to also consider that the line might not be a full line. Let me re-examine.

Actually, the second equation is definitely a line (perpendicular bisector). The first is a circle. For exactly one common point, tangent.

So the answer is $77$.

But wait, let me reconsider. The answer is supposed to be between 0 and 999, and $77$ fits.

Let me double-check the computation.

Circle center: $25 + 20i$, so $(25, 20)$. Radius $5$.

Line: $8x - 6y = 8k + 7$.

Distance from $(25, 20)$: $\frac{|8(25) - 6(20) - (8k+7)|}{\sqrt{64+36}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$.

Set $= 5$: $|73 - 8k| = 50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum $= 146/8 = 73/4 = 18.25$.

$m + n = 73 + 4 = 77$.

Hmm, let me reconsider the problem. Actually, I want to double-check the perpendicular bisector computation.

$|z - 4 - k| = |z - 3i - k|$.

Points: $A = 4 + k$ (i.e., $(4+k, 0)$) and $B = k + 3i$ (i.e., $(k, 3)$).

Perpendicular bisector: locus of points equidistant from $A$ and $B$.

Midpoint: $((4+k+k)/2, (0+3)/2) = ((4+2k)/2, 3/2) = (2 + k, 3/2)$.

Direction $AB$: $B - A = (k - (4+k), 3 - 0) = (-4, 3)$.

The perpendicular bisector passes through midpoint $(2+k, 3/2)$ and is perpendicular to $(-4, 3)$, so its normal direction is $(-4, 3)$, meaning the line is $-4(x - (2+k)) + 3(y - 3/2) = 0$, i.e., $-4x + 4(2+k) + 3y - 9/2 = 0$, i.e., $-4x + 8 + 4k + 3y - 4.5 = 0$, i.e., $-4x + 3y + 4k + 3.5 = 0$, i.e., $-4x + 3y = -4k - 3.5$, multiply by $-2$: $8x - 6y = 8k + 7$. 

Great, consistent.

So the answer is $77$.

Actually, wait. Let me reconsider whether "exactly one complex solution" might have additional subtleties. 

Actually, I realize the phrasing "exactly one complex solution" is strange because typically these would be complex numbers. But the point is there's exactly one $z$ (which happens to be complex) satisfying both equations. So the line is tangent to the circle.

Hmm, but actually, could there be a case where the line passes through the circle but the intersection points are the same? No, that's tangency.

Actually, I want to reconsider. Is it possible that the intended reading is different? Let me reconsider.

Actually, I think the answer is straightforward: the line is tangent to the circle.

But wait, let me reconsider. What if the problem is more subtle and there might be values of $k$ for which the line is tangent, but also... no. The line is determined by $k$. For each $k$, we get a specific line. The line is tangent to the circle for exactly two values of $k$. So there are exactly two values of $k$ for which the system has exactly one solution.

Sum $= 73/4$. Answer $= 77$.

Hold on, let me reconsider. Actually, I should double check: is it possible that for some $k$, the "line" is actually not a line but the whole plane or empty? No, the perpendicular bisector of two distinct points is always a line. $A = 4+k$, $B = k + 3i$ are always distinct (since $4 + 0i \neq 0 + 3i$). So it's always a line.

So the answer is $77$.

Wait, I realize I should double-check by re-examining the problem statement. The system:
$|25 + 20i - z| = 5$
$|z - 4 - k| = |z - 3i - k|$

Yes. So my interpretation is correct.

Actually, let me reconsider whether the problem wants "exactly one solution" or could there be additional constraints. Let me reconsider.

Hmm, actually the phrasing "exactly one complex solution" is a bit unusual. Usually we'd say "exactly one solution". The word "complex" might just be emphasizing that $z$ is a complex number. So I'll go with tangency.

The sum of all possible values of $k$ is $73/4$. $m = 73$, $n = 4$. $m + n = 77$.

Let me verify $\gcd(73, 4) = 1$. $73$ is prime, $4 = 2^2$. Yes, coprime.

Answer: $77$.

Actually, wait. Let me reconsider. I want to make sure about the "exactly one solution" interpretation. Let me reconsider if there could be a subtlety where the line is tangent but the tangent point... no.

Actually, let me reconsider the problem from scratch to be safe.

The first equation: $|z - (25 + 20i)| = 5$. This is a circle centered at $(25, 20)$ with radius $5$.

The second equation defines a line.

For the system to have exactly one solution, the line must be tangent to the circle.

Line: $8x - 6y - (8k+7) = 0$.

Distance from center to line = radius:
$\frac{|8 \cdot 25 - 6 \cdot 20 - (8k+7)|}{\sqrt{8^2 + 6^2}} = 5$

$\frac{|200 - 120 - 8k - 7|}{10} = 5$

$\frac{|73 - 8k|}{10} = 5$

$|73 - 8k| = 50$

$73 - 8k = \pm 50$

Case 1: $73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
Case 2: $73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum $= (23 + 123)/8 = 146/8 = 73/4$.

$m + n = 73 + 4 = 77$.

So the answer is $77$.