## Setting Up Coordinates

Place the center $O$ at the origin. With circumradius $R = 18$:
- $A = (0, 18)$
- $B = (-9\sqrt{3}, -9)$  
- $C = (9\sqrt{3}, -9)$

**Finding $\omega_A$:** Center lies on the bisector from $A$ (the $y$-axis) at $(0, 18-d)$, with $r_A = d\sin 30° = d/2$.

Internal tangency: $|OP_A| = R - r_A$. Since $d > 18$:
$$d - 18 = 18 - \tfrac{d}{2} \implies d = 24, \quad r_A = 12$$
$$\boxed{\omega_A: \text{ center } (0,-6), \text{ radius } 12}$$

By symmetry (120° rotations):
$$\omega_B: \text{ center } (3\sqrt{3}, 3), \qquad \omega_C: \text{ center } (-3\sqrt{3}, 3)$$

## Finding Intersections

**$\omega_A \cap \omega_B$:** Subtracting equations gives $\sqrt{3}x + 3y = 0$, so $y = -\tfrac{x}{\sqrt3}$.

Substituting into $\omega_A$:
$$x^2 - 3\sqrt{3}\,x - 81 = 0 \implies x = \frac{3\sqrt3 \pm \sqrt{351}}{2}$$

Points: $\left(\tfrac{3\sqrt3 + 3\sqrt{39}}{2}, \ldots\right)$ and $\left(\tfrac{3\sqrt3 - 3\sqrt{39}}{2}, \ldots\right)$

**$\omega_A \cap \omega_C$:** (reflection across $y$-axis)

**$\omega_B \cap \omega_C$:** Subtracting gives $x = 0$, then $(y-3)^2 = 117$:
$$y = 3 \pm 3\sqrt{13}$$

## Identifying the Triangles

**Closest to vertices** (large triangle):
$$L_1 = (0,\ 13.817),\quad L_2 = (-11.966, -6.908),\quad L_3 = (11.966, -6.908)$$
Side $\approx 23.93$

**Other three** (small triangle):
$$S_1 = (-6.769,\ 3.908),\quad S_2 = (6.769,\ 3.908),\quad S_3 = (0, -7.817)$$

**Side length:**
$$S_1S_2 = 2\cdot\frac{3\sqrt{39} - 3\sqrt3}{2} = 3\sqrt{39} - 3\sqrt3$$

Verifying all three sides equal $\approx 13.54$, confirming equilateral.

## Final Answer

$$\text{side} = 3\sqrt{39} - 3\sqrt{3} = \sqrt{351} - \sqrt{27}$$

$$a = 351, \quad b = 27$$

ANSWER: 378