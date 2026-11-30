## Setting Up Coordinates

Let me place the origin at Sherry's position on the south bank:
- **Sherry** starts at $(0, 0)$
- **Melanie** starts at $(D, 0)$ (downstream = east)
- River flows east at $(14, 0)$; north bank is at $y = 264$

**Finding the meeting point.** The point $P = (x, 264)$ must be equidistant from both starters:
$$x^2 + 264^2 = (x-D)^2 + 264^2 \implies x = \frac{D}{2}$$

So $P = \left(\tfrac{D}{2}, 264\right)$.

## Velocity Analysis

Each swimmer's ground velocity = (swim velocity relative to water) + $(14, 0)$, and it must point along the displacement.

**Sherry** (speed 60), displacement $\left(\tfrac{D}{2}, 264\right)$:
$$a_S + 14 = k\cdot\tfrac{D}{2}, \quad b_S = 264k, \quad a_S^2 + b_S^2 = 3600$$

**Melanie** (speed 80), displacement $\left(-\tfrac{D}{2}, 264\right)$:
$$a_M + 14 = -k\cdot\tfrac{D}{2}, \quad b_M = 264k, \quad a_M^2 + b_M^2 = 6400$$

Since they arrive simultaneously, both have the same vertical velocity $b = 264k$, giving **equal times** $T = \frac{264}{264k} = \frac{1}{k}$.

## Solving

Let $u = \frac{kD}{2}$.

**Sherry:** $(u-14)^2 + (264k)^2 = 3600$  
**Melanie:** $(u+14)^2 + (264k)^2 = 6400$

**Subtracting:**
$$(u+14)^2 - (u-14)^2 = 2800 \implies 56u = 2800 \implies u = 50$$

**Substituting into Sherry's equation:**
$$(50-14)^2 + (264k)^2 = 3600$$
$$1296 + (264k)^2 = 3600 \implies (264k)^2 = 2304 \implies 264k = 48$$

So $k = \frac{48}{264} = \frac{2}{11}$, and since $uD = 2u\cdot\frac{D}{2} = 2u \cdot u/k$... actually $kD = 2u = 100$:
$$D = \frac{100}{k} = 100 \cdot \frac{11}{2} = 550$$

## Verification

- **Sherry:** swim velocity $(36, 48)$, speed $= 60$ ✓; ground velocity $(50, 48)$, time $= 264/48 = 5.5$ min
- **Melanie:** swim velocity $(-64, 48)$, speed $= 80$ ✓; ground velocity $(-50, 48)$, time $= 264/48 = 5.5$ min ✓

Both travel to $P = (275, 264)$, equidistant, arriving simultaneously.

ANSWER: 550