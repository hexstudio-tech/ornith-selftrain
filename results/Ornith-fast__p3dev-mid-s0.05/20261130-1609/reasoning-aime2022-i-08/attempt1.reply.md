## Setting Up Coordinates

Place the center of $\omega$ at $O$. With circumradius $R = 18$:
- $A = (0, 18)$
- $B = (-9\sqrt{3}, -9)$  
- $C = (9\sqrt{3}, -9)$

**Finding $\omega_A$:** Center on the $y$-axis at $(0,k)$, radius $r$. Line $AC$: $\sqrt{3}x + y - 18 = 0$, giving $r = \frac{18-k}{2}$. Internal tangency: $|k| = 18 - r$. Solving gives $k = -6$, $r = 12$.

By $120°$ rotation:
- $\omega_A$: center $(0,-6)$
- $\omega_B$: center $(3\sqrt{3}, 3)$  
- $\omega_C$: center $(-3\sqrt{3}, 3)$

## Finding Intersections

**$\omega_A \cap \omega_B$:** Radical axis: $\sqrt{3}x + 3y = 0 \Rightarrow x = -\sqrt{3}y$.
$$4y^2 + 12y - 108 = 0 \Rightarrow y = \frac{-3 \pm 3\sqrt{13}}{2}$$

**$\omega_A \cap \omega_C$:** By symmetry, $x = \sqrt{3}y$, same $y$-values.

**$\omega_B \cap \omega_C$:** Radical axis $x = 0$, giving $y = 3 \pm 3\sqrt{13}$.

## Identifying the Triangles

Computing all six points and their distances from center $O$:

| Point | Coordinates | Distance from $O$ |
|-------|-------------|-------------------|
| $\omega_A\cap\omega_B$ (inner) | $(-6.77,\ 3.91)$ | $7.82$ |
| $\omega_A\cap\omega_B$ (outer) | $(11.97,\ -6.91)$ | $13.82$ |
| $\omega_A\cap\omega_C$ (inner) | $(6.77,\ 3.91)$ | $7.82$ |
| $\omega_A\cap\omega_C$ (outer) | $(-11.97,\ -6.91)$ | $13.82$ |
| $\omega_B\cap\omega_C$ (inner) | $(0,\ -7.82)$ | $7.82$ |
| $\omega_B\cap\omega_C$ (outer) | $(0,\ 13.82)$ | $13.82$ |

The **outer points** (farthest from center, closest to vertices) form the large triangle; the **inner points** form the small triangle.

## Computing the Small Triangle Side

Small triangle vertices:
$$P_1 = \left(\tfrac{3\sqrt3 - 3\sqrt{39}}{2},\ \tfrac{-3+3\sqrt{13}}{2}\right), \quad P_2 = \left(\tfrac{-3\sqrt3 + 3\sqrt{39}}{2},\ \tfrac{-3+3\sqrt{13}}{2}\right)$$

Since $P_1, P_2$ share the same $y$-coordinate:
$$\text{side} = |x_1 - x_2| = |3\sqrt3 - 3\sqrt{39}| = 3\sqrt{39} - 3\sqrt{3}$$

**Verification:** Distance from $P_2$ to $P_3 = (0, 3-3\sqrt{13})$:
$$\sqrt{(6.77)^2 + (11.73)^2} \approx 13.54 \checkmark$$

## Final Answer

$$\text{side} = 3\sqrt{39} - 3\sqrt{3} = \sqrt{351} - \sqrt{27}$$

So $a = 351$, $b = 27$.

$$a + b = 351 + 27 = 378$$

ANSWER: 378