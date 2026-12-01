Let me set up coordinates. The river flows west to east. The south bank is at $y = 0$, north bank at $y = 264$.

Melanie and Sherry sit on the south bank. Melanie is a distance $D$ meters downstream (east) from Sherry.

Let me place Sherry at origin $(0, 0)$. Then Melanie is at $(D, 0)$ (downstream = east).

The river flows west to east at 14 m/min, so the water velocity is $(14, 0)$ relative to ground.

Relative to the water, Melanie swims at 80 m/min, Sherry swims at 60 m/min.

They swim in straight lines (relative to ground) to a point on the north bank equidistant from their starting positions.

Let the meeting point be $P = (x, 264)$ on the north bank.

Equidistant: distance from Sherry's start $(0,0)$ to $P$ equals distance from Melanie's start $(D, 0)$ to $P$.

$\sqrt{x^2 + 264^2} = \sqrt{(x-D)^2 + 264^2}$

$x^2 = (x-D)^2 = x^2 - 2xD + D^2$

$0 = -2xD + D^2$, so $2xD = D^2$, $x = D/2$ (assuming $D \neq 0$).

So the point is $P = (D/2, 264)$.

Now, each swims in a straight line relative to the ground from start to $P$. But they're carried by the current.

The swimmer's velocity relative to ground = swimmer's velocity relative to water + water velocity.

The speed relative to water is fixed (80 for Melanie, 60 for Sherry). The direction relative to water is what they choose.

For the path relative to ground to be a straight line from start to $P$, the ground velocity must point from start to $P$.

Let me think about Sherry first. Sherry starts at $(0,0)$, ends at $P = (D/2, 264)$.

Ground velocity direction: $(D/2, 264)$ normalized.

Ground velocity = (swim velocity relative to water) + (14, 0).

The swim velocity relative to water has magnitude 60.

Let the ground velocity be $\vec{v}_g$. Then $\vec{v}_g - (14, 0) = $ swim velocity relative to water, which has magnitude 60.

So $|\vec{v}_g - (14,0)| = 60$.

The ground velocity points in direction $(D/2, 264)$. Let the ground speed be $s_S$ (Sherry's ground speed). Then $\vec{v}_g = s_S \cdot \frac{(D/2, 264)}{\sqrt{(D/2)^2 + 264^2}}$.

Let $L = \sqrt{(D/2)^2 + 264^2}$ be the straight-line distance from Sherry's start to $P$.

The time for Sherry is $T_S = L / s_S$.

Hmm, let me use the velocity constraint.

$\vec{v}_g = (v_x, v_y)$ with $v_y > 0$.

The direction is $(D/2, 264)$, so $\frac{v_x}{v_y} = \frac{D/2}{264}$.

Swim relative to water: $(v_x - 14, v_y)$, magnitude 60.

$(v_x - 14)^2 + v_y^2 = 60^2 = 3600$.

Also time to cross: the y-displacement is 264, so $T_S = 264 / v_y$.

Similarly for Melanie: starts at $(D, 0)$, ends at $(D/2, 264)$.

Ground velocity direction: $(D/2 - D, 264) = (-D/2, 264)$.

Swim relative to water: $(v_x - 14, v_y)$, magnitude 80.

$(v_x - 14)^2 + v_y^2 = 80^2 = 6400$.

Time for Melanie: $T_M = 264 / v_y^M$ where $v_y^M$ is Melanie's y-component of ground velocity.

Wait, but both arrive simultaneously, so $T_S = T_M$.

Let me denote for Sherry: ground velocity $(a, b)$ with direction $(D/2, 264)$.

$\frac{a}{b} = \frac{D/2}{264}$, so $a = b \cdot \frac{D/2}{264} = \frac{bD}{528}$.

Constraint: $(a - 14)^2 + b^2 = 3600$.

Time $T_S = 264/b$.

For Melanie: ground velocity $(c, e)$ with direction $(-D/2, 264)$.

$\frac{c}{e} = \frac{-D/2}{264}$, so $c = -e \cdot \frac{D/2}{264} = -\frac{eD}{528}$.

Constraint: $(c - 14)^2 + e^2 = 6400$.

Time $T_M = 264/e$.

For simultaneous arrival: $T_S = T_M$, so $264/b = 264/e$, thus $b = e$.

So both have the same y-component of ground velocity. Let's call it $b = e = v_y$.

Now for Sherry:
$a = \frac{v_y D}{528}$
$(a - 14)^2 + v_y^2 = 3600$.

For Melanie:
$c = -\frac{v_y D}{528}$
$(c - 14)^2 + v_y^2 = 6400$.

Let me denote $k = \frac{v_y D}{528}$.

Sherry: $(k - 14)^2 + v_y^2 = 3600$. ... (1)
Melanie: $(-k - 14)^2 + v_y^2 = 6400$, i.e., $(k + 14)^2 + v_y^2 = 6400$. ... (2)

Subtract (1) from (2):
$(k+14)^2 - (k-14)^2 = 6400 - 3600 = 2800$.

$(k^2 + 28k + 196) - (k^2 - 28k + 196) = 56k = 2800$.

$k = 50$.

So $k = 50$, meaning $\frac{v_y D}{528} = 50$, so $v_y D = 50 \cdot 528 = 26400$.

From (1): $(50 - 14)^2 + v_y^2 = 3600$.
$36^2 + v_y^2 = 3600$.
$1296 + v_y^2 = 3600$.
$v_y^2 = 2304$.
$v_y = 48$.

So $v_y D = 26400$, $v_y = 48$, thus $D = 26400 / 48 = 550$.

Let me verify: $D = 550$.

Check Sherry: $k = 50$, $a = 50$, $b = 48$. Ground velocity $(50, 48)$. Speed $= \sqrt{2500 + 2304} = \sqrt{4804} \approx 69.3$. Swim relative to water: $(50 - 14, 48) = (36, 48)$, magnitude $= \sqrt{1296 + 2304} = \sqrt{3600} = 60$. ✓

Direction: $(50, 48)$ should be parallel to $(D/2, 264) = (275, 264)$. $\frac{50}{48} = 1.0417$, $\frac{275}{264} = 1.0417$. ✓ Great.

Time for Sherry: $264/48 = 5.5$ min. Distance $= \sqrt{275^2 + 264^2} = \sqrt{75625 + 69696} = \sqrt{145321} = 381.2...$. Let me compute: $381^2 = 145161$, $382^2 = 145924$. So about 381.2. Speed $= 381.2/5.5 = 69.3$. ✓ matches $\sqrt{4804}$.

Check Melanie: $c = -50$, $e = 48$. Ground velocity $(-50, 48)$. Swim relative to water: $(-50 - 14, 48) = (-64, 48)$, magnitude $= \sqrt{4096 + 2304} = \sqrt{6400} = 80$. ✓

Direction: $(-50, 48)$ parallel to $(-D/2, 264) = (-275, 264)$. $\frac{-50}{48} = -1.0417$, $\frac{-275}{264} = -1.0417$. ✓

Time for Melanie: $264/48 = 5.5$ min. ✓

Great, $D = 550$.

The answer is 550.