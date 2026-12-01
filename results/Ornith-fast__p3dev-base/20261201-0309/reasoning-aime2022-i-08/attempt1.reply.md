## Setting Up Coordinates

Place the center of $\omega$ at the origin. With circumradius $18$:
- $A = (0, 18)$, $B = (-9\sqrt{3}, -9)$, $C = (9\sqrt{3}, -9)$

**Finding $\omega_A$:** Its center lies on ray $AO$. If the center is at distance $u$ from $A$, then radius $r = u\sin 30° = u/2$. Internal tangency requires the distance from $O$ to equal $18 - r$. Solving gives center $(0,-6)$, radius $12$.

By the $120°$ rotational symmetry:
- $\omega_A$: center $(0,-6)$, radius $12$
- $\omega_B$: center $(3\sqrt{3}, 3)$, radius $12$  
- $\omega_C$: center $(-3\sqrt{3}, 3)$, radius $12$

## Finding Intersection Points

**$\omega_B \cap \omega_C$:** The radical axis is $x=0$. Then:
$$(y-3)^2 = 144 - 27 = 117 \implies y = 3 \pm 3\sqrt{13}$$
Points: $(0,\, 3+3\sqrt{13})$ and $(0,\, 3-3\sqrt{13})$

**$\omega_A \cap \omega_C$:** Subtracting equations gives $x = \sqrt{3}\,y$. Then:
$$4y^2 + 12y - 108 = 0 \implies y^2 + 3y - 27 = 0 \implies y = \frac{-3 \pm 3\sqrt{13}}{2}$$

**$\omega_A \cap \omega_B$:** Similarly $x = -\sqrt{3}\,y$, same $y$-values.

## Identifying the Two Triangles

**Six points:**
$$\begin{aligned}
&(0,\, 3+3\sqrt{13}), \quad (0,\, 3-3\sqrt{13})\\
&\left(\tfrac{-3\sqrt3-3\sqrt{39}}{2},\, \tfrac{-3-3\sqrt{13}}{2}\right), \quad \left(\tfrac{3\sqrt3+3\sqrt{39}}{2},\, \tfrac{-3-3\sqrt{13}}{2}\right)\\
&\left(\tfrac{3\sqrt3+3\sqrt{39}}{2},\, \tfrac{-3+3\sqrt{13}}{2}\right), \quad \left(\tfrac{-3\sqrt3-3\sqrt{39}}{2},\, \tfrac{-3+3\sqrt{13}}{2}\right)
\end{aligned}$$

**Closest to vertices** (large triangle): $(0, 3+3\sqrt{13})$ near $A$, and the two points with $y = \frac{-3-3\sqrt{13}}{2}$. Side length:
$$3\sqrt{3} + 3\sqrt{39} \approx 23.9$$

**Other three** (small triangle): $(0, 3-3\sqrt{13})$ and the two points with $y = \frac{-3+3\sqrt{13}}{2}$, at $x = \pm\sqrt{3}\cdot\frac{-3+3\sqrt{13}}{2}$. Side length:
$$2 \cdot \sqrt{3}\cdot\frac{-3+3\sqrt{13}}{2} = 3\sqrt{39} - 3\sqrt{3} \approx 13.5$$

**Verification (equilateral):** base $= 3\sqrt{39}-3\sqrt{3}$; height $= (3+3\sqrt{13}) - \frac{-3+3\sqrt{13}}{2} = \frac{9+9\sqrt{13}}{2}$. Check: $\frac{\sqrt3}{2}(3\sqrt{39}-3\sqrt3) = \frac{9\sqrt{13}-9}{2}$... 

Rechecking: the height from $(0,3-3\sqrt{13})$ to the top edge at $y=\frac{-3+3\sqrt{13}}{2}$:
$$\frac{-3+3\sqrt{13}}{2} - (3-3\sqrt{13}) = \frac{9\sqrt{13}-9}{2} = \frac{\sqrt3}{2}(3\sqrt{39}-3\sqrt3) \checkmark$$

## Final Computation

$$\text{Side} = 3\sqrt{39} - 3\sqrt{3} = \sqrt{9\cdot 39} - \sqrt{9\cdot 3} = \sqrt{351} - \sqrt{27}$$

So $a = 351$, $b = 27$, giving $a + b = 378$.

ANSWER: 378