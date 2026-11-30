Let me set up coordinates.

We have an equilateral triangle $\triangle ABC$ inscribed in circle $\omega$ with radius $R = 18$.

For an equilateral triangle inscribed in a circle of radius $R$, the side length is $s = R\sqrt{3}$.

So $s = 18\sqrt{3}$.

Let me place the center $O$ at the origin. Let me use the standard setup.

Actually, let me think about circle $\omega_A$.

Circle $\omega_A$ is tangent to sides $AB$ and $AC$ and internally tangent to $\omega$.

Since $\omega_A$ is tangent to $AB$ and $AC$, its center lies on the angle bisector from $A$, which passes through the center $O$.

Let me set up coordinates. Let $A$ at top.

Let $O = (0,0)$.

$A = (0, 18)$.
$B = (-9\sqrt{3}, -9)$.
$C = (9\sqrt{3}, -9)$.

Let me verify: The circumradius is 18. $A$ at angle 90°. $B$ at angle 210°, $C$ at angle 330°.

$B = (18\cos 210°, 18\sin 210°) = (18 \cdot (-\sqrt{3}/2), 18 \cdot (-1/2)) = (-9\sqrt{3}, -9)$. Good.
$C = (9\sqrt{3}, -9)$. Good.

Now circle $\omega_A$ centered on the line from $A$ through $O$ (the negative $y$-axis direction from $A$).

Center of $\omega_A$: $P_A = (0, y_A)$ for some $y_A < 18$.

The radius $r_A$. Since tangent to $AB$ and $AC$.

The angle at $A$ is 60°, so the half-angle is 30°.

The distance from $A$ to center $P_A$ is $d$. The radius $r_A = d \sin 30° = d/2$.

Also, internally tangent to $\omega$: distance from $O$ to $P_A$ is $R - r_A = 18 - r_A$.

$P_A = (0, 18 - d)$, so distance from $O$ is $|18 - d| = 18 - d$ (assuming $d < 18$).

So $18 - d = 18 - r_A = 18 - d/2$.

Thus $-d = -d/2$, so $d - d/2 = 0$? That gives $d/2 = 0$. That's wrong.

Hmm, let me reconsider.

Wait, the distance from $O$ to $P_A$. $P_A = (0, 18 - d)$. Distance from origin $= |18 - d|$.

For internal tangency, $|OP_A| = R - r_A$.

$|18 - d| = 18 - d/2$.

Case: if $18 - d > 0$ (i.e., $d < 18$):
$18 - d = 18 - d/2$
$-d = -d/2$
$d/2 = 0$, $d = 0$. Wrong.

So we need $18 - d < 0$, i.e., $d > 18$.

$d - 18 = 18 - d/2$
$d + d/2 = 36$
$3d/2 = 36$
$d = 24$.

Then $r_A = 12$.

$P_A = (0, 18 - 24) = (0, -6)$.

Check: distance from $O$ to $P_A = 6$. $R - r_A = 18 - 12 = 6$. Good.

Let me verify tangency to $AB$. Line $AB$ from $A = (0,18)$ to $B = (-9\sqrt{3}, -9)$.

Direction: $B - A = (-9\sqrt{3}, -27)$. 

The line $AB$: Let's find equation.

Slope: $\frac{-9 - 18}{-9\sqrt{3} - 0} = \frac{-27}{-9\sqrt{3}} = \frac{3}{\sqrt{3}} = \sqrt{3}$.

Line: $y - 18 = \sqrt{3}(x - 0)$, i.e., $y = \sqrt{3} x + 18$, or $\sqrt{3} x - y + 18 = 0$.

Distance from $P_A = (0, -6)$: $\frac{|\sqrt{3}\cdot 0 - (-6) + 18|}{\sqrt{3 + 1}} = \frac{|6 + 18|}{2} = \frac{24}{2} = 12$. 

Great, $r_A = 12$.

Now by symmetry, $\omega_B$ and $\omega_C$.

$\omega_B$ is tangent to $BA$ and $BC$, centered on line from $B$ through $O$.

$P_B$ is along the ray from $B$ through $O$.

$B = (-9\sqrt{3}, -9)$. Direction from $B$ to $O$: $O - B = (9\sqrt{3}, 9)$, normalize: magnitude $= \sqrt{243 + 81} = \sqrt{324} = 18$. Unit vector: $(9\sqrt{3}/18, 9/18) = (\sqrt{3}/2, 1/2)$.

$P_B = B + d \cdot (\sqrt{3}/2, 1/2)$ with $d = 24$.

$P_B = (-9\sqrt{3} + 24 \cdot \sqrt{3}/2, -9 + 24 \cdot 1/2) = (-9\sqrt{3} + 12\sqrt{3}, -9 + 12) = (3\sqrt{3}, 3)$.

$r_B = 12$.

$\omega_C$ similarly.

$C = (9\sqrt{3}, -9)$. Direction from $C$ to $O$: $O - C = (-9\sqrt{3}, 9)$, unit $(-\sqrt{3}/2, 1/2)$.

$P_C = C + 24 \cdot (-\sqrt{3}/2, 1/2) = (9\sqrt{3} - 12\sqrt{3}, -9 + 12) = (-3\sqrt{3}, 3)$.

$r_C = 12$.

So:
$\omega_A$: center $(0, -6)$, radius 12.
$\omega_B$: center $(3\sqrt{3}, 3)$, radius 12.
$\omega_C$: center $(-3\sqrt{3}, 3)$, radius 12.

Now find intersections.

By symmetry, the six intersection points.

$\omega_A \cap \omega_B$, $\omega_A \cap \omega_C$, $\omega_B \cap \omega_C$.

Let me compute $\omega_A \cap \omega_B$.

$\omega_A$: $x^2 + (y+6)^2 = 144$.
$\omega_B$: $(x - 3\sqrt{3})^2 + (y-3)^2 = 144$.

Expand $\omega_A$: $x^2 + y^2 + 12y + 36 = 144$, so $x^2 + y^2 + 12y - 108 = 0$.

Expand $\omega_B$: $x^2 - 6\sqrt{3} x + 27 + y^2 - 6y + 9 = 144$, so $x^2 + y^2 - 6\sqrt{3} x - 6y + 36 - 144 = 0$, i.e., $x^2 + y^2 - 6\sqrt{3} x - 6y - 108 = 0$.

Subtract: $(x^2 + y^2 + 12y - 108) - (x^2 + y^2 - 6\sqrt{3} x - 6y - 108) = 0$.

$12y + 6\sqrt{3} x + 6y = 0$
$6\sqrt{3} x + 18 y = 0$
$\sqrt{3} x + 3 y = 0$
$y = -\frac{\sqrt{3}}{3} x = -\frac{x}{\sqrt{3}}$.

Substitute into $\omega_A$:
$x^2 + (-\frac{x}{\sqrt{3}} + 6)^2 = 144$.

$(-\frac{x}{\sqrt{3}} + 6)^2 = \frac{x^2}{3} - 2 \cdot \frac{x}{\sqrt{3}} \cdot 6 + 36 = \frac{x^2}{3} - \frac{12 x}{\sqrt{3}} + 36 = \frac{x^2}{3} - 4\sqrt{3} x + 36$.

$x^2 + \frac{x^2}{3} - 4\sqrt{3} x + 36 = 144$.

$\frac{4x^2}{3} - 4\sqrt{3} x - 108 = 0$.

Multiply by 3/4: $x^2 - 3\sqrt{3} x - 81 = 0$.

$x = \frac{3\sqrt{3} \pm \sqrt{27 + 324}}{2} = \frac{3\sqrt{3} \pm \sqrt{351}}{2}$.

$\sqrt{351} = \sqrt{9 \cdot 39} = 3\sqrt{39}$.

$x = \frac{3\sqrt{3} \pm 3\sqrt{39}}{2}$.

Corresponding $y = -\frac{x}{\sqrt{3}} = -\frac{1}{\sqrt{3}} \cdot \frac{3\sqrt{3} \pm 3\sqrt{39}}{2}$.

$= \frac{-3\sqrt{3} \mp 3\sqrt{39}}{2\sqrt{3}} = \frac{-3\sqrt{3}}{2\sqrt{3}} \mp \frac{3\sqrt{39}}{2\sqrt{3}} = -\frac{3}{2} \mp \frac{3\sqrt{39}}{2\sqrt{3}}$.

$\frac{3\sqrt{39}}{2\sqrt{3}} = \frac{3\sqrt{39}}{2\sqrt{3}} = \frac{3\sqrt{13}}{2}$ (since $\sqrt{39}/\sqrt{3} = \sqrt{13}$).

So $y = -\frac{3}{2} \mp \frac{3\sqrt{13}}{2}$.

So the two intersection points of $\omega_A$ and $\omega_B$:

Point 1: $x = \frac{3\sqrt{3} + 3\sqrt{39}}{2}$, $y = -\frac{3}{2} - \frac{3\sqrt{13}}{2}$.

Point 2: $x = \frac{3\sqrt{3} - 3\sqrt{39}}{2}$, $y = -\frac{3}{2} + \frac{3\sqrt{13}}{2}$.

Let me compute approximate values.

$\sqrt{3} \approx 1.7320508$.
$\sqrt{13} \approx 3.6055512$.
$\sqrt{39} \approx 6.2449980$.

Point 1:
$x = (3 \cdot 1.7320508 + 3 \cdot 6.2449980)/2 = (5.1961524 + 18.734994)/2 = 23.931146/2 = 11.965573$.
$y = (-1.5 - 1.5 \cdot 3.6055512) = -1.5 - 5.4083268 = -6.9083268$.

Point 2:
$x = (5.1961524 - 18.734994)/2 = (-13.538842)/2 = -6.7694208$.
$y = -1.5 + 5.4083268 = 3.9083268$.

Now which is closer to vertex $A = (0, 18)$?

Point 1: $(11.966, -6.908)$. Distance to $A$: $\sqrt{11.966^2 + (18+6.908)^2} = \sqrt{143.19 + 576.2} = \sqrt{719.4} \approx 26.8$.

Point 2: $(-6.769, 3.908)$. Distance to $A$: $\sqrt{45.82 + (14.092)^2} = \sqrt{45.82 + 198.6} = \sqrt{244.4} \approx 15.6$.

So Point 2 is closer to $A$.

So the intersection of $\omega_A$ and $\omega_B$ closer to $A$ (vertex): Actually wait, I need to determine which intersection points are "closest to the vertices."

Let me compute all three pairs.

$\omega_A \cap \omega_B$:
Point A-B (1): $(11.966, -6.908)$
Point A-B (2): $(-6.769, 3.908)$

By symmetry, $\omega_A \cap \omega_C$ is the reflection of $\omega_A \cap \omega_B$ across the $y$-axis (since $C$ is reflection of $B$).

$\omega_A \cap \omega_C$:
Point A-C (1): $(-11.966, -6.908)$
Point A-C (2): $(6.769, 3.908)$

Now $\omega_B \cap \omega_C$.

$\omega_B$: $(x - 3\sqrt{3})^2 + (y-3)^2 = 144$.
$\omega_C$: $(x + 3\sqrt{3})^2 + (y-3)^2 = 144.

Subtract: $(x + 3\sqrt{3})^2 - (x - 3\sqrt{3})^2 = 0$.
$[x^2 + 6\sqrt{3} x + 27] - [x^2 - 6\sqrt{3} x + 27] = 12\sqrt{3} x = 0$.
$x = 0$.

Substitute into $\omega_B$: $(0 - 3\sqrt{3})^2 + (y-3)^2 = 144$.
$27 + (y-3)^2 = 144$.
$(y-3)^2 = 117$.
$y = 3 \pm \sqrt{117} = 3 \pm 3\sqrt{13}$.

$\sqrt{117} = \sqrt{9 \cdot 13} = 3\sqrt{13} \approx 3 \cdot 3.6055512 = 10.816654$.

Points:
Point B-C (1): $(0, 3 + 10.816654) = (0, 13.816654)$.
Point B-C (2): $(0, 3 - 10.816654) = (0, -7.816654)$.

Which is closer to vertex $C = (9\sqrt{3}, -9) = (15.588, -9)$?

Point B-C (1): $(0, 13.817)$. Distance to $C$: $\sqrt{15.588^2 + (13.817+9)^2} = \sqrt{242.98 + 521.3} = \sqrt{764.3} \approx 27.65$.

Point B-C (2): $(0, -7.817)$. Distance to $C$: $\sqrt{15.588^2 + (-7.817+9)^2} = \sqrt{242.98 + 1.386} = \sqrt{244.37} \approx 15.63$.

So Point B-C (2) is closer to $C$.

Now let me identify the six points and classify.

The six intersection points:

From $\omega_A \cap \omega_B$:
- $P_{AB1} = (11.966, -6.908)$ (far from $A$, near edge $AB$)
- $P_{AB2} = (-6.769, 3.908)$ (close to $A$)

From $\omega_A \cap \omega_C$:
- $P_{AC1} = (-11.966, -6.908)$ (far from $A$, near edge $AC$)
- $P_{AC2} = (6.769, 3.908)$ (close to $A$)

From $\omega_B \cap \omega_C$:
- $P_{BC1} = (0, 13.817)$ (far from $C$, near edge $BC$)
- $P_{BC2} = (0, -7.817)$ (close to $C$)

Now, "The three intersection points closest to the vertices" form the large triangle.

Closest to each vertex:
- Closest to $A$: $P_{AB2} = (-6.769, 3.908)$ and $P_{AC2} = (6.769, 3.908)$. 

Wait, each vertex has two circles meeting near it. For vertex $A$, the two circles are $\omega_B$ and $\omega_C$ (since $\omega_A$ is at vertex $A$, the other two circles pass near $A$).

Actually let me reconsider. The three intersection points closest to the vertices:

For vertex $A$: the two points near $A$. These are the intersections of $\omega_B$ and $\omega_C$ (both pass near $A$).

Wait, I need to reconsider which circles are near each vertex.

$\omega_A$ is near $A$ (center $(0,-6)$, but it's the circle tangent at $A$). Actually $\omega_A$ passes through $A$ region.

Hmm, let me reconsider.

The three circles:
$\omega_A$: center $(0,-6)$, radius 12. Passes near $A=(0,18)$.
$\omega_B$: center $(3\sqrt3, 3)$, radius 12. Passes near $B = (-9\sqrt3, -9) = (-15.588, -9)$.
$\omega_C$: center $(-3\sqrt3, 3)$, radius 12. Passes near $C = (9\sqrt3, -9) = (15.588, -9)$.

Near vertex $A = (0, 18)$:
Which circles pass near? $\omega_B$ and $\omega_C$ (they have points near $A$). Also $\omega_A$ passes through $A$ but its other intersection is far.

The intersection points near $A$ come from $\omega_B \cap \omega_C$:
$P_{BC1} = (0, 13.817)$ (close to $A$)
$P_{BC2} = (0, -7.817)$ (far from $A$)

So closest to $A$: $P_{BC1} = (0, 13.817)$.

Hmm wait, but I need to identify the three closest to vertices and the three far.

Let me reconsider. The six points:

1. $P_{AB1} = (11.966, -6.908)$
2. $P_{AB2} = (-6.769, 3.908)$
3. $P_{AC1} = (-11.966, -6.908)$
4. $P_{AC2} = (6.769, 3.908)$
5. $P_{BC1} = (0, 13.817)$
6. $P_{BC2} = (0, -7.817)$

Now, "The three intersection points closest to the vertices of $\triangle ABC$."

Each vertex has a nearby intersection point. Let me find the closest point to each vertex.

Vertex $A = (0, 18)$:
Distances:
$P_{AB1}$: $\sqrt{11.966^2 + (18+6.908)^2} = \sqrt{143.19 + 576.2} = \sqrt{719.4} \approx 26.82$.
$P_{AB2}$: $\sqrt{6.769^2 + (18-3.908)^2} = \sqrt{45.82 + 198.6} = \sqrt{244.4} \approx 15.63$.
$P_{AC1}$: symmetric to $P_{AB1}$: 26.82.
$P_{AC2}$: symmetric to $P_{AB2}$: 15.63.
$P_{BC1}$: 13.82 (computed).
$P_{BC2}$: 26.82.

Closest to $A$: $P_{BC1} = (0, 13.817)$, distance 13.82.

Vertex $B = (-15.588, -9)$:
By symmetry (120° rotation), closest to $B$ is the point near $B$.

Let me determine which point is near $B$. By rotational symmetry, the three "close" points are $P_{BC1}$ and its rotations.

Actually, let me just identify the close points by symmetry.

The three "closest to vertices" points form a large equilateral triangle. By symmetry, they are:
- $P_{BC1} = (0, 13.817)$ (near $A$)
- Its rotation by 120° (near $B$)
- Its rotation by 240° (near $C$)

The three "far" points form the smaller equilateral triangle:
- $P_{AB1}$ (near edge $AB$, far from vertices)... 

Actually, let me identify the large triangle vertices:

Large triangle (closest to vertices):
$L_1 = P_{BC1} = (0, 13.817)$
$L_2 = $ rotation of $L_1$ by 120° about $O$.
$L_3 = $ rotation by 240°.

Rotation by 120°: $(x,y) \to (x\cos120° - y\sin120°, x\sin120° + y\cos120°)$.
$\cos120° = -1/2$, $\sin120° = \sqrt{3}/2$.

$L_2 = (0 \cdot (-1/2) - 13.817 \cdot (\sqrt3/2), 0 \cdot (\sqrt3/2) + 13.817 \cdot (-1/2))$
$= (-13.817 \cdot 0.8660254, -6.908)$
$= (-11.966, -6.908)$.

That's $P_{AC1}$! Good, consistent.

$L_3 = $ rotation by 240° (or -120°):
$\cos240° = -1/2$, $\sin240° = -\sqrt3/2$.
$L_3 = (0 \cdot (-1/2) - 13.817 \cdot (-\sqrt3/2), 0 \cdot (-\sqrt3/2) + 13.817 \cdot (-1/2))$
$= (11.966, -6.908)$.

That's $P_{AB1}$. Good.

So large triangle:
$L_1 = (0, 13.817)$
$L_2 = (-11.966, -6.908)$
$L_3 = (11.966, -6.908)$

Side length: distance $L_1 L_3$:
$\sqrt{(11.966)^2 + (13.817+6.908)^2} = \sqrt{143.19 + (20.725)^2} = \sqrt{143.19 + 429.5} = \sqrt{572.7} \approx 23.93$.

Now the small triangle (far points):
$S_1 = P_{AB2} = (-6.769, 3.908)$
$S_2 = P_{AC2} = (6.769, 3.908)$
$S_3 = P_{BC2} = (0, -7.817)$

Let me verify these form an equilateral triangle.

$S_1 S_2$: $\sqrt{(6.769+6.769)^2 + 0} = 13.538$.

$S_1 S_3$: $\sqrt{(-6.769)^2 + (3.908+7.817)^2} = \sqrt{45.82 + (11.725)^2} = \sqrt{45.82 + 137.5} = \sqrt{183.3} \approx 13.54$.

$S_2 S_3$: $\sqrt{(6.769)^2 + (3.908+7.817)^2} = \sqrt{45.82 + 137.5} = \sqrt{183.3} \approx 13.54$.

Great, equilateral with side $\approx 13.54$.

Now let me express the side length in the form $\sqrt{a} - \sqrt{b}$.

$S_1 S_2 = 2 \cdot 6.769 = 13.538$.

Actually, let me compute exactly.

$S_1 = (-6.769..., 3.908...)$, $S_2 = (6.769..., 3.908...)$.

$x$-coordinate of $S_1$: $\frac{3\sqrt3 - 3\sqrt{39}}{2}$.

$S_1 S_2 = 2 \cdot |x_{S1}| = 2 \cdot \frac{3\sqrt{39} - 3\sqrt3}{2} = 3\sqrt{39} - 3\sqrt3$.

Wait, $x_{S1} = \frac{3\sqrt3 - 3\sqrt{39}}{2}$ which is negative (since $\sqrt{39} > \sqrt3$).

$|x_{S1}| = \frac{3\sqrt{39} - 3\sqrt3}{2}$.

$S_1 S_2 = 2 |x_{S1}| = 3\sqrt{39} - 3\sqrt3$.

Let me verify: $3\sqrt{39} = 3 \cdot 6.244998 = 18.735$. $3\sqrt3 = 5.196$. Difference = 13.539. 

So side length $= 3\sqrt{39} - 3\sqrt3$.

Now write as $\sqrt{a} - \sqrt{b}$:
$3\sqrt{39} = \sqrt{9 \cdot 39} = \sqrt{351}$.
$3\sqrt3 = \sqrt{9 \cdot 3} = \sqrt{27}$.

Side length $= \sqrt{351} - \sqrt{27}$.

So $a = 351$, $b = 27$.

$a + b = 378$.

Wait, let me double-check the small triangle side length and make sure I've correctly identified which points form the small triangle.

Actually, let me reconsider the problem statement: "The three intersection points closest to the vertices of $\triangle ABC$ are the vertices of a large equilateral triangle in the interior of $\triangle ABC$, and the other three intersection points are the vertices of a smaller equilateral triangle."

So the small triangle is the "other three" (far points).

Small triangle side: $3\sqrt{39} - 3\sqrt{3} = \sqrt{351} - \sqrt{27}$.

$a + b = 351 + 27 = 378$.

Hmm wait, let me double-check the small triangle side length and make sure I've correctly identified which points form the small triangle.

Let me recompute the intersection points carefully.

Circle $\omega_A$: center $(0, -6)$, radius 12.
$x^2 + (y+6)^2 = 144$.

Circle $\omega_B$: center $(3\sqrt3, 3)$, radius 12.
$(x - 3\sqrt3)^2 + (y-3)^2 = 144$.

Subtract:
$x^2 + (y+6)^2 - (x-3\sqrt3)^2 - (y-3)^2 = 0$.

$x^2 - (x-3\sqrt3)^2 = x^2 - (x^2 - 6\sqrt3 x + 27) = 6\sqrt3 x - 27$.
$(y+6)^2 - (y-3)^2 = (y^2 + 12y + 36) - (y^2 - 6y + 9) = 18y + 27$.

Sum: $6\sqrt3 x - 27 + 18y + 27 = 6\sqrt3 x + 18y = 0$.
$\sqrt3 x + 3y = 0$, $y = -\frac{\sqrt3}{3}x = -\frac{x}{\sqrt3}$.

Substitute into $\omega_A$:
$x^2 + (-\frac{x}{\sqrt3} + 6)^2 = 144$.
$x^2 + \frac{x^2}{3} - \frac{12x}{\sqrt3} + 36 = 144$.
$\frac{4x^2}{3} - \frac{12x}{\sqrt3} - 108 = 0$.

$\frac{12}{\sqrt3} = \frac{12}{\sqrt3} = 4\sqrt3$.

$\frac{4x^2}{3} - 4\sqrt3 x - 108 = 0$.

Multiply by 3: $4x^2 - 12\sqrt3 x - 324 = 0$.
Divide by 4: $x^2 - 3\sqrt3 x - 81 = 0$.

$x = \frac{3\sqrt3 \pm \sqrt{27 + 324}}{2} = \frac{3\sqrt3 \pm \sqrt{351}}{2}$.

$\sqrt{351} \approx 18.735$.

$x_1 = \frac{5.196 + 18.735}{2} = \frac{23.931}{2} = 11.966$.
$x_2 = \frac{5.196 - 18.735}{2} = \frac{-13.539}{2} = -6.769$.

$y = -x/\sqrt3$:
$y_1 = -11.966/1.732 = -6.908$.
$y_2 = 6.769/1.732 = 3.908$.

So:
$P_{AB1} = (11.966, -6.908)$.
$P_{AB2} = (-6.769, 3.908)$.

Now, the small triangle is $\{P_{AB2}, P_{AC2}, P_{BC2}\}$:
$P_{AB2} = (-6.769, 3.908)$.
$P_{AC2} = (6.769, 3.908)$.
$P_{BC2} = (0, -7.817)$.

Side length $S_1 S_2 = 13.538 = 3\sqrt{39} - 3\sqrt3$.

Let me double-check $P_{BC2}$ exactly.

$\omega_B \cap \omega_C$: $x = 0$, $(y-3)^2 = 117$, $y = 3 \pm 3\sqrt{13}$.
$3\sqrt{13} = 10.817$.
$y_1 = 13.817$ (near $A$).
$y_2 = -7.817$ (near $C$/edge $BC$).

$P_{BC2} = (0, -7.817)$.

Side length of small triangle:
$S_1 S_2 = |x_{S2} - x_{S1}| = |6.769 - (-6.769)| = 13.538$.

$3\sqrt{39} - 3\sqrt3$:
$\sqrt{39} = 6.2450$. $3 \times 6.2450 = 18.735$.
$\sqrt3 = 1.73205$. $3 \times 1.73205 = 5.19615$.
Difference = 13.539. ✓.

So side $= \sqrt{351} - \sqrt{27}$.

$a = 351$, $b = 27$.
$a + b = 378$.

Let me just double-check the geometry of $\omega_A$ once more.

$A = (0, 18)$. Angle at $A$ is 60°. Bisector from $A$ goes straight down (negative $y$).

Center $P_A = (0, 18 - d)$ where $d = |AP_A|$.
$r_A = d \sin 30° = d/2$.

Internal tangency: $|OP_A| = R - r_A$.
$|OP_A| = |18 - d|$ (distance from origin to $(0, 18-d)$).

If $d > 18$: $|OP_A| = d - 18$.
$d - 18 = 18 - d/2$
$3d/2 = 36$
$d = 24$.
$r_A = 12$.
$P_A = (0, -6)$. ✓.

Let me verify tangency to line $AB$:
Line $AB$: from $A(0,18)$ to $B(-9\sqrt3, -9)$.
Direction: $(-9\sqrt3, -27)$, or simplify $(-\sqrt3, -3)$, or $(\sqrt3, 3)$ direction.
Line: $3x - \sqrt3 y + c = 0$. Plug $A$: $0 - 18\sqrt3 + c = 0$, $c = 18\sqrt3$.
$3x - \sqrt3 y + 18\sqrt3 = 0$.
Distance from $(0,-6)$: $\frac{|0 + 6\sqrt3 + 18\sqrt3|}{\sqrt{9+3}} = \frac{24\sqrt3}{\sqrt{12}} = \frac{24\sqrt3}{2\sqrt3} = 12$. ✓.

Everything checks.

Actually, let me reconsider whether the small triangle is really the "other three" and confirm the answer.

The six points:
Close to vertices (large triangle):
- Near $A$: $(0, 13.817)$
- Near $B$: $(-11.966, -6.908)$
- Near $C$: $(11.966, -6.908)$

Far from vertices (small triangle):
- Near edge $AB$: $(-6.769, 3.908)$
- Near edge $AC$: $(6.769, 3.908)$
- Near edge $BC$: $(0, -7.817)$

Small triangle side = $3\sqrt{39} - 3\sqrt3 = \sqrt{351} - \sqrt{27}$.

$a + b = 378.

Let me reconsider the whole problem once more to make sure.

Setup:
- $\omega$: center $O = (0,0)$, radius 18.
- $A = (0, 18)$, $B = (-9\sqrt3, -9)$, $C = (9\sqrt3, -9)$.
- $\omega_A$: center $(0,-6)$, radius 12.
- $\omega_B$: center $(3\sqrt3, 3)$, radius 12.
- $\omega_C$: center $(-3\sqrt3, 3)$, radius 12.

Intersections:
$\omega_A \cap \omega_B$: $(11.966, -6.908)$ and $(-6.769, 3.908)$.
$\omega_A \cap \omega_C$: $(-11.966, -6.908)$ and $(6.769, 3.908)$.
$\omega_B \cap \omega_C$: $(0, 13.817)$ and $(0, -7.817)$.

Large triangle (closest to vertices):
$(0, 13.817)$, $(-11.966, -6.908)$, $(11.966, -6.908)$.
Side $\approx 23.93$.

Small triangle (other three):
$(-6.769, 3.908)$, $(6.769, 3.908)$, $(0, -7.817)$.
Side $\approx 13.54 = \sqrt{351} - \sqrt{27}$.

$a + b = 351 + 27 = 378.

The side length of the smaller equilateral triangle is $\sqrt{351} - \sqrt{27}$.

$a = 351$, $b = 27$, $a + b = 378$.

Let me double-check $\sqrt{351} - \sqrt{27} \approx 18.735 - 5.196 = 13.539$.

And verify the small triangle is equilateral with this side:
$S_1 = (-6.769, 3.908)$, $S_2 = (6.769, 3.908)$, $S_3 = (0, -7.817)$.
$S_1 S_2 = 13.538$.
$S_1 S_3 = \sqrt{6.769^2 + 11.725^2} = \sqrt{45.82 + 137.48} = \sqrt{183.3} = 13.54$.
$S_2 S_3 = 13.54.

All consistent.

$a + b = 378.

The answer is 378.

Let me also verify the small triangle points lie inside the big triangle.

Big triangle vertices: $A(0,18)$, $B(-15.588, -9)$, $C(15.588, -9)$.

Small triangle vertices:
$S_1 = (-6.769, 3.908)$
$S_2 = (6.769, 3.908$
$S_3 = (0, -7.817)$

Check inside:
For $S_1 = (-6.769, 3.908)$:
Edge $AB$: $3x - \sqrt3 y + 18\sqrt3 = 3(-6.769) - 1.732(3.908) + 31.18 = -20.31 - 6.77 + 31.18 = 4.1 > 0$. ✓ (inside)
Edge $AC$: $-3x - \sqrt3 y + 18\sqrt3 = 20.31 - 6.77 + 31.18 = 44.7 > 0$. ✓
Edge $BC$: $y + 9 = 12.9 > 0$. ✓

For $S_3 = (0, -7.817)$:
Edge $AB$: $0 - 1.732(-7.817) + 31.18 = 13.54 + 31.18 = 44.7 > 0$. ✓
Edge $AC$: $0 + 13.54 + 31.18 > 0$. ✓
Edge $BC$: $-7.817 + 9 = 1.18 > 0$. ✓

All inside.

Final answer: 378.