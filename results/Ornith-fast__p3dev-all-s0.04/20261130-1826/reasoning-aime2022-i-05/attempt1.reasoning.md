Let me set up coordinates. The river flows from west to east. The south bank is at $y = 0$, north bank at $y = 264$.

Sherry starts at origin $(0, 0)$.
Melanie starts at $(D, 0)$ (downstream, i.e., east).

The river flows east at 14 m/min, so the water velocity is $(14, 0)$.

Swimming relative to water:
- Melanie: speed 80 relative to water.
- Sherry: speed 60 relative to water.

They swim in straight lines (relative to ground) to a point $P$ on the north bank, equidistant from their starting positions.

Let the target point be $P = (x, 264)$.

Equidistant condition:
Distance from Sherry: $\sqrt{x^2 + 264^2}$
Distance from Melanie: $\sqrt{(x - D)^2 + 264^2}$

Set equal:
$x^2 = (x-D)^2$
$x^2 = x^2 - 2Dx + D^2$
$0 = -2Dx + D^2$
$2Dx = D^2$
$x = D/2$.

So the target point is at $(D/2, 264)$.

Now, the ground velocity = water velocity + swimming velocity relative to water.

For each swimmer, the ground velocity must point from start to P, and the time is distance/ground speed.

Let me parametrize. For a swimmer starting at $(x_0, 0)$, swimming to $(D/2, 264)$.

Ground displacement: $(D/2 - x_0, 264)$.

The ground velocity is $(v_x, v_y)$ with:
- $v_x = 14 + (\text{swim}_x)$
- $v_y = (\text{swim}_y)$
- $(\text{swim}_x)^2 + (\text{swim}_y)^2 = s^2$ (swim speed).

The ground velocity is parallel to the displacement:
$\frac{v_x}{D/2 - x_0} = \frac{v_y}{264} = \frac{1}{t}$ where $t$ is time.

So $v_x = (D/2 - x_0)/t$, $v_y = 264/t$.

Swim components:
$\text{swim}_x = v_x - 14 = (D/2 - x_0)/t - 14$
$\text{swim}_y = v_y = 264/t$

Speed equation:
$[(D/2 - x_0)/t - 14]^2 + (264/t)^2 = s^2$

Let me denote for Sherry: $x_0 = 0$, $s = 60$.
Displacement: $(D/2, 264)$.

Sherry:
$[(D/2)/t - 14]^2 + (264/t)^2 = 60^2 = 3600$

For Melanie: $x_0 = D$, $s = 80$.
Displacement: $(D/2 - D, 264) = (-D/2, 264)$.

Melanie:
$[(-D/2)/t - 14]^2 + (264/t)^2 = 80^2 = 6400$

Both have same time $t$.

Let me expand.

Sherry:
$(D/(2t) - 14)^2 + (264/t)^2 = 3600$

Let $a = D/2$.

Sherry: $(a/t - 14)^2 + (264/t)^2 = 3600$
$a^2/t^2 - 28a/t + 196 + 264^2/t^2 = 3600$

Melanie: $(-a/t - 14)^2 + (264/t)^2 = 6400$
$(a/t + 14)^2 + 264^2/t^2 = 6400$
$a^2/t^2 + 28a/t + 196 + 264^2/t^2 = 6400$

Subtract Sherry from Melanie:
$(a^2/t^2 + 28a/t + 196 + 264^2/t^2) - (a^2/t^2 - 28a/t + 196 + 264^2/t^2) = 6400 - 3600$
$56a/t = 2800$
$a/t = 50$

So $a/t = 50$, meaning $D/(2t) = 50$, $D = 100t$.

Now plug into Sherry's equation.

$a/t = 50$. So $a = 50t$.

Sherry: $(50 - 14)^2 + (264/t)^2 = 3600$
$36^2 + 264^2/t^2 = 3600$
1296 + 69696/t^2 = 3600
69696/t^2 = 2304
t^2 = 69696/2304

Compute: 69696/2304.

2304 × 30 = 69120. 69696 - 69120 = 576. 576/2304 = 0.25. So t^2 = 30.25.

t = 5.5.

Then D = 100t = 100 × 5.5 = 550.

Let me verify.

D = 550. Target point x = 275.

Sherry starts at (0,0), target (275, 264).
Ground velocity components: v_x = 275/5.5 = 50, v_y = 264/5.5 = 48.
Swim relative to water: swim_x = 50 - 14 = 36, swim_y = 48.
Speed = sqrt(36^2 + 48^2) = sqrt(1296 + 2304) = sqrt(3600) = 60. ✓

Melanie starts at (550, 0), target (275, 264).
Ground velocity: v_x = (275-550)/5.5 = -275/5.5 = -50, v_y = 48.
Swim: swim_x = -50 - 14 = -64, swim_y = 48.
Speed = sqrt(64^2 + 48^2) = sqrt(4096 + 2304) = sqrt(6400) = 80. ✓

Time = 5.5 min for both. ✓

Equidistant: 
Sherry to P: sqrt(275^2 + 264^2) = sqrt(75625 + 69696) = sqrt(145321) = 381.25...
Let me compute: 275^2 = 75625. 264^2 = 69696. Sum = 145321. sqrt = 381.2...
381^2 = 145161. 382^2 = 145924. So ~381.2.

Melanie to P: sqrt((275-550)^2 + 264^2) = sqrt(275^2 + 264^2) = same. ✓

Great. D = 550.

Wait, let me double check the distance calculations.

275^2 = 75625.
264^2 = 69696.
Sum = 145321.

Distance = sqrt(145321) ≈ 381.22.

Both start points equidistant. Good.

D = 550.