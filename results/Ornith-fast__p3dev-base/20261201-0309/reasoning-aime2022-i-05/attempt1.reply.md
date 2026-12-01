## Setting Up Coordinates

Let me place Sherry at the origin $(0,0)$, so Melanie is at $(D, 0)$ (downstream = east). The river flows east at 14 m/min, so the water velocity is $(14, 0)$.

**Finding the meeting point:** The point $P = (x, 264)$ on the north bank must be equidistant from both starting positions:
$$x^2 + 264^2 = (x-D)^2 + 264^2 \implies x = \frac{D}{2}$$

So $P = (D/2, 264)$.

## Velocity Constraints

Each swimmer's ground velocity = (swim velocity relative to water) + $(14, 0)$. The ground velocity must point along the straight-line path to $P$.

**Sherry** (speed 60 relative to water): ground velocity points toward $(D/2, 264)$, so with ground velocity $(a, b)$:
$$\frac{a}{b} = \frac{D/2}{264} \implies a = \frac{bD}{528}$$
$$(a-14)^2 + b^2 = 60^2 = 3600$$

**Melanie** (speed 80 relative to water): ground velocity points toward $(-D/2, 264)$, so with ground velocity $(c, e)$:
$$c = -\frac{eD}{528}$$
$$(c-14)^2 + e^2 = 80^2 = 6400$$

## Using Simultaneous Arrival

Both cross 264 meters vertically, so arrival times are $T_S = \frac{264}{b}$ and $T_M = \frac{264}{e}$. Simultaneous arrival means $b = e = v_y$.

Let $k = \frac{v_y D}{528}$. The equations become:
$$(k-14)^2 + v_y^2 = 3600 \qquad (1)$$
$$(k+14)^2 + v_y^2 = 6400 \qquad (2)$$

## Solving

Subtracting (1) from (2):
$$(k+14)^2 - (k-14)^2 = 2800 \implies 56k = 2800 \implies k = 50$$

Substituting into (1):
$$(50-14)^2 + v_y^2 = 3600 \implies 1296 + v_y^2 = 3600 \implies v_y = 48$$

Since $k = \frac{v_y D}{528} = 50$:
$$D = \frac{50 \cdot 528}{48} = \frac{26400}{48} = 550$$

## Verification

- **Sherry:** ground velocity $(50, 48)$; swim relative to water $(36, 48)$, magnitude $= 60$ ✓; direction $(50,48) \parallel (275, 264)$ ✓; time $= 264/48 = 5.5$ min
- **Melanie:** ground velocity $(-50, 48)$; swim relative to water $(-64, 48)$, magnitude $= 80$ ✓; direction $(-50,48) \parallel (-275, 264)$ ✓; time $= 264/48 = 5.5$ min

Both arrive simultaneously. ✓

ANSWER: 550