We have a circle $|25 + 20i - z| = 5$, centered at $25 + 20i$ with radius $5$.

The second equation $|z - 4 - k| = |z - 3i - k|$ represents the perpendicular bisector of points $4 + k$ and $3i + k$.

Since both points have the same real part shift $k$... Let me write $z = x + iy$.

$|z - 4 - k| = |z - 3i - k|$

$(x - k - 4)^2 + y^2 = x^2 + (y - 3)^2$

Wait, let me be careful. $z - 4 - k = (x - k - 4) + iy$. And $z - 3i - k = (x - k) + i(y - 3)$.

So $(x - k - 4)^2 + y^2 = (x - k)^2 + (y-3)^2$.

Expand left: $(x-k)^2 - 8(x-k) + 16 + y^2$.
Right: $(x-k)^2 + y^2 - 6y + 9$.

So $-8(x-k) + 16 = -6y + 9$.
$-8(x - k) + 16 + 6y - 9 = 0$
$-8(x-k) + 6y + 7 = 0$
$-8x + 8k + 6y + 7 = 0$
$8x - 6y - 8k - 7 = 0$
$8x - 6y = 8k + 7$.

So the line is $8x - 6y = 8k + 7$, i.e., $8x - 6y - (8k+7) = 0$.

The circle is $(x - 25)^2 + (y - 20)^2 = 25$.

For the system to have exactly one solution, the line must be tangent to the circle.

Distance from center $(25, 20)$ to line $8x - 6y - (8k+7) = 0$ equals $5$.

Distance $= \frac{|8 \cdot 25 - 6 \cdot 20 - (8k + 7)|}{\sqrt{8^2 + 6^2}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$.

Set equal to $5$: $\frac{|73 - 8k|}{10} = 5$, so $|73 - 8k| = 50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum $= 23/8 + 123/8 = 146/8 = 73/4$.

So $m/n = 73/4$, $m + n = 77$.

Wait, but I should double check whether "exactly one complex solution" means the line is tangent. Yes, a line and a circle intersect in exactly one point iff tangent.

Sum of all possible values of $k$ = $73/4$. $m + n = 73 + 4 = 77$.

Let me double-check the computation.

$8 \cdot 25 = 200$. $6 \cdot 20 = 120$. $200 - 120 = 80$. $80 - 7 = 73$. Yes.

$|73 - 8k| = 50$.

$k = 23/8$ and $k = 123/8$. Sum $= 146/8 = 73/4 = 18.25$.

$m + n = 77$.

Hmm, but wait. Let me reconsider. The problem says "exactly one complex solution." The line could also potentially be tangent. There are two tangent lines, giving two values of $k$. Sum is $73/4$.

Actually, let me reconsider whether the line is always a line (not degenerate). The perpendicular bisector is always a line here since $4 + k \ne 3i + k$ (they differ). So it's a genuine line.

So the answer is $77$.

Let me double check the perpendicular bisector derivation.

$|z - (4+k)| = |z - (k + 3i)|$. These are distances from $z$ to $4 + k$ (a real point, since $k$ real) and to $k + 3i$ (an imaginary point). 

Midpoint: $\frac{(4+k) + (k + 3i)}{2} = \frac{2k + 4 + 3i}{2} = (k + 2) + \frac{3}{2}i$.

Direction between points: $(k + 3i) - (4 + k) = -4 + 3i$. The perpendicular bisector is perpendicular to this direction.

The line: points $z$ such that $(z - \text{midpoint}) \cdot \text{direction} = 0$ (dot product of real vectors).

Direction vector $(-4, 3)$. Midpoint $(k+2, 3/2)$.

$-4(x - (k+2)) + 3(y - 3/2) = 0$
$-4x + 4(k+2) + 3y - 9/2 = 0$
$-4x + 4k + 8 + 3y - 4.5 = 0$
$-4x + 3y + 4k + 3.5 = 0$
Multiply by 2: $-8x + 6y + 8k + 7 = 0$, i.e., $8x - 6y - 8k - 7 = 0$. 

Matches. Good.

So distance from $(25, 20)$: $\frac{|8(25) - 6(20) - 8k - 7|}{10} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10} = 5$.

$|73 - 8k| = 50$. Sum of solutions for $k$: The two solutions are $k_1 = (73-50)/8$, $k_2 = (73+50)/8$. Sum $= (73-50 + 73 + 50)/8 = 146/8 = 73/4$.

$m + n = 77$.