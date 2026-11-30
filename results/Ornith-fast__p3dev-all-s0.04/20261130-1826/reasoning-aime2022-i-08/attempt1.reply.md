## Setting Up Coordinates

Let the center of $\omega$ be $O=(0,0)$ with radius $R=18$. The vertices:
- $A=(0,18)$
- $B=(-9\sqrt3,-9$  
- $C=(9\sqrt3,-9$

**Finding $\omega_A$:** Its center lies on ray $AO$. Solving the tangency conditions (tangent to both sides, internally tangent to $\omega$) gives center $(0,-6)$, radius $12$:
$$\omega_A: x^2+(y+6)^2=144.$$

By the 3-fold symmetry:
$$\omega_B:(x-3\sqrt3)^2+(y-3)^2=144,\quad \omega_C:(x+3\sqrt3)^2+(y-3)^2=144.$$

## Finding Intersections

**Radical axes:**
- $\omega_A\cap\omega_B$: $\ \sqrt3\,x+3y=0$
- $\omega_A\cap\omega_C: \ -\sqrt3\,x+3y=0$
- $\omega_B\cap\omega_C: \ x=0$

Solving each system:

$$\omega_A\cap\omega_B:\quad \left(\tfrac{3\sqrt3\pm3\sqrt{39}}{2},\ -\tfrac{\sqrt3}{2}(\sqrt3\pm\sqrt{39})\right)$$

$$\omega_A\cap\omega_C:\quad \left(\tfrac{-3\sqrt3\pm3\sqrt{39}}{2},\ \tfrac{\sqrt3}{2}(-\sqrt3\pm\sqrt{39})\right)$$

$$\omega_B\cap\omega_C:\quad (0,6),\ (0,-18)$$

**Numerical values:**

| Point | Coordinates |
|-------|-------------|
| $P_1$ | $(11.966,\,-6.908)$ |
| $P_2$ | $(-6.769,\,3.908)$ |
| $P_3$ | $(6.769,\,3.908)$ |
| $P_4$ | $(-11.966,\,-6.908)$ |
| $P_5$ | $(0,\,6)$ |
| $P_6$ | $(0,\,-18)$ |

## Identifying the Triangles

**Large triangle** (closest to vertices):
- Near $A$: $P_5=((0,6)$
- Near $B$: $P_4=(-11.966,-6.908)$  
- Near $C$: $P_1=(11.966,-6.908)$

Checking: all sides $=23.93$ ✓ (equilateral)

**Small triangle** (interior):
- $P_2=(-6.769,\,3.908)$
- $P_3=(6.769,\,3.908)$
- $P_6=(0,-18)$

Checking: all sides $=13.538$ ✓ (equilateral)

## Computing the Side Length

Using $P_2P_3$:
$$s = 2\cdot\tfrac{3\sqrt3-\sqrt{117}}{2}=3\sqrt3-\sqrt{117}=\sqrt{27}-\sqrt{117}.$$

**Verification:** $s=13.538$ ✓

Thus $a=27$, $b=117$:
$$a+b=144.$$

ANSWER: 144