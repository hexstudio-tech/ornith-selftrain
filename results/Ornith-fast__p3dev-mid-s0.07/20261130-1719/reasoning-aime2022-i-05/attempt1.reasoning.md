Let me set up coordinates.

The river flows west to east. South bank is at $y = 0$, north bank at $y = 264$.

The river velocity is $\vec{v}_{river} = (14, 0)$ (east is positive $x$).

Melney starts at position $(0, 0)$ (let's put Sherry at origin, Melanie downstream).

Wait, let me define:
- Sherry starts at $S = (0, 0)$.
- Melanie starts at $M = (D, 0)$ (downstream, i.e., east).

They swim to a point $P = (x, 264)$ on the north bank equidistant from their starting positions.

Equidistant: $|P - S| = |P - M|$.

$(x-0)^2 + 264^2 = (x - D)^2 + 264^2$
$x^2 = (x-D)^2 = x^2 - 2Dx + D^2$
$0 = -2Dx + D^2$
$2Dx = D^2$
$x = D/2$.

So $P = (D/2, 264)$.

Now, each swimmer has a velocity relative to water, plus river velocity. The resulting displacement over time $t$.

For a swimmer, displacement = $(\vec{v}_{rel} + \vec{v}_{river}) t$.

The displacement must go from start to $P$.

Melanie: relative speed 80, starts at $(D, 0)$, ends at $(D/2, 264)$.
Displacement: $(D/2 - D, 264) = (-D/2, 264)$.

Let Melanie's relative velocity be $\vec{u}_1 = (u_{1x}, u_{1y})$ with $u_{1x}^2 + u_{1y}^2 = 80^2 = 6400$.

Total velocity: $(u_{1x} + 14, u_{1y})$.

Time $t_1$:
$(u_{1x} + 14) t_1 = -D/2$
$u_{1y} t_1 = 264$

The magnitude of total displacement: $\sqrt{(D/2)^2 + 264^2}$. Since total speed is... wait, total speed = $|\vec{u}_1 + \vec{v}_{river}|$.

Actually, the total velocity magnitude times time = displacement magnitude.

$|\vec{u}_1 + \vec{v}_{river}| \cdot t_1 = \sqrt{(D/2)^2 + 264^2}$.

Hmm, but I need to relate.

Let me use the components.

For Melanie:
Total velocity $\vec{V}_1 = (u_{1x} + 14, u_{1y})$.
$t_1 = 264 / u_{1y}$.
$(u_{1x} + 14) \cdot 264/u_{1y} = -D/2$.

Also $u_{1x}^2 + u_{1y}^2 = 6400$.

For Sherry:
Relative speed 60, starts at $(0,0)$, ends at $(D/2, 264)$.
Displacement: $(D/2, 264)$.
$\vec{u}_2 = (u_{2x}, u_{2y})$, $u_{2x}^2 + u_{2y}^2 = 3600$.
$\vec{V}_2 = (u_{2x} + 14, u_{2y})$.
$t_2 = 264/u_{2y}$.
$u_{2x} \cdot 264/u_{2y} = D/2$.

Since $t_1 = t_2$:
$264/u_{1y} = 264/u_{2y}$, so $u_{1y} = u_{2y}$.

Let $h = u_{1y} = u_{2y}$.

Melanie:
$(u_{1x} + 14) \cdot 264/h = -D/2$ ... (A)
$u_{1x}^2 + h^2 = 6400$ ... (B)

Sherry:
$u_{2x} \cdot 264/h = D/2$ ... (C)
$u_{2x}^2 + h^2 = 3600$ ... (D)

From (A): $u_{1x} + 14 = -D h / (2 \cdot 264)$.
From (C): $u_{2x} = D h / (2 \cdot 264)$.

Let $k = D h / (2 \cdot 264) = D h / 528$.

Then $u_{2x} = k$, $u_{1x} = -k - 14$.

From (D): $k^2 + h^2 = 3600$.
From (B): $(-k-14)^2 + h^2 = 6400$, i.e., $(k+14)^2 + h^2 = 6400$.

Subtract: $(k+14)^2 - k^2 = 6400 - 3600 = 2800$.
$k^2 + 28k + 196 - k^2 = 2800$
$28k + 196 = 2800$
$28k = 2604$
$k = 93$.

Then $h^2 = 3600 - 93^2 = 3600 - 8649$. Wait that's negative! $93^2 = 8649$. That's bigger than 3600. Negative. Problem.

Hmm, something is wrong. Let me reconsider.

Wait, maybe I have the direction of the river or the geometry wrong. Let me reconsider.

Actually, wait. Let me reconsider the geometry. The point P is equidistant from both start points. Sherry at $(0,0)$, Melanie at $(D, 0)$. P at $(D/2, 264)$.

Melney is downstream (east), so she's at $(D, 0)$. The target is at $(D/2, 264)$, which is upstream of Melanie (since $D/2 < D$). So Melanie must swim upstream (negative x). Good, $u_{1x}$ negative.

Sherry at $(0,0)$, target at $(D/2, 264)$, which is downstream of Sherry. So Sherry swims downstream (positive x). Good.

The issue is the magnitudes. Let me reconsider.

Hmm, the problem is that $u_{2x} = k = 93$ but $u_{2x}^2 + h^2 = 3600$ requires $h^2 = 3600 - 8649 < 0$.

So something's off. Let me reconsider.

Wait, maybe I mislabeled. Let me recompute.

Actually, let me recompute the displacement magnitudes.

Total displacement for Sherry: $\sqrt{(D/2)^2 + 264^2}$.
Total displacement for Melanie: $\sqrt{(D/2)^2 + 264^2}$. Same magnitude (by symmetry).

Total speed for Sherry: $|\vec{u}_2 + \vec{v}_{river}|$.
Total speed for Melanie: $|\vec{u}_1 + \vec{v}_{river}|$.

Time = displacement / speed.

For Sherry: $t_2 = \frac{\sqrt{(D/2)^2 + 264^2}}{|\vec{u}_2 + \vec{v}_{river}|}$.

Hmm, I need to think about the total speed.

Actually let me redo with the component approach but double-check the algebra.

Sherry: start $(0,0)$, target $(D/2, 264)$.
$\vec{V}_2 = (u_{2x} + 14, u_{2y})$.
$t_2 = 264 / u_{2y}$.
$x$-displacement: $(u_{2x} + 14) t_2 = D/2$.

So $(u_{2x} + 14) \cdot 264/u_{2y} = D/2$. ... (C')

Wait, I made an error before! I forgot the $+14$ in Sherry's x-equation.

Let me redo.

Sherry:
$(u_{2x} + 14) \cdot 264/u_{2y} = D/2$ ... (C')
$u_{2x}^2 + u_{2y}^2 = 3600$ ... (D)

Melanie:
$(u_{1x} + 14) \cdot 264/u_{1y} = -D/2$ ... (A)
$u_{1x}^2 + u_{1y}^2 = 6400$ ... (B)

$t_1 = t_2 \Rightarrow u_{1y} = u_{2y} = h$.

Sherry x: $(u_{2x} + 14) \cdot 264/h = D/2$.
Melanie x: $(u_{1x} + 14) \cdot 264/h = -D/2$.

Let $k = D h / 528$.

Sherry: $u_{2x} + 14 = k \Rightarrow u_{2x} = k - 14$.
Melanie: $u_{1x} + 14 = -k \Rightarrow u_{1x} = -k - 14$.

(D): $(k-14)^2 + h^2 = 3600$.
(B): $(-k-14)^2 + h^2 = 6400$, i.e., $(k+14)^2 + h^2 = 6400$.

Subtract: $(k+14)^2 - (k-14)^2 = 2800$.
$(k^2 + 28k + 196) - (k^2 - 28k + 196) = 56k = 2800$.
$k = 50$.

$h^2 = 3600 - (k-14)^2 = 3600 - (36)^2 = 3600 - 1296 = 2304$.
$h = 48$.

$D = 528 k / h = 528 \cdot 50 / 48$.

$528 \cdot 50 = 26400$. $26400 / 48 = 550$.

$D = 550$.

Let me verify.

$h = 48$.
$k = 50$.
$D = 550$.

Sherry: $u_{2x} = k - 14 = 36$, $u_{2y} = 48$. Check speed: $36^2 + 48^2 = 1296 + 2304 = 3600 = 60^2$. ✓
Total velocity: $(36 + 14, 48) = (50, 48)$. Speed: $\sqrt{2500 + 2304} = \sqrt{4804}$.
Time: $264/48 = 5.5$ min.
$x$-displacement: $50 \cdot 5.5 = 275 = D/2 = 275$. ✓ ($D = 550$)

Melanie: $u_{1x} = -k - 14 = -64$, $u_{1y} = 48$. Speed: $64^2 + 48^2 = 4096 + 2304 = 6400 = 80^2$. ✓
Total velocity: $(-64 + 14, 48) = (-50, 48)$. Speed: $\sqrt{2500 + 2304} = \sqrt{4804}$.
Start: $(550, 0)$. Time: 5.5 min.
$x$: $550 + (-50)(5.5) = 550 - 275 = 275 = D/2$. ✓
$y$: $0 + 48 \cdot 5.5 = 264$. ✓

Both arrive at $(275, 264)$ simultaneously.

$D = 550$.

Let me double check the equidistance.
Start points: Sherry $(0,0)$, Melanie $(550, 0)$. Target $(275, 264)$.
Distance from Sherry: $\sqrt{275^2 + 264^2} = \sqrt{75625 + 69696} = \sqrt{145321}$.
Distance from Melanie: $\sqrt{(275-550)^2 + 264^2} = \sqrt{(-275)^2 + 264^2} = \sqrt{75625 + 69696} = \sqrt{145321}$. ✓

Great, $D = 550$.