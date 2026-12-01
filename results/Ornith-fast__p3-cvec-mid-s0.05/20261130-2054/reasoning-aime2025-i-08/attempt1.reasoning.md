We have a system:
1. $|25 + 20i - z| = 5$ — this is a circle centered at $25 + 20i$ with radius 5.
2. $|z - 4 - k| = |z - 3i - k|$ — this is a perpendicular bisector condition.

Let me write $z = x + yi$.

First equation: $(x-25)^2 + (y-20)^2 = 25$.

Second equation: $|z - (4+k)| = |z - (k + 3i)|$.

$z - 4 - k = (x - 4 - k) + yi$.
$z - 3i - k = (x - k) + (y - 3)i$.

$|z - 4 - k|^2 = (x - 4 - k)^2 + y^2$.
$|z - 3i - k|^2 = (x - k)^2 + (y-3)^2$.

Setting equal:
$(x - 4 - k)^2 + y^2 = (x - k)^2 + (y - 3)^2$.

Expand left: $(x-k)^2 - 8(x-k) + 16 + y^2$. Wait let me be careful.

$(x - 4 - k)^2 = ((x-k) - 4)^2 = (x-k)^2 - 8(x-k) + 16$.

So left = $(x-k)^2 - 8(x-k) + 16 + y^2$.

Right = $(x-k)^2 + (y-3)^2 = (x-k)^2 + y^2 - 6y + 9$.

Cancel $(x-k)^2 + y^2$:
$-8(x-k) + 16 = -6y + 9$.

$-8(x-k) + 16 + 6y - 9 = 0$
$-8(x - k) + 6y + 7 = 0$
$-8x + 8k + 6y + 7 = 0$
$8x - 6y - 8k - 7 = 0$
$8x - 6y = 8k + 7$.

So the line is $8x - 6y = 8k + 7$, or $y = \frac{8x - 8k - 7}{6}$.

We need this line to be tangent to the circle $(x-25)^2 + (y-20)^2 = 25$.

Distance from center $(25, 20)$ to line $8x - 6y - (8k+7) = 0$ equals radius 5.

Distance = $\frac{|8\cdot25 - 6\cdot20 - (8k+7)|}{\sqrt{8^2+6^2}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$.

Set equal to 5:
$|73 - 8k| = 50$.

So $73 - 8k = 50$ or $73 - 8k = -50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum = $23/8 + 123/8 = 146/8 = 73/4$.

So $m = 73$, $n = 4$, $m + n = 77$.

Wait, let me double check the distance computation.

Line: $8x - 6y - (8k + 7) = 0$.

At $(25, 20)$: $8(25) - 6(20) - (8k+7) = 200 - 120 - 8k - 7 = 73 - 8k$.

$\sqrt{64 + 36} = \sqrt{100} = 10$.

Distance = $|73 - 8k|/10 = 5$.

$|73 - 8k| = 50$.

$73 - 8k = 50$: $8k = 23$, $k = 23/8$.
$73 - 8k = -50$: $8k = 123$, $k = 123/8$.

Sum = $146/8 = 73/4$.

$m + n = 73 + 4 = 77$.

Let me verify the second equation expansion once more.

$|z - 4 - k|^2$: $z - 4 - k = (x - 4 - k) + yi$. Real part $x - 4 - k$, imaginary part $y$. So $(x-4-k)^2 + y^2$.

$|z - 3i - k|^2$: $z - 3i - k = (x - k) + (y - 3)i$. So $(x-k)^2 + (y-3)^2$.

$(x - 4 - k)^2 + y^2 = (x-k)^2 + (y-3)^2$.

Let $u = x - k$. Then $(u-4)^2 + y^2 = u^2 + (y-3)^2$.

$u^2 - 8u + 16 + y^2 = u^2 + y^2 - 6y + 9$.

$-8u + 16 = -6y + 9$.

$-8u + 6y + 7 = 0$.

$-8(x-k) + 6y + 7 = 0$.

$-8x + 8k + 6y + 7 = 0$.

$8x - 6y = 8k + 7$.

Good.

So the answer is 77.

Actually, let me double-check that these give exactly one solution (tangency), and that both are valid distinct values.

Both values of $k$ give tangent lines, each with exactly one intersection point. So two values of $k$, each giving exactly one solution $z$.

Sum = $73/4$. $m+n = 77$.

The answer is 77.