## Setting Up Coordinates

Let the river flow in the +x direction (west to east), with the south bank at $y=0$ and north bank at $y=264$.

- **Sherry** starts at $(0, 0)$, swim speed relative to water = 60 m/min
- **Melanie** starts at $(D, 0)$ (downstream), swim speed relative to water = 80 m/min  
- River current velocity: $(14, 0)$

## Finding the Meeting Point

They reach point $P = (x, 264)$, equidistant from both starts:

$$x^2 + 264^2 = (x-D)^2 + 264^2 \implies x^2 = x^2 - 2Dx + D^2 \implies x = \frac{D}{2}$$

## Velocity Equations

Since both arrive simultaneously, let $T$ be the time. Writing ground velocity as displacement divided by $T$, and subtracting the current $(14,0)$ to get the swim velocity:

**Sherry** (direction $(D/2, 264)$):
$$\left(\tfrac{D}{2T} - 14\right)^2 + \left(\tfrac{264}{T}\right)^2 = 60^2$$

**Melanie** (direction $(-D/2, 264)$):
$$\left(-\tfrac{D}{2T} - 14\right)^2 + \left(\tfrac{264}{T}\right)^2 = 80^2$$

Let $a = \frac{D}{2T}$ and $b = \frac{264}{T}$:

$$(a-14)^2 + b^2 = 3600$$
$$(a+14)^2 + b^2 = 6400$$

## Solving

Subtracting the equations:
$$(a+14)^2 - (a-14)^2 = 2800 \implies 56a = 2800 \implies a = 50$$

Substituting back:
$$(50-14)^2 + b^2 = 3600 \implies 1296 + b^2 = 3600 \implies b^2 = 2304 \implies b = 48$$

Now:
$$\frac{264}{T} = 48 \implies T = 5.5 \text{ min}$$
$$\frac{D}{2T} = 50 \implies D = 100 \times 5.5 = 550$$

## Verification

- **Sherry:** ground velocity $(50, 48)$; swim velocity $(36, 48)$, magnitude $\sqrt{1296+2304}=60$ ✓
- **Melanie:** ground velocity $(-50, 48)$; swim velocity $(-64, 48)$, magnitude $\sqrt{4096+2304}=80$ ✓
- Both travel distance $\sqrt{275^2+264^2} \approx 381.2$ m at ground speed $\sqrt{4804}\approx 69.3$, taking $5.5$ min ✓

ANSWER: 550