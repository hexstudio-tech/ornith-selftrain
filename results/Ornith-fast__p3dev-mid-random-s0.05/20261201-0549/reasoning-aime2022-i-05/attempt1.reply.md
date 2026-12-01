## Setting Up Coordinates

Let me place Sherry at the origin $(0, 0)$, so Melanie starts at $(D, 0)$ (downstream/east). The north bank is at $y = 264$, and the river flows east at $(14, 0)$ m/min.

**Finding the endpoint:** The endpoint $(x, 264)$ must be equidistant from both starting points:
$$x^2 + 264^2 = (x-D)^2 + 264^2 \implies x^2 = (x-D)^2 \implies x = \frac{D}{2}$$

So both swim to $\left(\frac{D}{2}, 264\right)$.

## Velocity Equations

Let $T$ be the common travel time. Each swimmer's **ground velocity** = **water velocity** $+$ river velocity $(14, 0)$.

**Sherry** (water speed 60): ground velocity is $\frac{(D/2,\ 264)}{T}$, so her water velocity is
$$\left(\frac{D}{2T} - 14,\ \frac{264}{T}\right), \quad \text{magnitude}^2 = 60^2 = 3600$$

**Melanie** (water speed 80): ground velocity is $\frac{(D/2 - D,\ 264)}{T} = \frac{(-D/2,\ 264)}{T}$, so her water velocity is
$$\left(-\frac{D}{2T} - 14,\ \frac{264}{T}\right), \quad \text{magnitude}^2 = 80^2 = 6400$$

This gives:
$$\left(\frac{D}{2T} - 14\right)^2 + \left(\frac{264}{T}\right)^2 = 3600 \quad (1)$$
$$\left(\frac{D}{2T} + 14\right)^2 + \left(\frac{264}{T}\right)^2 = 6400 \quad (2)$$

## Solving

**Subtract (1) from (2):** Using $a^2 - b^2$ with $a = \frac{D}{2T}+14$, $b = \frac{D}{2T}-14$:
$$\left(\frac{D}{T}\right)(28) = 2800 \implies \frac{D}{T} = 100 \implies T = \frac{D}{100}$$

**Substitute back:** With $T = D/100$:
$$\frac{D}{2T} = 50, \qquad \frac{264}{T} = \frac{26400}{D}$$

Plugging into equation (1):
$$(50 - 14)^2 + \left(\frac{26400}{D}\right)^2 = 3600$$
$$1296 + \left(\frac{26400}{D}\right)^2 = 3600 \implies \left(\frac{26400}{D}\right)^2 = 2304$$
$$\frac{26400}{D} = 48 \implies D = 550$$

## Verification

With $D = 550$, $T = 5.5$ min:
- **Sherry:** water velocity $= (50-14, 48) = (36, 48)$, magnitude $= 60$ ✓
- **Melanie:** water velocity $= (-50-14, 48) = (-64, 48)$, magnitude $= 80$ ✓

Both reach $\left(275, 264\right)$ simultaneously.

ANSWER: 550