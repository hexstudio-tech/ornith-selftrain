## Setting Up Coordinates

Let me place the center of circle $\omega$ at the origin $O$. With radius $R = 18$, the vertices are:
- $A = (0, 18)$
- $B = (-9\sqrt{3}, -9)$  
- $C = (9\sqrt{3}, -9)$

**Finding $\omega_A$:** Its center lies on ray $AO$. If the center is at distance $d$ from $A$, then its radius is $r_A = d\sin 30° = d/2$. For internal tangency with $\omega$, the center sits at distance $18 - d$ from $O$ (for $d>18$, on the far side), giving:
$$d - 18 = 18 - \frac{d}{2} \implies d = 24, \quad r_A = 12$$

So $\omega_A$ has center $(0,-6)$, radius $12$. By the 3-fold symmetry:
$$\omega_A: (0,-6), \quad \omega_B: (3\sqrt3, 3), \quad \omega_C: (-3\sqrt3, 3), \quad \text{all radius } 12$$

## Finding Intersections

**$\omega_A \cap \omega_C$:** Expanding both equations and subtracting gives $x = \sqrt{3}\,y$. Substituting:
$$4y^2 + 12y - 108 = 0 \implies y^2 + 3y - 27 = 0 \implies y = \frac{-3 \pm 3\sqrt{13}}{2}$$

This gives points:
$$P_1 = \left(\tfrac{-3\sqrt3 + 3\sqrt{39}}{2}, \tfrac{-3+3\sqrt{13}}{2}\right) \approx (6.77, 3.91)$$
$$P_2 = \left(\tfrac{-3\sqrt3 - 3\sqrt{39}}{2}, \tfrac{-3-3\sqrt{13}}{2}\right) \approx (-11.97, -6.91)$$

**$\omega_A \cap \omega_B$:** gives $x = -\sqrt3\,y$, yielding:
$$P_3 \approx (-6.77, 3.91), \qquad P_4 \approx (11.97, -6.91)$$

**$\omega_B \cap \omega_C$:** gives $x = 0$, then $y^2 - 6y - 108 = 0$:
$$P_5 = (0, 3+3\sqrt{13}) \approx (0, 13.82), \qquad P_6 = (0, 3-3\sqrt{13}) \approx (0, -7.82)$$

## Identifying the Triangles

**Closest to vertices:** $P_5$ (near $A$), $P_2$ (near $B$), $P_4$ (near $C$) — each at distance $\approx 4.18$. These form the **large** triangle (side $\approx 23.9$).

**The other three** $P_1, P_3, P_6$ form the **smaller** triangle. Since $P_1$ and $P_3$ share the same $y$-coordinate:
$$P_1P_3 = \frac{-3\sqrt3+3\sqrt{39}}{2} - \frac{3\sqrt3-3\sqrt{39}}{2} = 3\sqrt{39} - 3\sqrt{3}$$

**Verification that $P_1P_6$ matches:**
$$\Delta x = \tfrac{3\sqrt{39}-3\sqrt3}{2}, \quad \Delta y = \tfrac{9\sqrt{13}-9}{2}$$
$$P_1P_6^2 = \frac{(3\sqrt{39}-3\sqrt3)^2 + (9\sqrt{13}-9)^2}{4} = \frac{(378-54\sqrt{13}) + (1134-162\sqrt{13})}{4} = 378 - 54\sqrt{13}$$
$$(3\sqrt{39}-3\sqrt3)^2 = 351 + 27 - 18\sqrt{117} = 378 - 54\sqrt{13} \checkmark$$

The triangle is confirmed equilateral.

## Computing the Answer

$$\text{side} = 3\sqrt{39} - 3\sqrt{3} = \sqrt{9\cdot 39} - \sqrt{9\cdot 3} = \sqrt{351} - \sqrt{27}$$

So $a = 351$, $b = 27$:
$$a + b = 351 + 27 = 378$$

ANSWER: 378