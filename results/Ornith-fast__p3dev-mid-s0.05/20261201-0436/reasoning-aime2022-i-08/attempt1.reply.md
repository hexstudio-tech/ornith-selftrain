## Setting Up Coordinates

Place the center of $\omega$ at $O=(0,0)$. With circumradius $R=18$:
$$A=(0,18),\quad B=(-9\sqrt3,-9),\quad C=(9\sqrt3,-9)$$

**Finding $\omega_A$:** Its center lies on the bisector from $A$ (the $y$-axis). If the center is distance $d$ from $A$, then since $\angle A = 60°$:
$$\rho = d\sin 30° = \tfrac{d}{2}$$

The center is at $(0,18-d)$, at distance $|18-d|$ from $O$. Internal tangency requires distance $=R-\rho$. Since the circle is large (center below $O$), distance $=d-18$:
$$d-18 = 18-\tfrac{d}{2}\implies \tfrac{3d}{2}=36\implies d=24,\ \rho=12$$

So $\omega_A$: center $(0,-6)$, radius $12$. By $120°$ rotation:
$$\omega_B:\ (x-3\sqrt3)^2+(y-3)^2=144,\qquad \omega_C:\ (x+3\sqrt3)^2+(y-3)^2=144$$

## Finding Intersections

**$\omega_A\cap\omega_B$:** Subtracting equations gives $\sqrt3 x+3y=0$, i.e. $x=-\sqrt3\,y$:
$$3y^2+(y+6)^2=144\implies y^2+3y-27=0\implies y=\tfrac{-3\pm3\sqrt{13}}{2}$$

**$\omega_B\cap\omega_C$:** Radical axis $x=0$:
$$y^2-6y-108=0\implies y=3\pm3\sqrt{13}$$

**$\omega_C\cap\omega_A$:** By symmetry $x=\sqrt3\,y$, same $y$-values.

**The six points:**

| Pair | Near vertex | Other point |
|------|-------------|-------------|
| $A,B$ | $(11.97,-6.91)$ → $C$ | $(-6.77,\,3.91)$ |
| $B,C$ | $(0,13.82)$ → $A$ | $(0,-7.82)$ |
| $C,A$ | $(11.97,-6.91)$ → $B$ | $(6.77,\,3.91)$ |

**Large triangle** (closest to vertices): $(0,13.82),\ (11.97,-6.91),\ (-11.97,-6.91)$

**Small triangle** (other three):
$$S_1=\left(-\tfrac{3\sqrt3(\sqrt{13}-1)}{2},\ \tfrac{3(\sqrt{13}-1)}{2}\right),\quad S_2=\left(\tfrac{3\sqrt3(\sqrt{13}-1)}{2},\ \tfrac{3(\sqrt{13}-1)}{2}\right)$$
$$S_3=\big(0,\ 3-3\sqrt{13}\big)$$

## Computing the Side Length

Horizontal side:
$$|S_1S_2| = 3\sqrt3(\sqrt{13}-1)$$

**Verification** via $|S_1S_3|$:
$$\Delta x=\tfrac{3\sqrt3(\sqrt{13}-1)}{2},\quad \Delta y=\tfrac{9(\sqrt{13}-1)}{2}$$
$$|S_1S_3|^2=\frac{27(\sqrt{13}-1)^2+81(\sqrt{13}-1)^2}{4}=27(\sqrt{13}-1)^2$$
$$|S_1S_3|=3\sqrt3(\sqrt{13}-1)\ \checkmark$$

**Final form:**
$$3\sqrt3(\sqrt{13}-1)=3\sqrt{39}-3\sqrt3=\sqrt{351}-\sqrt{27}$$

Thus $a=351$, $b=27$.

ANSWER: 378