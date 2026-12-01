## Setting Up Coordinates

Let me place the center of $\omega$ at the origin. With $R = 18$, I'll put:
- $A = (0, 18)$
- $B = (-9\sqrt{3}, -9)$  
- $C = (9\sqrt{3}, -9)$

**Finding $\omega_A$:** Its center lies on ray $AO$. Using the half-angle ($30°$), if the center is at $(0,k)$, then $\rho = \frac{18-k}{2}$. Internal tangency requires distance from $O$ equal to $18-\rho$:
$$-k = 18 - \frac{18-k}{2} \implies k = -6, \quad \rho = 12$$

So $\omega_A$: center $(0,-6)$, radius $12$. By $120°$ rotation:
- $\omega_B$: center $(3\sqrt{3}, 3)$, radius $12$
- $\omega_C$: center $(-3\sqrt{3}, 3)$, radius $12$

## Finding Intersection Points

**$\omega_A \cap \omega_B$:** Expanding:
$$x^2 + y^2 + 12y = 108, \qquad x^2 + y^2 - 6\sqrt{3}\,x - 6y = 108$$
Subtracting gives $\sqrt{3}\,x + 3y = 0$, so $x = -\sqrt{3}\,y$. Substituting:
$$4y^2 + 12y - 108 = 0 \implies y^2 + 3y - 27 = 0 \implies y = \frac{-3 \pm 3\sqrt{13}}{2}$$

This gives:
$$P_1 = \left(\tfrac{3\sqrt3 - 3\sqrt{39}}{2}, \tfrac{-3+3\sqrt{13}}{2}\right) \approx (-6.77, 3.91)$$
$$P_2 = \left(\tfrac{3\sqrt3 + 3\sqrt{39}}{2}, \tfrac{-3-3\sqrt{13}}{2}\right) \approx (11.97, -6.91)$$

**$\omega_C \cap \omega_A$:** Similarly gives $x = \sqrt{3}\,y$:
$$Q_1 = \left(\tfrac{-3\sqrt3 + 3\sqrt{39}}{2}, \tfrac{-3+3\sqrt{13}}{2}\right) \approx (6.77, 3.91)$$

## Identifying the Triangles

Computing distances from $O$:
- $P_2, P_2\text{'s rotations}$ lie at distance $\approx 13.82$ — these are **near vertices** $A, B, C$ (large triangle)
- $P_1, Q_1, (0,-7.82)$ lie at distance $\approx 7.82$ — these form the **smaller triangle**

## Computing the Small Triangle's Side Length

$P_1$ and $Q_1$ share the same $y$-coordinate, so:
$$|P_1Q_1| = \left|\tfrac{-3\sqrt3 + 3\sqrt{39}}{2} - \tfrac{3\sqrt3 - 3\sqrt{39}}{2}\right| = 3\sqrt{39} - 3\sqrt{3}$$

**Verification:** Distance from $P_1=(-6.77,3.91)$ to $(0,-7.82)$:
$$\sqrt{6.77^2 + 11.73^2} \approx 13.54 = 3\sqrt{39}-3\sqrt{3} \checkmark$$

## Final Answer

Converting to the required form:
$$3\sqrt{39} - 3\sqrt{3} = \sqrt{9\cdot 39} - \sqrt{9\cdot 3} = \sqrt{351} - \sqrt{27}$$

So $a = 351$ and $b = 27$:
$$a + b = 351 + 27 = 378$$

ANSWER: 378