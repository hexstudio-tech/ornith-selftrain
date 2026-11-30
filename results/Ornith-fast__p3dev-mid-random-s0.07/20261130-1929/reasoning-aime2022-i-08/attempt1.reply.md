## Setting Up Coordinates

Let me place the center of $\omega$ at the origin. With circumradius $18$:
- $A = (0, 18)$
- $B = (-9\sqrt{3}, -9)$  
- $C = (9\sqrt{3}, -9)$

**Finding $\omega_A$:** Its center lies on line $AO$. Let the center be at distance $t$ from $A$ toward $O$, so radius $\rho = t\sin 30° = t/2$.

For internal tangency with $\omega$: distance between centers $= 18 - \rho$. Testing center beyond $O$ (distance $t-18$ from $O$):
$$t - 18 = 18 - \frac{t}{2} \implies \frac{3t}{2} = 36 \implies t = 24$$

So $\rho = 12$, center at $(0,-6)$. Thus:
$$\omega_A: x^2 + (y+6)^2 = 144$$

**By $120°$ rotational symmetry:**
$$\omega_B: (x-3\sqrt{3})^2 + (y-3)^2 = 144, \quad \omega_C: (x+3\sqrt{3})^2 + (y-3)^2 = 144$$

## Finding Intersection Points

Subtracting $\omega_A$ and $\omega_B$ (both expand to $x^2+y^2 + \text{linear} = 108$):
$$12y = -6\sqrt{3}\,x - 6y \implies x = -\sqrt{3}\,y$$

Substituting into $\omega_A$:
$$3y^2 + 12y + 36 = 144 \implies y^2 + 3y - 27 = 0 \implies y = \frac{-3 \pm 3\sqrt{13}}{2}$$

Since $x = -\sqrt{3}\,y$, the radius of each point is:
$$\sqrt{x^2+y^2} = \sqrt{3y^2 + y^2} = 2|y|$$

This gives two radii:
- **Near points:** $2\cdot\frac{3\sqrt{13}-3}{2} = 3\sqrt{13}-3$  
- **Far points:** $2\cdot\frac{3\sqrt{13}+3}{2} = 3\sqrt{13}+3$

## Identifying the Triangles

The far points lie at angles $90°, 210°, 330°$ — exactly the **vertex directions** — at radius $3\sqrt{13}+3 \approx 13.8$. These are closest to the vertices, forming the **large triangle**.

The near points lie at angles $30°, 150°, 270°$ (midway between vertices) at radius $3\sqrt{13}-3 \approx 7.8$. These form the **small triangle**.

## Computing the Side Length

For an equilateral triangle inscribed in a circle of radius $\rho$, the side length is $\rho\sqrt{3}$. The small triangle has radius $3\sqrt{13}-3$:
$$\text{side} = \sqrt{3}\,(3\sqrt{13}-3) = 3\sqrt{39} - 3\sqrt{3} = \sqrt{351} - \sqrt{27}$$

**Verification:** $\sqrt{351} - \sqrt{27} \approx 18.73 - 5.20 = 13.54$, matching $\sqrt{3}(7.82)$. ✓

## Answer

With $a = 351$ and $b = 27$:
$$a + b = 378$$

ANSWER: 378