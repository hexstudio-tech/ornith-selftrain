Let me set up coordinates. The river flows from west to east. The south bank is at $y = 0$, north bank at $y = 264$.

Melanie and Sherry sit on the south bank. Melanie is $D$ meters downstream (east) from Sherry.

Let me place Sherry at origin $(0, 0)$. Melanie at $(D, 0)$.

The river flows east at 14 m/min. So the water velocity is $(14, 0)$.

Relative to the water, Melanie swims at 80 m/min, Sherry swims at 60 m/min.

They swim in straight lines (relative to ground) to a point $P$ on the north bank that is equidistant from their starting positions.

The point $P = (x, 264)$ on the north bank.

Equidistant from Sherry $(0,0)$ and Melanie $(D, 0)$:
$x^2 + 264^2 = (x-D)^2 + 264^2$
$x^2 = (x-D)^2$
$x^2 = x^2 - 2Dx + D^2$
$0 = -2Dx + D^2$
$2Dx = D^2$
$x = D/2$.

So $P = (D/2, 264)$.

Now, each person swims in a straight line (ground path) from start to $P$. The ground velocity = water velocity + swimming velocity relative to water.

For a person, let their swimming velocity relative to water be $\vec{v}_{rel} = (a, b)$ with $|\vec{v}_{rel}| = $ their speed.

Ground velocity $= (a + 14, b)$.

The ground path is straight from start to $P$, so ground velocity is parallel to displacement.

Let me compute for Sherry.

Sherry starts at $(0,0)$, goes to $(D/2, 264)$.
Displacement direction: $(D/2, 264)$.

Ground velocity $= (a_S + 14, b_S)$ where $a_S^2 + b_S^2 = 60^2 = 3600$.

Ground velocity parallel to $(D/2, 264)$:
$\frac{a_S + 14}{D/2} = \frac{b_S}{264} = t_S$ (some parameter, actually this is the speed).

Actually, let's say ground velocity $= k_S \cdot (D/2, 264)$ for some scalar $k_S > 0$.

Then:
$a_S + 14 = k_S \cdot D/2$
$b_S = k_S \cdot 264$

And $a_S^2 + b_S^2 = 3600$.

From these:
$a_S = k_S D/2 - 14$
$b_S = 264 k_S$

$(k_S D/2 - 14)^2 + (264 k_S)^2 = 3600$.

Time for Sherry: distance / speed... Actually time = 264 / $b_S$ = 264 / (264 k_S) = 1/k_S.

Wait, let me reconsider. The time to cross is the vertical distance divided by vertical ground velocity. Vertical distance is 264.

Time for Sherry $T_S = 264 / b_S = 264/(264 k_S) = 1/k_S$.

Hmm, actually let me think again. The ground velocity magnitude is $k_S \cdot \sqrt{(D/2)^2 + 264^2}$. Time = distance/speed $= \sqrt{(D/2)^2 + 264^2} / (k_S \sqrt{(D/2)^2 + 264^2}) = 1/k_S$. Good.

For Melanie.

Melanie starts at $(D, 0)$, goes to $(D/2, 264)$.
Displacement: $(D/2 - D, 264) = (-D/2, 264)$.

Ground velocity $= (a_M + 14, b_M)$ with $a_M^2 + b_M^2 = 80^2 = 6400$.

Ground velocity $= k_M \cdot (-D/2, 264)$.

$a_M + 14 = -k_M D/2$
$b_M = 264 k_M$

$a_M = -k_M D/2 - 14$
$b_M = 264 k_M$

$(-k_M D/2 - 14)^2 + (264 k_M)^2 = 6400$.

Time for Melanie $T_M = 1/k_M$.

They arrive simultaneously: $T_S = T_M$, so $k_S = k_M = k$.

Now solve.

For Sherry:
$(k D/2 - 14)^2 + (264 k)^2 = 3600$. ... (1)

For Melanie:
$(-k D/2 - 14)^2 + (264 k)^2 = 6400$. ... (2)

Let me denote $u = k D/2$.

(1): $(u - 14)^2 + (264k)^2 = 3600$.
(2): $(-u - 14)^2 + (264k)^2 = 6400$, i.e., $(u + 14)^2 + (264k)^2 = 6400$.

Subtract (1) from (2):
$(u+14)^2 - (u-14)^2 = 6400 - 3600 = 2800$.

$(u^2 + 28u + 196) - (u^2 - 28u + 196) = 56u$.

$56u = 2800 \Rightarrow u = 50$.

So $k D/2 = 50$, meaning $kD = 100$.

Now plug into (1):
$(50 - 14)^2 + (264k)^2 = 3600$
$36^2 + (264k)^2 = 3600$
$1296 + (264k)^2 = 3600$
$(264k)^2 = 2304$
$264k = 48$ (positive).
$k = 48/264 = 2/11$.

Then $D = 100/k = 100 \cdot 11/2 = 550$.

Let me verify.

$k = 2/11$.
$D = 550$.
$D/2 = 275$.

Sherry:
$a_S = u - 14 = 50 - 14 = 36$.
$b_S = 264 k = 48$.
Check speed: $36^2 + 48^2 = 1296 + 2304 = 3600 = 60^2$. Good.
Ground velocity: $(36 + 14, 48) = (50, 48)$.
Direction: $(50, 48)$. Should be parallel to $(275, 264)$.
$50/275 = 0.1818...$, $48/264 = 0.1818...$. Good.

Time Sherry: $264/48 = 5.5$ min.

Melanie:
$a_M = -u - 14 = -50 - 14 = -64$.
$b_M = 48$.
Check speed: $64^2 + 48^2 = 4096 + 2304 = 6400 = 80^2$. Good.
Ground velocity: $(-64 + 14, 48) = (-50, 48)$.
Direction parallel to $(-275, 264)$? $-50/-275 = 0.1818$, $48/264 = 0.1818$. Good.

Time Melanie: $264/48 = 5.5$ min. 

Both times equal. 

$D = 550$.

Wait, let me double-check the point is on north bank and everything is consistent.

$P = (275, 264)$.

Distance from Sherry $(0,0)$: $\sqrt{275^2 + 264^2} = \sqrt{75625 + 69696} = \sqrt{145321} = 381.21...$

Distance from Melanie $(550, 0)$: $\sqrt{(275-550)^2 + 264^2} = \sqrt{275^2 + 264^2}$ = same. Good, equidistant.

$D = 550$.

Actually, let me reconsider whether the swimming speed relative to water should be used correctly. Yes, the velocity relative to water has magnitude equal to swimmer's speed, and we add the river current.

The answer is $D = 550$.

Let me just double check the arithmetic once more.

$56u = 2800$, $u = 50$. ✓.

$(50-14)^2 = 36^2 = 1296$. ✓.
$3600 - 1296 = 2304$. $\sqrt{2304} = 48$. ✓.
$264k = 48$, $k = 48/264$. Simplify: divide by 24: $2/11$. ✓.
$kD = 100 \Rightarrow D = 100/(2/11) = 100 \cdot 11/2 = 550$. ✓.

$D = 550$.