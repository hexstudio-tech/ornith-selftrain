## Setting Up Coordinates

Let me place Sherry at the origin $(0,0)$ and Melanie at $(D, 0)$ (downstream = east). The river flows east at $14$ m/min, so the current velocity is $(14, 0)$.

**Finding the meeting point P:** The point $P = (x, 264)$ is equidistant from both starts:
$$x^2 + 264^2 = (x-D)^2 + 264^2 \implies x^2 = (x-D)^2 \implies x = \frac{D}{2}$$

## Key Observation: Vertical Speeds Match

Since both cross the same $264$ m width and arrive simultaneously, their **vertical ground speeds** are equal:
$$t = \frac{264}{w}, \quad \text{where } w = \text{vertical ground speed}$$

Since the current is purely horizontal, the vertical swimming velocity equals the vertical ground velocity. Using swimming speed magnitudes:
$$s_{M,x} = \pm\sqrt{80^2 - w^2}, \qquad s_{S,x} = \pm\sqrt{60^2 - w^2}$$

## Applying Horizontal Displacements

**Sherry** goes from $(0,0)$ to $(D/2, 264)$:
$$(s_{S,x} + 14)\cdot \frac{264}{w} = \frac{D}{2} \quad (1)$$

**Melanie** goes from $(D,0)$ to $(D/2, 264)$, moving westward, so $s_{M,x} = -\sqrt{6400 - w^2}$:
$$(s_{M,x} + 14)\cdot \frac{264}{w} = -\frac{D}{2} \quad (2)$$

**Adding (1) and (2):**
$$(s_{S,x} + s_{M,x} + 28)\cdot \frac{264}{w} = 0 \implies s_{S,x} = -28 - s_{M,x}$$

## Solving for w

Substituting $s_{M,x} = -\sqrt{6400 - w^2}$:
$$s_{S,x} = -28 + \sqrt{6400 - w^2}$$

Using $s_{S,x}^2 = 3600 - w^2$:
$$\left(-28 + \sqrt{6400 - w^2}\right)^2 = 3600 - w^2$$
$$784 - 56\sqrt{6400 - w^2} + 6400 - w^2 = 3600 - w^2$$
$$56\sqrt{6400 - w^2} = 3584 \implies \sqrt{6400 - w^2} = 64$$
$$w^2 = 2304 \implies w = 48$$

## Computing D

This gives:
$$s_{M,x} = -64, \qquad s_{S,x} = -28 + 64 = 36$$

Therefore:
$$D = (s_{S,x} - s_{M,x})\cdot \frac{264}{w} = (36 - (-64))\cdot \frac{264}{48} = 100 \cdot 5.5 = 550$$

## Verification

- **Time:** $t = 264/48 = 5.5$ min
- **Sherry:** swim $(36,48)$ [speed $60$ ✓], ground $(50,48)$, lands at $x = 50(5.5) = 275$
- **Melanie:** swim $(-64,48)$ [speed $80$ ✓], ground $(-50,48)$, lands at $x = 550 - 50(5.5) = 275$ ✓

Both reach $(275, 264)$ simultaneously!

ANSWER: 550