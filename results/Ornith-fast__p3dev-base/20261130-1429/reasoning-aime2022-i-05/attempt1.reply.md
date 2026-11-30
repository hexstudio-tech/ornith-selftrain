## Setting Up Coordinates

Let me place Sherry at the origin $(0, 0)$ and Melanie at $(D, 0)$ (downstream/east). The south bank is at $y = 0$ and the north bank at $y = 264$.

**Finding the target point:** The point $P = (x, 264)$ is equidistant from both starts:
$$x^2 + 264^2 = (x-D)^2 + 264^2 \implies x^2 = x^2 - 2Dx + D^2 \implies x = \frac{D}{2}$$

So $P = \left(\frac{D}{2}, 264\right)$, and the distance from each start to $P$ is:
$$L = \sqrt{\left(\tfrac{D}{2}\right)^2 + 264^2}$$

## Velocity Analysis

Since both swim the **same distance** $L$ and arrive **simultaneously**, their ground speeds are equal: $v_S = v_M = v$.

**Water velocity:** $(14, 0)$. The ground velocity equals swimming velocity plus water velocity, so:
$$\text{swimming velocity} = \text{ground velocity} - (14, 0)$$

**Sherry** travels along $\left(\frac{D}{2}, 264\right)$, so her ground velocity is $\frac{v}{L}\left(\frac{D}{2}, 264\right)$. Her swimming velocity is:
$$\left(\frac{v}{L}\cdot\frac{D}{2} - 14,\; \frac{v}{L}\cdot 264\right), \quad \text{magnitude } 60$$

**Melanie** travels along $\left(-\frac{D}{2}, 264\right)$, so her swimming velocity is:
$$\left(-\frac{v}{L}\cdot\frac{D}{2} - 14,\; \frac{v}{L}\cdot 264\right), \quad \text{magnitude } 80$$

## Solving the System

Let $a = \frac{v}{L}\cdot\frac{D}{2}$ and $b = \frac{v}{L}\cdot 264$:
$$(a-14)^2 + b^2 = 3600 \qquad (a+14)^2 + b^2 = 6400$$

**Subtracting** the equations:
$$(a+14)^2 - (a-14)^2 = 2800 \implies 56a = 2800 \implies a = 50$$

**Substituting back** into Sherry's equation:
$$(50-14)^2 + b^2 = 3600 \implies 1296 + b^2 = 3600 \implies b^2 = 2304 \implies b = 48$$

## Finding D

Taking the ratio:
$$\frac{a}{b} = \frac{D/2}{264} = \frac{50}{48} = \frac{25}{24}$$

Therefore:
$$\frac{D}{2} = 264 \cdot \frac{25}{24} = 11 \cdot 25 = 275 \implies D = 550$$

## Verification

With $L = \sqrt{275^2 + 264^2} = \sqrt{145321} \approx 381.2$ and $\frac{v}{L} = \frac{48}{264}$, we get $v \approx 69.3$ m/min and time $t = \frac{L}{v} = 5.5$ min.

- **Sherry's swimming velocity:** $(50-14, 48) = (36, 48)$, magnitude $\sqrt{1296+2304} = 60$ ✓
- **Melanie's swimming velocity:** $(-50-14, 48) = (-64, 48)$, magnitude $\sqrt{4096+2304} = 80$ ✓

Both times equal $5.5$ minutes. ✓

ANSWER: 550