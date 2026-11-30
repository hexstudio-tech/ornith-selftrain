## Setting Up Coordinates

Let the south bank be at $y = 0$ and north bank at $y = 264$. The river flows east (positive $x$) at $(14, 0)$.

**Starting positions:**
- Sherry at $S = (0, 0)$
- Melanie at $M = (D, 0)$ (downstream)

**Finding the meeting point** $P = (x, 264)$ equidistant from both starts:
$$x^2 + 264^2 = (x-D)^2 + 264^2 \implies x = \frac{D}{2}$$

## Velocity Equations

Each swimmer's ground velocity = (relative velocity) + $(14, 0)$. Since both cross the 264 m width with vertical component $h$ and arrive simultaneously, they share the same $h$.

**Sherry** (speed 60), displacement $\left(\tfrac{D}{2}, 264\right)$:
$$\left(u_{2x} + 14\right)\frac{264}{h} = \frac{D}{2}, \qquad u_{2x}^2 + h^2 = 3600$$

**Melanie** (speed 80), displacement $\left(-\tfrac{D}{2}, 264\right)$:
$$\left(u_{1x} + 14\right)\frac{264}{h} = -\frac{D}{2}, \qquad u_{1x}^2 + h^2 = 6400$$

## Solving

Let $k = \dfrac{Dh}{528}$:
- Sherry: $u_{2x} + 14 = k \implies u_{2x} = k - 14$
- Melanie: $u_{1x} + 14 = -k \implies u_{1x} = -k - 14$

Subtracting the two speed equations:
$$(k+14)^2 - (k-14)^2 = 6400 - 3600$$
$$56k = 2800 \implies k = 50$$

Then:
$$h^2 = 3600 - (50-14)^2 = 3600 - 1296 = 2304 \implies h = 48$$

$$D = \frac{528 \cdot 50}{48} = 550$$

## Verification

- **Sherry:** $(36, 48)$, total velocity $(50, 48)$, speed $\sqrt{4804}$, time $= 264/48 = 5.5$ min → lands at $(275, 264)$
- **Melanie:** $(-64, 48)$, total velocity $(-50, 48)$, speed $\sqrt{4804}$, time $= 5.5$ min → lands at $(275, 264)$

Both meet at $\left(275, 264\right)$, equidistant from starts. ✓

ANSWER: 550