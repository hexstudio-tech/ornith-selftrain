We have a system of equations:
1. $|25 + 20i - z| = 5$ - this is a circle centered at $25 + 20i$ with radius 5.
2. $|z - 4 - k| = |z - 3i - k|$ - this is the perpendicular bisector condition.

Let me work out the second equation. Let $z = x + yi$.

$|z - 4 - k| = |z - 3i - k|$

$(x - 4 - k)^2 + y^2 = x^2 + (y - 3 - k)^2$

Expand:
$x^2 - 2x(4+k) + (4+k)^2 + y^2 = x^2 + y^2 - 2y(3+k) + (3+k)^2$

$-2x(4+k) + (4+k)^2 = -2y(3+k) + (3+k)^2$

$-2x(4+k) + 2y(3+k) = (3+k)^2 - (4+k)^2$

$(3+k)^2 - (4+k)^2 = (9 + 6k + k^2) - (16 + 8k + k^2) = -7 - 2k$

So: $-2x(4+k) + 2y(3+k) = -7 - 2k$

Divide by 2: $-x(4+k) + y(3+k) = \frac{-7 - 2k}{2}$

This is a line. So the second equation describes a line (perpendicular bisector of the segment joining $4+k$ and $3i+k$).

Wait, let me reconsider. The points are $4 + k$ (real, since $k$ is real) and $3i + k$ (which is $k + 3i$).

So point A is $(4+k, 0)$ and point B is $(k, 3)$.

The perpendicular bisector of A and B.

Midpoint: $\left(\frac{4+k+k}{2}, \frac{0+3}{2}\right) = \left(k + 2, \frac{3}{2}\right)$.

Direction AB: $(k - (4+k), 3 - 0) = (-4, 3)$.

So the perpendicular bisector passes through $(k+2, 3/2)$ and is perpendicular to $(-4, 3)$.

Line: $-4(x - (k+2)) + 3(y - 3/2) = 0$
$-4x + 4(k+2) + 3y - 9/2 = 0$
$-4x + 3y + 4k + 8 - 9/2 = 0$
$-4x + 3y + 4k + 7/2 = 0$
Multiply by ... let me check with previous.

From before: $-x(4+k) + y(3+k) = \frac{-7-2k}{2}$

Hmm, these should be the same. Let me recheck.

Actually wait. Let me recompute the perpendicular bisector.

The perpendicular bisector condition: $|z - A| = |z - B|$ where $A = 4+k$, $B = k + 3i$.

Points: $A = (4+k, 0)$, $B = (k, 3)$.

$|z - A|^2 = (x - 4 - k)^2 + y^2$
$|z - B|^2 = (x - k)^2 + (y - 3)^2$

Setting equal:
$(x - 4 - k)^2 + y^2 = (x - k)^2 + (y-3)^2$

$x^2 - 2x(4+k) + (4+k)^2 + y^2 = x^2 - 2xk + k^2 + y^2 - 6y + 9$

$-2x(4+k) + (4+k)^2 = -2xk + k^2 - 6y + 9$

$-2x(4+k) + 2xk + 6y = k^2 - (4+k)^2 + 9$

$-2x(4 + k - k) + 6y = k^2 - 16 - 8k - k^2 + 9$

$-2x(4) + 6y = -8k - 7$

$-8x + 6y = -8k - 7$

Divide by 2: $-4x + 3y = -4k - 7/2$

So $-4x + 3y + 4k + 7/2 = 0$, i.e., $4x - 3y = 4k + 7/2$.

This matches my perpendicular bisector computation. Good. So my first computation had an error. Let me trust the second.

So the line is $4x - 3y = 4k + 7/2$, or equivalently $4x - 3y - (4k + 7/2) = 0$.

Let me double-check with the perpendicular bisector form. Line: $-4x + 3y + 4k + 7/2 = 0$. Multiply by $-1$: $4x - 3y - 4k - 7/2 = 0$. So $4x - 3y = 4k + 7/2$. Yes.

Now, the circle is centered at $C = (25, 20)$ with radius 5.

We want the line and circle to intersect in exactly one point. That means the line is tangent to the circle.

Wait, but we need exactly one complex solution $z$. The line and circle intersecting in exactly one point gives one solution. But actually we need to be careful.

Hmm, but the line is the perpendicular bisector, which is always a full line. The circle is a full circle. They intersect in 0, 1, or 2 points. Exactly one point means tangent.

So the distance from center $(25, 20)$ to the line equals radius 5.

Line: $4x - 3y - (4k + 7/2) = 0$.

Distance from $(25, 20)$:
$\frac{|4(25) - 3(20) - (4k + 7/2)|}{\sqrt{16 + 9}} = \frac{|100 - 60 - 4k - 7/2|}{5} = \frac{|40 - 4k - 7/2|}{5} = \frac{|73/2 - 4k|}{5}$

Set equal to 5:
$\frac{|73/2 - 4k|}{5} = 5$
$|73/2 - 4k| = 25$
$73/2 - 4k = 25$ or $73/2 - 4k = -25$

Case 1: $73/2 - 4k = 25 \Rightarrow 4k = 73/2 - 25 = 73/2 - 50/2 = 23/2 \Rightarrow k = 23/8$.

Case 2: $73/2 - 4k = -25 \Rightarrow 4k = 73/2 + 25 = 73/2 + 50/2 = 123/2 \Rightarrow k = 123/8$.

So the two values of $k$ are $23/8$ and $123/8$.

Sum: $23/8 + 123/8 = 146/8 = 73/4$.

So $m = 73$, $n = 4$, relatively prime. $m + n = 77$.

Wait, but I need to double check whether the problem is asking for exactly one solution. Let me reconsider.

The system has exactly one complex solution $z$. The first equation is a circle, the second is a line. Their intersection can be 0, 1, or 2 points. Exactly one point means tangent. So we found the two tangent cases.

But wait, we should double-check: is it possible that the line degenerates or something? The line is always a genuine line (coefficients $4, -3$ don't vanish). So no issue.

Therefore the sum is $73/4$, $m+n = 77$.

Hmm wait, let me reconsider the problem. Let me re-examine whether there might be additional subtleties.

Actually, let me reconsider. The problem says "has exactly one complex solution $z$". A complex solution is a point in the complex plane. The two equations define a circle and a line. Intersection is 0, 1, or 2 points. One point means tangent. So two values of $k$.

Sum $= 73/4$. $m + n = 77$.

Actually, let me double-check the arithmetic.

$73/2 - 4k = \pm 25$.

$73/2 = 36.5$.

Case 1: $36.5 - 4k = 25 \Rightarrow 4k = 11.5 \Rightarrow k = 2.875 = 23/8$. ✓
Case 2: $36.5 - 4k = -25 \Rightarrow 4k = 61.5 \Rightarrow k = 15.375 = 123/8$. ✓

Sum $= 2.875 + 15.375 = 18.25 = 73/4$. ✓

$73/4$: $m = 73$, $n = 4$, $\gcd(73,4) = 1$. $m + n = 77$.

So the answer is 77.

Wait, I should double check that the second equation is really a line and not something else. Let me re-examine.

$|z - 4 - k| = |z - 3i - k|$.

$z - 4 - k$: here $4 + k$ is a real number (since $k$ is real). So this is $z$ minus the real number $4+k$.

$z - 3i - k = z - (k + 3i)$. So this is $z$ minus the complex number $k + 3i$.

So it's $|z - (4+k)| = |z - (k+3i)|$, the set of points equidistant from $4+k$ and $k+3i$. This is the perpendicular bisector line. ✓

Great, so the answer is 77.

Hmm, but let me reconsider. Is it possible the intended reading is different? Let me reconsider "exactly one complex solution". 

Actually, I want to reconsider whether the line could be tangent, giving one solution. Yes, that's the tangent case. But also, we might need to consider if there's a degenerate case where the "line" is actually the whole plane or empty. But the line is always a proper line. So we're fine.

Actually, wait. Let me reconsider. There's something I should double-check: the perpendicular bisector is well-defined as long as the two points $4+k$ and $k+3i$ are distinct. Are they ever equal? $4 + k = k + 3i$ would require $4 = 3i$, impossible. So they're always distinct, and the perpendicular bisector is always a genuine line. Good.

So the answer is 77.

Let me reconsider the problem once more to be sure I haven't misread.

"$|25 + 20i - z| = 5$" - circle center $25 + 20i$, radius 5. ✓
"$|z - 4 - k| = |z - 3i - k|$" - perpendicular bisector. ✓

Yes. Sum of $k$ values = $73/4$. $m + n = 77$.

Actually, let me reconsider whether the problem intends for us to find cases where the line is tangent (one intersection) — yes, exactly one solution means one intersection point.

So the answer is 77.

But hold on. Let me reconsider. Actually there might be a subtlety. Let me reconsider whether the problem might have a different answer because of some edge case.

Actually, I realize I should double-check the distance formula application.

Circle center $(25, 20)$, radius 5.
Line $4x - 3y = 4k + 7/2$.

Distance from $(25, 20)$ to line $4x - 3y - (4k + 7/2) = 0$:

$d = \frac{|4 \cdot 25 - 3 \cdot 20 - (4k + 7/2)|}{\sqrt{4^2 + (-3)^2}} = \frac{|100 - 60 - 4k - 7/2|}{5} = \frac{|40 - 4k - 3.5|}{5} = \frac{|36.5 - 4k|}{5}$.

Set $d = 5$: $|36.5 - 4k| = 25$. Same as before. ✓

Great. Answer: 77.

Hmm, let me reconsider. I want to verify the perpendicular bisector equation once more via direct algebra.

$|z - 4 - k|^2 = |z - 3i - k|^2$

Let $z = x + yi$.

LHS: $(x - 4 - k)^2 + y^2$.
RHS: $x^2 + (y - 3 - k)^2$. Wait, $z - 3i - k = x + yi - 3i - k = (x - k) + (y - 3)i$. So RHS $= (x-k)^2 + (y-3)^2$. ✓ (I had this right.)

$(x - 4 - k)^2 + y^2 = (x-k)^2 + (y-3)^2$

LHS $= x^2 - 2x(4+k) + (4+k)^2 + y^2$
RHS $= x^2 - 2xk + k^2 + y^2 - 6y + 9$

Cancel $x^2, y^2$:
$-2x(4+k) + (4+k)^2 = -2xk + k^2 - 6y + 9$

$-2x(4+k) + 2xk + 6y = k^2 - (4+k)^2 + 9$

$-8x - 2xk + 2xk + 6y = k^2 - (16 + 8k + k^2) + 9$

$-8x + 6y = -16 - 8k + 9 = -7 - 8k$

So $-8x + 6y = -7 - 8k$, i.e., $8x - 6y = 7 + 8k$, i.e., $4x - 3y = 3.5 + 4k = 7/2 + 4k$. ✓

Matches. Good.

So the line is $4x - 3y = 4k + 7/2$.

Distance from $(25,20)$: $\frac{|4(25) - 3(20) - 4k - 7/2|}{5} = \frac{|100 - 60 - 4k - 3.5|}{5} = \frac{|36.5 - 4k|}{5}$.

Set to 5: $|36.5 - 4k| = 25$.

$36.5 - 4k = 25 \Rightarrow 4k = 11.5 \Rightarrow k = 23/8$.
$36.5 - 4k = -25 \Rightarrow 4k = 61.5 \Rightarrow k = 123/8$.

Sum $= 146/8 = 73/4$. $m+n = 77$.

The answer is 77.