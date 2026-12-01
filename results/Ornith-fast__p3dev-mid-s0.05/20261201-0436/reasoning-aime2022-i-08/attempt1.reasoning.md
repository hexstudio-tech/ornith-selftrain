Let me set up coordinates. We have an equilateral triangle $\triangle ABC$ inscribed in circle $\omega$ with radius $18$.

The circumradius is $R = 18$. For an equilateral triangle, the side length is $s = R\sqrt{3} = 18\sqrt{3}$.

Let me place the center of $\omega$ at origin $O$.

The vertices: Let me place them.
$A = (0, 18)$
$B = (-9\sqrt{3}, -9)$
$C = (9\sqrt{3}, -9)$

Now circle $\omega_A$ is tangent to sides $AB$ and $AC$ and internally tangent to $\omega$.

Since $\omega_A$ is tangent to $AB$ and $AC$, its center lies on the angle bisector from $A$, which is the $y$-axis (the axis of symmetry).

The angle at $A$ is $60°$, so the angle bisector makes the circle tangent to both sides. The center is at distance $d$ from $A$ along the bisector (downward, toward $O$).

The radius of $\omega_A$: The distance from center to side $AB$ equals radius $\rho_A$.

The angle between the bisector and side $AB$ is $30°$. So $\rho_A = d \sin 30° = d/2$.

Now internal tangency to $\omega$: The center of $\omega_A$ is at distance $18 - \rho_A$ from $O$.

Center of $\omega_A$ is at $(0, 18 - d)$ (since it's at distance $d$ below $A$).

Distance from $O$: $|18 - d|$. Since $d < 18$, this is $18 - d$.

Set $18 - d = 18 - \rho_A = 18 - d/2$.

Wait, that gives $18 - d = 18 - d/2$, so $-d = -d/2$, $d = 0$. That's wrong.

Let me reconsider. Hmm.

Wait, the center is at $(0, 18 - d)$ where $d$ is distance from $A$. Distance from $O$ is $|18 - d|$.

Internal tangency: distance between centers $= R - \rho_A = 18 - \rho_A$.

$\rho_A = d \sin 30° = d/2$.

$|18 - d| = 18 - d/2$.

If $d < 18$: $18 - d = 18 - d/2 \Rightarrow -d = -d/2$. Only $d = 0$.

That's not right. Let me reconsider.

Hmm, I think I need to reconsider the geometry. The circle $\omega_A$ is tangent to $AB$, $AC$ and internally tangent to $\omega$. 

Actually wait, maybe the center is on the far side. Let me reconsider.

Actually, let me reconsider. The incircle-like circle near vertex $A$. Its center is on segment from $A$ to $O$.

Let the center be $O_A = (0, y_0)$ with $y_0 < 18$.

Distance from $A = (0, 18)$: $d = 18 - y_0$.

Radius $\rho = d \sin(30°) = (18 - y_0)/2$.

Distance from $O = (0,0)$ to $O_A$: $|y_0| = y_0$ (assuming $y_0 > 0$).

Internal tangency: $|y_0| = 18 - \rho$.

$y_0 = 18 - (18 - y_0)/2$.
$y_0 = 18 - 9 + y_0/2$.
$y_0 = 9 + y_0/2$.
$y_0/2 = 9$.
$y_0 = 18$.

That gives $y_0 = 18$, which is point $A$. Something's off.

Hmm, let me reconsider. Maybe I have the wrong formula for distance from center to side.

Actually, let me reconsider. The distance from a point on the angle bisector to the sides.

The vertex angle is $60°$. The bisector splits it into two $30°$ angles.

If the center is at distance $d$ from vertex $A$ along the bisector, then the perpendicular distance to each side is $d \sin(30°) = d/2$. This is correct.

Hmm, but this gives a degenerate answer. Let me reconsider the tangency condition.

Oh wait, I think the issue is the direction. The circle $\omega_A$ near vertex $A$ is tangent to the two sides and to the big circle. But maybe it's not the small circle near the vertex; maybe it's a larger circle.

Actually, let's think again. As $d$ increases from $0$, the center moves down from $A$. The radius $\rho = d/2$ increases. Distance from $O$ to center is $18 - d$ (for $d < 18$).

For internal tangency: distance from $O$ to $O_A$ = $18 - \rho$.

$18 - d = 18 - d/2$? No.

Wait, I think I need to double-check: is $18 - d$ the distance from $O$? Center is at $(0, 18-d)$, so distance from origin is $|18 - d|$. Yes.

Hmm, so $18 - d = 18 - d/2$ leads to contradiction. 

Let me reconsider. Maybe the internal tangency means the small circle is inside $\omega$ and tangent, so distance between centers = $R - \rho$. That's what I did.

Wait, maybe I have the wrong value for the half-angle. Let me redo.

Actually, wait. Let me reconsider whether the perpendicular distance is $d \sin(30°)$.

Vertex $A = (0, 18)$. Side $AB$ goes from $A$ to $B = (-9\sqrt{3}, -9)$.

Direction of $AB$: $B - A = (-9\sqrt{3}, -27)$. Normalize: magnitude $= \sqrt{243 + 729} = \sqrt{972} = 18\sqrt{3}$. Good (side length).

Unit vector: $(-9\sqrt{3}/(18\sqrt{3}), -27/(18\sqrt{3})) = (-1/2, -27/(18\sqrt3))$.

$27/(18\sqrt3) = 3/(2\sqrt3) = 3\sqrt3/6 = \sqrt3/2$.

So unit vector along $AB$: $(-1/2, -\sqrt3/2)$.

The angle bisector direction from $A$ is $(0, -1)$ (straight down).

Angle between $(0,-1)$ and $(-1/2, -\sqrt3/2)$: $\cos\theta = (0)(-1/2) + (-1)(-\sqrt3/2) = \sqrt3/2$. So $\theta = 30°$. Good.

Center of $\omega_A$ at $A + d(0,-1) = (0, 18 - d)$.

Perpendicular distance to line $AB$: The line $AB$ passes through $A = (0,18)$ with direction $(-1/2, -\sqrt3/2)$. A normal to this line: $(\sqrt3/2, -1/2)$ (perpendicular to direction).

Distance from center $(0, 18-d)$ to line: The line can be written as $\{(0,18) + t(-1/2, -\sqrt3/2)\}$.

Vector from $A$ to center: $(0, -d)$.

Distance = $|(0,-d) \cdot (\sqrt3/2, -1/2)| = |0 \cdot \sqrt3/2 + (-d)(-1/2)| = d/2$. Good.

So $\rho = d/2$.

Distance from $O$ to center: $18 - d$.

Internal tangency: $18 - d = 18 - d/2$. Contradiction.

So something is fundamentally wrong with my setup. Let me reconsider the problem.

Oh! I bet the issue is that the circle is tangent to the sides but the tangent points are beyond... no wait.

Hmm, let me reconsider. Actually, maybe I mislabeled. Let me reconsider: maybe the circle is tangent to lines $AB$ and $AC$ extended, but positioned such that it's tangent to $\omega$ internally, and it's a big circle.

Actually, let me reconsider the tangency. Perhaps the circle is large enough that it's tangent to the two sides and internally tangent to $\omega$, sitting in the "corner" but large.

Let me parametrize differently. Center on the $y$-axis at $(0, h)$.

Distance to side $AB$: Let me recompute with general center.

Line $AB$: passes through $(0, 18)$, direction $(-1/2, -\sqrt3/2)$, normal $(\sqrt3/2, -1/2)$.

Line equation: $(\sqrt3/2)(x - 0) - (1/2)(y - 18) = 0$, i.e., $\frac{\sqrt3}{2}x - \frac12 y + 9 = 0$. Multiply by 2: $\sqrt3 x - y + 18 = 0$.

Distance from $(0, h)$: $|\sqrt3 \cdot 0 - h + 18|/|\text{normal}|$. Normal $(\sqrt3, -1)$, magnitude $2$.

Distance $= |{-h + 18}|/2 = (18 - h)/2$ (for $h < 18$).

So $\rho = (18 - h)/2$.

Distance from $O$ to center: $|h|$.

Internal tangency: $|h| = 18 - \rho = 18 - (18-h)/2$.

If $h > 0$: $h = 18 - 9 + h/2 = 9 + h/2 \Rightarrow h/2 = 9 \Rightarrow h = 18$. Degenerate.

Hmm. So indeed degenerate. This means a circle tangent to both sides $AB$, $AC$ and internally tangent to $\omega$ with center between $A$ and $O$ doesn't exist (other than degenerate). 

Wait, that can't be right physically. Let me think about it more carefully.

Actually, I realize the issue. The inscribed circle in the corner tangent to both sides has its center on the bisector. As it grows, at some point it will be tangent to $\omega$. But the tangency to $\omega$ should be when the circle touches $\omega$ from inside.

Let me reconsider. When the circle is small (near $A$), it's well inside $\omega$. As it grows, at some point it touches $\omega$. 

The condition for internal tangency: distance between centers = $R - \rho$.

Center at $(0, h)$, $\rho = (18-h)/2$, distance from $O$ = $h$ (assuming $h>0$).

Wait, but I need to double check whether $h$ or $18 - h$ etc.

Hold on. Let me reconsider. Actually, I wonder if the circle is tangent to the sides but on the other side, i.e., the circle is large and its center is below $O$.

Let me not assume $h > 0$. Let's just solve.

$\rho = (18 - h)/2$ — wait, this assumed $h < 18$ and center above origin. But actually the distance formula $|18 - h|/2$ works for any $h < 18$.

Distance from $O$ to center: $|h|$.

Case 1: $0 \le h < 18$. Internal tangency: $h = 18 - (18-h)/2$.
$h = 18 - 9 + h/2$
$h = 9 + h/2$
$h/2 = 9$
$h = 18$. Degenerate.

Case 2: $h < 0$. Center below origin. Distance from $O$ = $-h$. 
$-h = 18 - (18 - h)/2$.
$-h = 18 - 9 + h/2 = 9 + h/2$.
$-h - h/2 = 9$
$-3h/2 = 9$
$h = -6$.

So $h = -6$, $\rho = (18 - (-6))/2 = 24/2 = 12$.

Let me verify: center at $(0, -6)$, radius $12$. Distance from $O$: $6$. $R - \rho = 18 - 12 = 6$. ✓.

Distance to side $AB$: $(18 - (-6))/2 = 24/2 = 12$. ✓.

Great, so $\omega_A$ has center $(0, -6)$ and radius $12$.

Interesting, so the circle is quite large, centered below the origin.

Let me double-check this makes sense. The circle is tangent to $AB$ and $AC$ near vertex $A$ region but is large. Its center is at $(0, -6)$, which is below the centroid $O = (0,0)$. Radius $12$.

The topmost point of $\omega_A$: $(0, -6 + 12) = (0, 6)$. Hmm, that's inside the triangle.

Actually, let me reconsider the whole picture.

$\omega_A$: center $(0, -6)$, radius $12$.

By symmetry:
$\omega_B$: obtained by rotating $\omega_A$ by $120°$ around $O$.
$\omega_C$: by $240°$.

Rotation by $120°$ (counterclockwise): $(x, y) \to (x\cos120° - y \sin120°, x \sin120° + y\cos120°) = (-x/2 - y\sqrt3/2, x\sqrt3/2 - y/2)$.

Center of $\omega_A$: $(0, -6)$.

$\omega_B$ center: rotate $(0, -6)$ by $120°$:
$x' = -0/2 - (-6)\sqrt3/2 = 6\sqrt3/2 = 3\sqrt3$.

Wait let me recompute. $x = 0, y = -6$.
$x' = x\cos120 - y\sin120 = 0 \cdot(-1/2) - (-6)(\sqrt3/2) = 6\cdot\sqrt3/2 = 3\sqrt3$.
$y' = x\sin120 + y\cos120 = 0 + (-6)(-1/2) = 3$.

So $\omega_B$ center: $(3\sqrt3, 3)$, radius $12$.

$\omega_C$ center: rotate $(0,-6)$ by $240°$.
$\cos240 = -1/2$, $\sin240 = -\sqrt3/2$.
$x' = 0\cdot(-1/2) - (-6)(-\sqrt3/2) = -6\sqrt3/2 = -3\sqrt3$.
$y' = 0\cdot(-\sqrt3/2) + (-6)(-1/2) = 3$.

So $\omega_C$ center: $(-3\sqrt3, 3)$, radius $12$.

Let me verify these are tangent to the appropriate sides.

$\omega_B$ should be tangent to $BA$ and $BC$.

Actually, let me just find the intersection points.

We have three circles:
$\omega_A$: $x^2 + (y+6)^2 = 144$.
$\omega_B$: $(x - 3\sqrt3)^2 + (y - 3)^2 = 144$.
$\omega_C$: $(x + 3\sqrt3)^2 + (y - 3)^2 = 144$.

Now find intersections.

First, $\omega_A \cap \omega_B$.

$\omega_A$: $x^2 + y^2 + 12y + 36 = 144 \Rightarrow x^2 + y^2 + 12y - 108 = 0$.

$\omega_B$: $x^2 - 6\sqrt3 x + 27 + y^2 - 6y + 9 = 144 \Rightarrow x^2 + y^2 - 6\sqrt3 x - 6y + 36 - 144 = 0 \Rightarrow x^2 + y^2 - 6\sqrt3 x - 6y - 108 = 0$.

Subtract $\omega_A - \omega_B$:
$(12y) - (-6\sqrt3 x - 6y) = 0$
$12y + 6\sqrt3 x + 6y = 0$
$6\sqrt3 x + 18 y = 0$
$\sqrt3 x + 3y = 0$
$x = -3y/\sqrt3 = -\sqrt3 y$.

So the radical axis of $\omega_A, \omega_B$ is $x = -\sqrt3 y$.

Substitute into $\omega_A$: $(-\sqrt3 y)^2 + (y+6)^2 = 144$.
$3y^2 + y^2 + 12y + 36 = 144$.
$4y^2 + 12y - 108 = 0$.
$y^2 + 3y - 27 = 0$.
$y = \frac{-3 \pm \sqrt{9 + 108}}{2} = \frac{-3 \pm \sqrt{117}}{2}$.

$\sqrt{117} = \sqrt{9 \cdot 13} = 3\sqrt{13} \approx 10.817$.

$y_1 = \frac{-3 + 10.817}{2} = \frac{7.817}{2} = 3.908$.
$y_2 = \frac{-3 - 10.817}{2} = \frac{-13.817}{2} = -6.908$.

Corresponding $x = -\sqrt3 y$:
For $y_1 = 3.908$: $x_1 = -\sqrt3 \cdot 3.908 = -1.732 \cdot 3.908 = -6.770$.
For $y_2 = -6.908$: $x_2 = -\sqrt3 \cdot (-6.908) = 11.969$.

So $\omega_A \cap \omega_B$: $(-6.770, 3.908)$ and $(11.969, -6.908)$.

Let me identify which is closer to vertex $C$ (since $\omega_A$ and $\omega_B$ are the circles at $A$ and $B$, their intersection points... the one closer to $C$ is the "inner" one).

Hmm wait, let me think about which intersection points are "closest to the vertices."

The three circles pairwise intersect. Each pair gives 2 points. Total 6 points.

For pair $(\omega_A, \omega_B)$: the two points are $(-6.770, 3.908)$ and $(11.969, -6.908)$.

Vertex $C = (9\sqrt3, -9) = (15.588, -9)$. Vertex $A = (0, 18)$. Vertex $B = (-9\sqrt3, -9) = (-15.588, -9)$.

The intersection point closer to vertex... Let me think. The point $(11.969, -6.908)$ is near the bottom right, close to $C$. The point $(-6.770, 3.908)$ is more central/left.

Actually, the three intersection points closest to the vertices: each vertex has a nearby intersection point.

By symmetry, the three "inner" points (closest to vertices) form a large triangle, and three "outer" points form a small triangle.

Wait, let me reconsider. Let me compute all six points.

Pair $(\omega_A, \omega_B)$: radical axis $x = -\sqrt3 y$.
Points: $P_1 = (-6.770, 3.908)$, $P_2 = (11.969, -6.908)$.

Pair $(\omega_B, \omega_C)$: by symmetry (rotate the above by $120°$... actually let me think about which pairs).

Actually, let me use symmetry. The configuration has 3-fold rotational symmetry ($120°$). 

The intersection points come in orbits under rotation.

Let me find all pairwise intersections.

Pair $(\omega_A, \omega_B)$: points $(-6.770, 3.908)$ and $(11.969, -6.908)$.

Pair $(\omega_B, \omega_C)$: These are circles centered at $(3\sqrt3, 3)$ and $(-3\sqrt3, 3)$. By symmetry (reflection across $y$-axis maps $\omega_B \leftrightarrow \omega_C$), the radical axis is $x = 0$ (the $y$-axis). 

Let me verify: $\omega_B$: $x^2 + y^2 - 6\sqrt3 x - 6y - 108 = 0$. $\omega_C$: $(x+3\sqrt3)^2 + (y-3)^2 = 144 \Rightarrow x^2 + 6\sqrt3 x + 27 + y^2 - 6y + 9 - 144 = 0 \Rightarrow x^2 + y^2 + 6\sqrt3 x - 6y - 108 = 0$.

Subtract $\omega_B - \omega_C$: $-12\sqrt3 x = 0 \Rightarrow x = 0$. 

Substitute $x = 0$ into $\omega_B$: $0 + y^2 - 6y - 108 + ... $ wait let me use $\omega_B$ expanded: $x^2 + y^2 - 6\sqrt3 x - 6y - 108 = 0$. With $x=0$: $y^2 - 6y - 108 = 0$.
$y = \frac{6 \pm\sqrt{36 + 432}}{2} = \frac{6 \pm \sqrt{468}}{2}$.
$\sqrt{468} = \sqrt{4 \cdot 117} = 2\sqrt{117} = 2 \cdot 3\sqrt{13} = 6\sqrt{13} \approx 21.633$.
$y = (6 + 21.633)/2 = 13.817$ or $y = (6 - 21.633)/2 = -7.817$.

Points: $(0, 13.817)$ and $(0, -7.817)$.

The point $(0, 13.817)$ is near vertex $A$ (top). The point $(0, -7.817)$ is near the bottom (between $B$ and $C$).

Pair $(\omega_C, \omega_A)$: circles centered at $(-3\sqrt3, 3)$ and $(0, -6)$. By symmetry (this is like pair $A,B$ reflected).

Actually, let me get the radical axis. $\omega_C$: $x^2 + y^2 + 6\sqrt3 x - 6y - 108 = 0$. $\omega_A$: $x^2 + y^2 + 12y - 108 = 0$.

Subtract $\omega_C - \omega_A$: $6\sqrt3 x - 6y - 12y = 0 \Rightarrow 6\sqrt3 x - 18 y = 0 \Rightarrow \sqrt3 x - 3y = 0 \Rightarrow x = 3y/\sqrt3 = \sqrt3 y$.

Substitute into $\omega_A$: $x^2 + (y+6)^2 = 144$, $x = \sqrt3 y$, $x^2 = 3y^2$.
$3y^2 + y^2 + 12y + 36 = 144$
$4y^2 + 12y - 108 = 0$
$y^2 + 3y - 27 = 0$
$y = \frac{-3 \pm 3\sqrt{13}}{2}$.

Same as before! $y = 3.908$ or $y = -6.908$.
$x = \sqrt3 y$: 
$y = 3.908 \Rightarrow x = 6.770$.
$y = -6.908 \Rightarrow x = -11.969$.

Points: $(6.770, 3.908)$ and $(-11.969, -6.908)$.

Now let me collect all six points:

From $(\omega_A, \omega_B)$: 
$P_{AB,1} = (-6.770, 3.908)$
$P_{AB,2} = (11.969, -6.908)$

From $(\omega_B, \omega_C)$:
$P_{BC,1} = (0, 13.817)$
$P_{BC,2} = (0, -7.817)$

From $(\omega_C, \omega_A)$:
$P_{CA,1} = (6.770, 3.908)$
$P_{CA,2} = (-11.969, -6.908)$

Now, which are closest to the vertices?

Vertex $A = (0, 18)$: closest point is $P_{BC,1} = (0, 13.817)$. Distance $\approx 4.18$.

Vertex $B = (-15.588, -9)$: Let me compute distances to candidate points.
$P_{CA,2} = (-11.969, -6.908)$: distance $= \sqrt{(-15.588+11.969)^2 + (-9+6.908)^2} = \sqrt{(-3.619)^2 + (-2.092)^2} = \sqrt{13.1 + 4.38} = \sqrt{17.48} = 4.18$.
So $P_{CA,2}$ is close to $B$.

Vertex $C = (15.588, -9)$: 
$P_{AB,2} = (11.969, -6.908)$: distance $= \sqrt{(15.588 - 11.969)^2 + (-9+6.908)^2} = \sqrt{3.619^2 + 2.092^2} = 4.18$.
So $P_{AB,2}$ is close to $C$.

So the three points closest to vertices (large triangle):
$P_{BC,1} = (0, 13.817)$ (near $A$)
$P_{CA,2} = (-11.969, -6.908)$ (near $B$)
$P_{AB,2} = (11.969, -6.908)$ (near $C$)

These form a large equilateral triangle.

The other three (small triangle):
$P_{AB,1} = (-6.770, 3.908)$
$P_{BC,2} = (0, -7.817)$
$P_{CA,1} = (6.770, 3.908)$

Let me verify these form an equilateral triangle and compute side length.

$P_{AB,1} = (-6.770, 3.908)$
$P_{CA,1} = (6.770, 3.908)$
$P_{BC,2} = (0, -7.817)$

Distance $P_{AB,1}$ to $P_{CA,1}$: $\sqrt{(6.770-(-6.770))^2 + 0} = 13.540$.

Distance $P_{AB,1}$ to $P_{BC,2}$: $\sqrt{(-6.770 - 0)^2 + (3.908 - (-7.817))^2} = \sqrt{45.83 + (11.725)^2} = \sqrt{45.83 + 137.48} = \sqrt{183.31} = 13.54$.

Great, equilateral with side $\approx 13.54$.

Now let me get exact values.

$\sqrt{13} \approx 3.605551$.

$P_{AB,1}$: $x = -\sqrt3 y$ where $y = \frac{-3 + 3\sqrt{13}}{2}$.

Wait, for pair $(\omega_A, \omega_B)$, we had $y = \frac{-3 \pm 3\sqrt{13}}{2}$, $x = -\sqrt3 y$.

$P_{AB,1} = (-6.770, 3.908)$ corresponds to $y = \frac{-3 + 3\sqrt{13}}{2}$ (positive $y$).

$y = \frac{-3 + 3\sqrt{13}}{2} = \frac{3(\sqrt{13} - 1)}{2}$.

$x = -\sqrt3 \cdot \frac{3(\sqrt{13}-1)}{2} = \frac{-3\sqrt3(\sqrt{13}-1)}{2}$.

$P_{CA,1} = (6.770, 3.908)$: $x = \sqrt3 y$, $y = \frac{3(\sqrt{13}-1)}{2}$.
$x = \sqrt3 \cdot \frac{3(\sqrt{13}-1)}{2} = \frac{3\sqrt3(\sqrt{13}-1)}{2}$.

$P_{BC,2} = (0, -7.817)$: $y = \frac{6 - 6\sqrt{13}}{2} = 3 - 3\sqrt{13} = 3(1 - \sqrt{13})$.

Let me verify: $y = 3 - 3\sqrt{13} = 3 - 3(3.6055) = 3 - 10.817 = -7.817$. ✓

Now compute side length of small triangle.

Side = distance between $P_{AB,1}$ and $P_{CA,1}$ (both at height $y = \frac{3(\sqrt{13}-1)}{2}$):
$= |x_{CA} - x_{AB}| = \frac{3\sqrt3(\sqrt{13}-1)}{2} - \frac{-3\sqrt3(\sqrt{13}-1)}{2} = 3\sqrt3(\sqrt{13}-1)$.

Wait, that's the horizontal distance. But let me double check it's a side.

$P_{AB,1} = (-\frac{3\sqrt3(\sqrt{13}-1)}{2}, \frac{3(\sqrt{13}-1)}{2})$
$P_{CA,1} = (\frac{3\sqrt3(\sqrt{13}-1)}{2}, \frac{3(\sqrt{13}-1)}{2})$

Distance $= 3\sqrt3(\sqrt{13}-1)$.

Let me compute: $\sqrt3 \approx 1.7320508$. $\sqrt{13} - 1 \approx 2.605551$.
$3 \cdot 1.7320508 \cdot 2.605551 = 3 \cdot 4.513... $

$1.7320508 \cdot 2.605551 = 4.5130$. Times 3 = 13.539. ✓ matches.

So side length $= 3\sqrt3(\sqrt{13} - 1) = 3\sqrt{39} - 3\sqrt3$.

Hmm, but the problem says the side length is $\sqrt{a} - \sqrt{b}$.

$3\sqrt{39} = \sqrt{9 \cdot 39} = \sqrt{351}$.
$3\sqrt3 = \sqrt{9 \cdot 3} = \sqrt{27}$.

So side length $= \sqrt{351} - \sqrt{27}$.

Thus $a = 351$, $b = 27$, $a + b = 378$.

Wait, let me double-check the side length computation using another pair to be sure.

Distance $P_{AB,1}$ to $P_{BC,2}$:
$P_{AB,1} = (-6.770, 3.908)$
$P_{BC,2} = (0, -7.817)$
$\Delta x = 6.770$, $\Delta y = 3.908 - (-7.817) = 11.725$.
Distance $= \sqrt{6.770^2 + 11.725^2} = \sqrt{45.83 + 137.48} = \sqrt{183.31} = 13.54$. ✓

And $3\sqrt{39} - 3\sqrt3$: 
$3\sqrt{39} = 3 \cdot 6.2450 = 18.735$.
$3\sqrt3 = 5.196$.
$18.735 - 5.196 = 13.539$. ✓

Great.

So $a + b = 351 + 27 = 378$.

Wait, I should double-check the problem statement interpretation and the "closest to vertices" assignment, and make sure the small triangle is correct.

Actually, let me reconsider which points form the small triangle. We have 6 points:

1. $P_{AB,1} = (-6.770, 3.908)$
2. $P_{AB,2} = (11.969, -6.908)$
3. $P_{BC,1} = (0, 13.817)$
4. $P_{BC,2} = (0, -7.817)$
5. $P_{CA,1} = (6.770, 3.908)$
6. $P_{CA,2} = (-11.969, -6.908)$

The three closest to vertices: near $A$: $P_{BC,1}$; near $B$: $P_{CA,2}$; near $C$: $P_{AB,2}$. Large triangle.

The other three: $P_{AB,1}, P_{BC,2}, P_{CA,1}$. Small triangle.

Let me verify the small triangle is equilateral with the computed side.

Actually, I realize I should double-check by computing all pairwise distances among the 3 small points.

Small points:
$S_1 = P_{AB,1} = (-6.770, 3.908)$
$S_2 = P_{CA,1} = (6.770, 3.908)$
$S_3 = P_{BC,2} = (0, -7.817)$

$|S_1 S_2| = 13.540$ (horizontal).
$|S_1 S_3| = \sqrt{6.770^2 + (3.908+7.817)^2} = \sqrt{45.83 + 137.48} = 13.54$.
$|S_2 S_3| = \sqrt{6.770^2 + 11.725^2} = 13.54$.

All equal. 

Side length $= 3\sqrt{39} - 3\sqrt3 = \sqrt{351} - \sqrt{27}$.

$a + b = 378$.

Hmm wait, let me reconsider whether the small triangle is really the one I identified. The problem says: "The three intersection points closest to the vertices of $\triangle ABC$ are the vertices of a large equilateral triangle in the interior of $\triangle ABC$, and the other three intersection points are the vertices of a smaller equilateral triangle."

So yes, the small triangle is the "other three."

Let me just re-examine the exact values once more.

$\omega_A$: center $(0, -6)$, radius $12$.

Pair $\omega_A \cap \omega_B$:
$\omega_A$: $x^2 + y^2 + 12y - 108 = 0$.
$\omega_B$: $x^2 + y^2 - 6\sqrt3 x - 6y - 108 = 0$.
Difference: $12y + 6\sqrt3 x + 6y = 0 \Rightarrow 6\sqrt3 x + 18y = 0 \Rightarrow \sqrt3 x + 3y = 0 \Rightarrow x = -\sqrt3 y$.

Plug in: $3y^2 + y^2 + 12y + 36 - 144 = 0$? Wait, let me redo.

$x^2 = 3y^2$. $(y+6)^2 = y^2 + 12y + 36$.
$3y^2 + y^2 + 12y + 36 = 144$.
$4y^2 + 12y - 108 = 0$.
$y^2 + 3y - 27 = 0$.
$y = \frac{-3 \pm\sqrt{9+108}}{2} = \frac{-3\pm\sqrt{117}}{2}$.

$\sqrt{117} = 3\sqrt{13}$.

$y = \frac{-3 + 3\sqrt{13}}{2}$ (larger) or $\frac{-3 - 3\sqrt{13}}{2}$ (smaller).

For $P_{AB,1}$ (closer to center, near $C$): We determined $P_{AB,1} = (-6.770, 3.908)$ with $y = \frac{-3+3\sqrt{13}}{2}$.

Check: $\frac{-3 + 3(3.60555)}{2} = \frac{-3 + 10.8167}{2} = \frac{7.8167}{2} = 3.908$. ✓
$x = -\sqrt3 (3.908) = -6.770$. ✓

Small triangle top points $S_1, S_2$ at $y = \frac{-3+3\sqrt{13}}{2} = \frac{3(\sqrt{13}-1)}{2}$.

$x$-coordinates: $\pm\frac{3\sqrt3(\sqrt{13}-1)}{2}$.

Horizontal side: $3\sqrt3(\sqrt{13}-1)$.

Let me also verify with the vertical extent.

$S_3 = P_{BC,2} = (0, 3 - 3\sqrt{13})$.

Distance $S_1 S_3$:
$\Delta x = \frac{3\sqrt3(\sqrt{13}-1)}{2}$.
$\Delta y = \frac{3(\sqrt{13}-1)}{2} - (3 - 3\sqrt{13}) = \frac{3(\sqrt{13}-1)}{2} - 3(1 - \sqrt{13})$.
$= \frac{3(\sqrt{13}-1)}{2} + 3(\sqrt{13} - 1) = 3(\sqrt{13}-1)[\frac12 + 1] = 3(\sqrt{13}-1)\cdot\frac32 = \frac{9(\sqrt{13}-1)}{2}$.

Distance$^2 = [\frac{3\sqrt3(\sqrt{13}-1)}{2}]^2 + [\frac{9(\sqrt{13}-1)}{2}]^2$.
$= \frac{9 \cdot 3 (\sqrt{13}-1)^2}{4} + \frac{81(\sqrt{13}-1)^2}{4}$
$= \frac{27(\sqrt{13}-1)^2 + 81(\sqrt{13}-1)^2}{4}$
$= \frac{108(\sqrt{13}-1)^2}{4}$
$= 27(\sqrt{13}-1)^2$.

Distance $= \sqrt{27}(\sqrt{13}-1) = 3\sqrt3(\sqrt{13}-1)$. ✓

Great, consistent.

Side length $= 3\sqrt3(\sqrt{13} - 1) = 3\sqrt{39} - 3\sqrt3 = \sqrt{351} - \sqrt{27}$.

$a = 351$, $b = 27$.

$a + b = 378$.

Actually, let me reconsider whether the side length should be written as $\sqrt{a} - \sqrt{b}$ with the constraint. $\sqrt{351} - \sqrt{27}$. Both positive integers. $a + b = 378$.

Let me double-check $3\sqrt{39}$: $3^2 \cdot 39 = 9 \cdot 39 = 351$. $\sqrt{351}$. And $3\sqrt3 = \sqrt{27}$.

$351 + 27 = 378$.

Actually, let me reconsider the problem once more to be sure I haven't misread.

"Equilateral triangle $\triangle ABC$ is inscribed in circle $\omega$ with radius $18$." ✓ $R = 18$.

"Circle $\omega_A$ is tangent to sides $\overline{AB}$ and $\overline{AC}$ and is internally tangent to $\omega$." ✓

"Circles $\omega_B$ and $\omega_C$ are defined analogously." ✓

"Circles $\omega_A, \omega_B, \omega_C$ meet in six points—two points for each pair of circles." ✓ (each pair intersects in 2 points since distance between centers $6 < 24 = 2\rho$ and $> 0$.)

"The three intersection points closest to the vertices... large equilateral triangle... the other three... smaller equilateral triangle. Side length $\sqrt a - \sqrt b$."

So the answer is $378$.

Hmm, let me reconsider whether I've correctly identified which intersection points are "closest to the vertices."

The six points:
Near $A$ (top): $P_{BC,1} = (0, 13.817)$. 
Near $B$ (bottom left): $P_{CA,2} = (-11.969, -6.908)$.
Near $C$ (bottom right): $P_{AB,2} = (11.969, -6.908)$.

These three form the large triangle.

The remaining three:
$P_{AB,1} = (-6.770, 3.908)$
$P_{BC,2} = (0, -7.817)$
$P_{CA,1} = (6.770, 3.908)$

These form the small triangle.

Let me verify the large triangle side length too, just for sanity.

$P_{BC,1} = (0, 13.817)$
$P_{AB,2} = (11.969, -6.908)$
$P_{CA,2} = (-11.969, -6.908)$

$|P_{BC,1} P_{AB,2}| = \sqrt{11.969^2 + (13.817+6.908)^2} = \sqrt{143.26 + 20.725^2} = \sqrt{143.26 + 429.53} = \sqrt{572.79} = 23.93$.

Let me express exactly. $P_{BC,1}$: $y = \frac{6 + 6\sqrt{13}}{2} = 3 + 3\sqrt{13} = 3(1+\sqrt{13})$.

$P_{AB,2}$: $y = \frac{-3 - 3\sqrt{13}}{2}$, $x = -\sqrt3 y = -\sqrt3 \cdot \frac{-3-3\sqrt{13}}{2} = \frac{3\sqrt3(1+\sqrt{13})}{2}$.

Hmm, let me compute the side.

$P_{BC,1} = (0, 3(1+\sqrt{13}))$.
$P_{AB,2} = (\frac{3\sqrt3(1+\sqrt{13})}{2}, \frac{-3(1+\sqrt{13})}{2})$.

$\Delta x = \frac{3\sqrt3(1+\sqrt{13})}{2}$.
$\Delta y = 3(1+\sqrt{13}) - \frac{-3(1+\sqrt{13})}{2} = 3(1+\sqrt{13}) + \frac{3(1+\sqrt{13})}{2} = \frac{3(1+\sqrt{13})\cdot 3}{2} = \frac{9(1+\sqrt{13})}{2}$.

Distance$^2 = \frac{27(1+\sqrt{13})^2}{4} + \frac{81(1+\sqrt{13})^2}{4} = \frac{108(1+\sqrt{13})^2}{4} = 27(1+\sqrt{13})^2$.

Distance $= 3\sqrt3(1+\sqrt{13})$.

Numerically: $3\sqrt3 = 5.196$, $1 + \sqrt{13} = 4.6055$. Product $= 23.93$. ✓ matches.

Good, large triangle side $\approx 23.93$, small triangle side $\approx 13.54$.

So the smaller triangle side is $\sqrt{351} - \sqrt{27}$.

$a + b = 351 + 27 = 378$.

Actually, let me reconsider whether the small triangle is really the one I identified. The problem says: "The three intersection points closest to the vertices of $\triangle ABC$ are the vertices of a large equilateral triangle in the interior of $\triangle ABC$, and the other three intersection points are the vertices of a smaller equilateral triangle."

So yes, the small triangle is the "other three."

Side length $= 3\sqrt3(\sqrt{13}-1) = \sqrt{351} - \sqrt{27}$.

$a + b = 378$.

Let me reconsider the radius of the small circles once more.

$R = 18$. Circle $\omega_A$ tangent to $AB, AC$ (angle $60°$ at $A$), internally tangent to $\omega$.

Let $\rho$ = radius, $d$ = distance from $A$ to center along bisector.

$\rho = d \sin 30° = d/2$.

Distance from $O$ to center: The center is at distance $d$ from $A$ toward $O$. $AO = R = 18$. So center is at distance $18 - d$ from $O$ (if center between $A$ and $O$, i.e., $d < 18$). But we found $d = 24 > 18$, so center is beyond $O$ (below $O$), at distance $d - 18 = 6$ from $O$.

Internal tangency: distance between centers $= R - \rho$.
$d - 18 = 18 - \rho = 18 - d/2$.
$d - 18 = 18 - d/2$
$d + d/2 = 36$
$3d/2 = 36$
$d = 24$.
$\rho = 12$.

Center of $\omega_A$: at distance $d = 24$ from $A$ toward $O$. $A = (0,18)$, direction to $O$ is $(0,-1)$. Center $= (0, 18 - 24) = (0, -6)$. ✓

Great.

So the final answer is $378$.

Actually, let me reconsider if perhaps the problem intends the circles to be tangent to the segments (sides) properly, and confirm the tangent points are on the segments.

$\omega_A$ center $(0,-6)$, radius $12$. Tangent to line $AB$: $\sqrt3 x - y + 18 = 0$.

Foot of perpendicular from $(0,-6)$ to line $AB$. 

Line $AB$ direction $(-1/2, -\sqrt3/2)$. Normal $(\sqrt3, -1)/2$... let me just find foot.

The perpendicular from center $(0,-6)$ to line. The line: $\sqrt3 x - y + 18 = 0$. 

Foot: $(x_0, y_0) = (0, -6) - \frac{\sqrt3\cdot0 - (-6) + 18}{(\sqrt3)^2 + (-1)^2}(\sqrt3, -1)$.

Numerator: $0 + 6 + 18 = 24$. Denominator: $3 + 1 = 4$. Factor: $24/4 = 6$.

Foot: $(0, -6) - 6(\sqrt3, -1) = (0 - 6\sqrt3, -6 + 6) = (-6\sqrt3, 0)$.

Is $(-6\

Time is up. Stop thinking and write the final answer now.