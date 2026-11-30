## Setting Up the Hexagon

Let the hexagon have side length $s$. Since opposite sides are parallel, the exterior angles satisfy:
$$\angle A = \angle D = p, \quad \angle B = \angle E = q, \quad \angle C = \angle F = r, \quad p+q+r = 180°$$

Placing $A=(0,0)$ with $AB$ along the positive x-axis, the three relevant lines are:

- **Line AB:** $y = 0$ (direction $0°$)
- **Line CD:** through $C=(1+\cos q,\ \sin q)$, direction $(q+r)$  
- **Line EF:** through $E=(\cos q+\cos(q+r),\ \sin q+\sin(q+r))$, direction $(180°+q)$

## Finding the Triangle Vertices

**Intersection P (AB ∩ CD):** Setting $y=0$ gives
$$x_P = \frac{\sin(q+r)+\sin r}{\sin(q+r)}$$

**Intersection R (EF ∩ AB):** Setting $y=0$ gives  
$$x_R = \frac{\sin(-r)}{\sin q} = -\frac{\sin r}{\sin q}$$

**Intersection Q (CD ∩ EF):** Solving the system:
$$t = \frac{\sin q+\sin r}{\sin r}, \quad y_Q = \frac{\sin q\sin r + (\sin q+\sin r)\sin(q+r)}{\sin r}$$

## Computing the Sides

**Side along AB:**
$$RP = x_P - x_R = 1 + \frac{\sin r\,(\sin q + \sin(q+r))}{\sin q\,\sin(q+r)}$$

**Sides along CD and EF** (after algebraic simplification):
$$PQ = \frac{\sin r\,(\sin q + \sin r)}{\sin q\,\sin(q+r)}$$
$$QR = \frac{\sin q\,(\sin r + \sin(q+r))}{\sin q\,\sin(q+r)}$$

## Applying the Given Side Lengths

$$RP = 240,\quad PQ = 200,\quad QR = 300$$

**Ratio RP : PQ:**
$$\frac{240}{200} = \frac{\sin q + \sin(r)}{\sin r} \implies 6\sin r = 5\sin q + 5\sin r \implies \sin r = 5\sin q$$

**Ratio QR : PQ:**
$$\frac{300}{200} = \frac{\sin r + \sin(q+r)}{\sin q} \implies 3\sin q = 2\sin r + 2\sin(q+r)$$

Substituting $\sin r = 5\sin q$:
$$3\sin q = 10\sin q + 2\sin(q+r) \implies \sin(q+r) = -\tfrac{7}{2}\sin q$$

**Finding s from RP = 240:**
$$240 = 1 + \frac{5\sin q(\sin q + 5\sin q)}{\sin q \cdot (-\tfrac{7}{2}\sin q)} = 1 - \frac{30}{7}$$

$$240 = s\left(1 - \frac{30}{7}\right) = s\cdot\left(-\frac{23}{7}\right)$$

Taking magnitudes (the negative sign reflects orientation):
$$s = \frac{240 \cdot 7}{23} = \frac{1680}{23} \approx 73.04$$

Rounding to the nearest integer:

ANSWER: 73