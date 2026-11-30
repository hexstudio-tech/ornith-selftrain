Let me set up coordinates. We have an equilateral triangle $\triangle ABC$ inscribed in circle $\omega$ with radius $18$.

For an equilateral triangle inscribed in a circle of radius $R = 18$, the side length is $R\sqrt{3} = 18\sqrt{3}$.

Let me place the center of $\omega$ at the origin $O$.

Circle $\omega_A$ is tangent to sides $AB$ and $AC$ and internally tangent to $\omega$. This circle is centered on the angle bisector from $A$, which passes through the center $O$.

Let me compute the radius of $\omega_A$.

The center of $\omega_A$ is on line $AO$ extended (the axis of symmetry through $A$). Let's set up: $A$ is at distance $R = 18$ from $O$.

Let me put $A$ at the top. The angle at $A$ is $60°$, so the half-angle is $30°$.

Let the center of $\omega_A$ be at distance $d$ from $A$ along the axis. The circle is tangent to $AB$ and $AC$. The distance from center to each side equals the radius $r_A$.

The distance from a point on the angle bisector at distance $d$ from vertex $A$ to each side is $d \sin(30°) = d/2$. So $r_A = d/2$.

The circle is internally tangent to $\omega$. The center of $\omega_A$ is at distance $18 - r_A$ from $O$ (since it's inside $\omega$ and tangent internally, on the same side as $A$).

Wait, let me think. $A$ is at distance $18$ from $O$. The center of $\omega_A$ is between $A$ and $O$ (closer to $A$). Distance from $O$ to center of $\omega_A$ is $18 - r_A$.

Distance from $O$ to center of $\omega_A$ = $18 - d$ (since center is at distance $d$ from $A$, and $A$ is at distance $18$ from $O$, along the same line).

So $18 - d = 18 - r_A = 18 - d/2$.

That gives $-d = -d/2$, so $d = 0$. That's wrong.

Let me reconsider. The center of $\omega_A$ is at distance $d$ from $A$. Its distance from $O$ is $18 - d$ if it's between $O$ and $A$. For internal tangency, distance between centers = $R - r_A = 18 - r_A$.

So $18 - d = 18 - r_A = 18 - d/2$.

Hmm, $18 - d = 18 - d/2 \Rightarrow d = d/2 \Rightarrow d = 0$. 

That's not right. Let me reconsider the geometry.

Actually, the issue is that the circle $\omega_A$ tangent to $AB$ and $AC$ and internally tangent to $\omega$ should be near vertex $A$. Let me reconsider.

Wait, actually maybe the center is on the far side. Let me reconsider.

Hmm, let me reconsider. The center of $\omega_A$ is on ray from $O$ through $A$? Or on segment $OA$?

The circle is tangent to both $AB$ and $AC$, so its center is on the angle bisector of angle $A$, which is the ray from $A$ through $O$ (and beyond). 

The center is at distance $d$ from $A$ along this ray, toward $O$. So center is at $A + d \cdot (\text{unit vector toward } O)$.

Position of $A$: distance $18$ from $O$. Center: distance $18 - d$ from $O$ (assuming $d < 18$).

For internal tangency with $\omega$ (radius 18): the small circle is inside $\omega$, tangent internally. Distance between centers $= 18 - r_A$.

Distance between center of $\omega_A$ and $O$ is $18 - d$.

So $18 - d = 18 - r_A$, giving $d = r_A$. But $r_A = d \sin 30° = d/2$. So $d = d/2$, impossible.

I think I have the tangency direction wrong. Let me reconsider.

Oh wait. Maybe the circle is tangent to the extensions or the circle $\omega_A$ extends past $O$?

Actually, let me reconsider. Perhaps $\omega_A$ is tangent to $\omega$ but the tangency point is on the opposite side. Let me reconsider whether the center could be beyond $O$.

Hmm, if $d > 18$, center is beyond $O$ from $A$. Then distance from $O$ is $d - 18$. Internal tangency: $d - 18 = 18 - r_A = 18 - d/2$. So $d - 18 = 18 - d/2 \Rightarrow d + d/2 = 36 \Rightarrow 3d/2 = 36 \Rightarrow d = 24$. Then $r_A = 12$.

Let me check: center at distance $24$ from $A$, so distance $24 - 18 = 6$ from $O$ (on the far side from $A$). Radius $12$. Distance from center to $O$ is $6 = 18 - 12 = 6$. Yes! Internally tangent. Good.

But wait, is the center beyond $O$? $d = 24 > 18$, so yes the center is on the opposite side of $O$ from $A$. Hmm, but then the circle would be tangent to lines $AB$ and $AC$ extended, not the segments themselves.

Hmm wait, let me reconsider. Let me recompute the distance from the center to line $AB$.

Let me set up coordinates properly. $O$ at origin. $A = (0, 18)$. The triangle is equilateral. $B$ and $C$ at angles... $A$ at top (90°), $B$ at 210°, $C$ at 330°.

$B = (18\cos 210°, 18 \sin 210°) = (18 \cdot (-\sqrt3/2), 18 \cdot (-1/2)) = (-9\sqrt3, -9)$.
$C = (9\sqrt3, -9)$.

Side $AB$ from $A = (0,18)$ to $B = (-9\sqrt3, -9)$.

The angle bisector from $A$ points straight down (toward $O$ and beyond), i.e., in direction $(0, -1)$.

Center of $\omega_A$ at $A + d(0,-1) = (0, 18 - d)$.

Distance from this center to line $AB$: 

Line $AB$: passes through $(0, 18)$ and $(-9\sqrt3, -9)$. Direction: $(-9\sqrt3, -27)$, or simplify $(-\sqrt3, -3)$, or $(\sqrt3, 3)$.

Normal to $AB$: $(3, -\sqrt3)$ (perpendicular to $(\sqrt3, 3)$ since dot product $3\sqrt3 - 3\sqrt3 = 0$). Let me normalize: $|(3, -\sqrt3)| = \sqrt{9 + 3} = \sqrt{12} = 2\sqrt3$.

Line $AB$ equation: $3(x - 0) - \sqrt3(y - 18) = 0 \Rightarrow 3x - \sqrt3 y + 18\sqrt3 = 0$.

Distance from $(0, 18-d)$ to this line: $\frac{|3\cdot 0 - \sqrt3(18 - d) + 18\sqrt3|}{2\sqrt3} = \frac{|-\sqrt3 \cdot 18 + \sqrt3 d + 18\sqrt3|}{2\sqrt3} = \frac{|\sqrt3 d|}{2\sqrt3} = \frac{d}{2}$.

Good, so $r_A = d/2$ as before.

So with center at $(0, 18 - d)$ and radius $d/2$.

For internal tangency to $\omega$ (center $O$, radius 18): The small circle is inside, tangent internally. Distance between centers $= 18 - r_A$.

Distance between $(0, 18-d)$ and $(0,0)$ is $|18 - d|$.

Case 1: $d < 18$. $|18 - d| = 18 - d$. Set $18 - d = 18 - d/2 \Rightarrow d = d/2$, impossible.

Case 2: $d > 18$. $|18-d| = d - 18$. Set $d - 18 = 18 - d/2 \Rightarrow 3d/2 = 36 \Rightarrow d = 24$, $r_A = 12$.

So $\omega_A$ has center $(0, 18 - 24) = (0, -6)$ and radius $12$.

Hmm, so the center is at $(0, -6)$, which is below $O$. And radius 12. This circle is tangent to lines $AB$ and $AC$ (extended beyond the triangle). Let me verify it's tangent to the actual sides (segments).

Actually, the problem says "tangent to sides $\overline{AB}$ and $\overline{AC}$". Let me check if the tangent points are on the segments.

The tangent point on line $AB$: foot of perpendicular from center $(0, -6)$ to line $AB$.

Line $AB$: $3x - \sqrt3 y + 18\sqrt3 = 0$. 

Foot of perpendicular from $(0, -6)$:
The foot is $(0, -6) - \frac{3\cdot 0 - \sqrt3 \cdot (-6) + 18\sqrt3}{12}(3, -\sqrt3)$.

Wait let me use formula. For line $ax + by + c = 0$, foot of perpendicular from $(x_0, y_0)$ is $(x_0, y_0) - \frac{ax_0 + by_0 + c}{a^2 + b^2}(a, b)$.

Here $a = 3, b = -\sqrt3, c = 18\sqrt3$. $(x_0, y_0) = (0, -6)$.

$ax_0 + by_0 + c = 0 - \sqrt3 \cdot (-6) + 18\sqrt3 = 6\sqrt3 + 18\sqrt3 = 24\sqrt3$.

$a^2 + b^2 = 9 + 3 = 12$.

Foot: $(0, -6) - \frac{24\sqrt3}{12}(3, -\sqrt3) = (0, -6) - 2\sqrt3(3, -\sqrt3) = (0, -6) - (6\sqrt3, -2\cdot 3) = (0 - 6\sqrt3, -6 + 6) = (-6\sqrt3, 0)$.

Is $(-6\sqrt3, 0)$ on segment $AB$? $A = (0, 18)$, $B = (-9\sqrt3, -9)$. The point $(-6\sqrt3, 0)$: parametrize $A + t(B - A) = (0, 18) + t(-9\sqrt3, -27)$. For $x$: $-9\sqrt3 t = -6\sqrt3 \Rightarrow t = 2/3$. Then $y = 18 - 27 \cdot 2/3 = 18 - 18 = 0$. Yes! $t = 2/3 \in [0,1]$. So the tangent point is on segment $AB$. 

So $\omega_A$ is centered at $(0, -6)$ with radius $12$.

Hmm wait, but this seems large. Let me double check by considering the problem again. The circle is tangent to $AB$, $AC$, and internally tangent to $\omega$. With center $(0,-6)$ radius $12$: it passes through $(0, -6 + 12) = (0, 6)$ and $(0, -6 - 12) = (0, -18)$. The point $(0, -18)$ is the bottom of $\omega$, which is the midpoint of arc $BC$. Makes sense by symmetry.

OK so now let's find the three circles.

$\omega_A$: center $(0, -6)$, radius $12$.

$\omega_B$: by symmetry, centered on ray from $B$ through $O$, at distance $24$ from $B$. $B = (-9\sqrt3, -9)$, direction from $B$ to $O$ is $(9\sqrt3, 9)/|...| = (\sqrt3, 1)/2$. So center of $\omega_B$ = $B + 24 \cdot (\sqrt3, 1)/2 = (-9\sqrt3, -9) + 12(\sqrt3, 1) = (-9\sqrt3 + 12\sqrt3, -9 + 12) = (3\sqrt3, 3)$. Radius $12$.

Wait let me double-check. The center of $\omega_B$ is at distance $24$ from $B$ toward $O$. $B$ is at distance $18$ from $O$. So center is at distance $24 - 18 = 6$ from $O$ on the far side. Direction from $O$ to $B$ is $B/18 = (-9\sqrt3, -9)/18 = (-\sqrt3/2, -1/2)$. Far side means opposite: $(\sqrt3/2, 1/2)$. Center = $O + 6(\sqrt3/2, 1/2) = (3\sqrt3, 3)$. Yes matches. Radius $12$.

$\omega_C$: center at $O + 6 \cdot (\text{opposite of } C/18)$. $C = (9\sqrt3, -9)$, $C/18 = (\sqrt3/2, -1/2)$, opposite $= (-\sqrt3/2, 1/2)$. Center $= 6(-\sqrt3/2, 1/2) = (-3\sqrt3, 3)$. Radius $12$.

So:
$\omega_A$: center $(0, -6)$, radius $12$.
$\omega_B$: center $(3\sqrt3, 3)$, radius $12$.
$\omega_C$: center $(-3\sqrt3, 3)$, radius $12$.

Now find intersections.

$\omega_A \cap \omega_B$: two points.
$\omega_A \cap \omega_C$: two points.
$\omega_B \cap \omega_C$: two points.

Total 6 points.

Let me find $\omega_A \cap \omega_C$.

$\omega_A$: $x^2 + (y+6)^2 = 144$.
$\omega_C$: $(x + 3\sqrt3)^2 + (y - 3)^2 = 144$.

Expand $\omega_A$: $x^2 + y^2 + 12y + 36 = 144 \Rightarrow x^2 + y^2 + 12y = 108$.
Expand $\omega_C$: $x^2 + 6\sqrt3 x + 27 + y^2 - 6y + 9 = 144 \Rightarrow x^2 + y^2 + 6\sqrt3 x - 6y = 108$.

Subtract: $(12y) - (6\sqrt3 x - 6y) = 0 \Rightarrow 12y - 6\sqrt3 x + 6y = 0 \Rightarrow 18y - 6\sqrt3 x = 0 \Rightarrow 3y = \sqrt3 x \Rightarrow x = \sqrt3 y$.

Hmm wait: $18y = 6\sqrt3 x \Rightarrow 3y = \sqrt3 x \Rightarrow x = 3y/\sqrt3 = \sqrt3 y$. Yes $x = \sqrt3 y$.

Substitute into $\omega_A$: $(\sqrt3 y)^2 + (y+6)^2 = 144 \Rightarrow 3y^2 + y^2 + 12y + 36 = 144 \Rightarrow 4y^2 + 12y - 108 = 0 \Rightarrow y^2 + 3y - 27 = 0$.

$y = \frac{-3 \pm \sqrt{9 + 108}}{2} = \frac{-3 \pm \sqrt{117}}{2}$.

$\sqrt{117} = \sqrt{9 \cdot 13} = 3\sqrt{13}$.

$y = \frac{-3 \pm 3\sqrt{13}}{2}$.

Corresponding $x = \sqrt3 y = \frac{-3\sqrt3 \pm 3\sqrt{39}}{2}$.

The two intersection points of $\omega_A$ and $\omega_C$:
$P_1 = \left(\frac{-3\sqrt3 + 3\sqrt{39}}{2}, \frac{-3 + 3\sqrt{13}}{2}\right)$
$P_2 = \left(\frac{-3\sqrt3 - 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2}\right)$

Which is closer to vertex $A = (0, 18)$? 

$P_1$: $y = \frac{-3 + 3\sqrt{13}}{2}$. $\sqrt{13} \approx 3.606$, so $y \approx \frac{-3 + 10.82}{2} \approx \frac{7.82}{2} \approx 3.91$. $x \approx \frac{-5.196 + 10.82}{2} \approx \frac{5.62}{2} \approx 2.81$. So $P_1 \approx (2.81, 3.91)$.

Distance to $A = (0, 18)$: $\sqrt{2.81^2 + (18 - 3.91)^2} \approx \sqrt{7.9 + 199.5} \approx \sqrt{207} \approx 14.4$.

$P_2$: $y \approx \frac{-3 - 10.82}{2} \approx -6.91$. $x \approx \frac{-5.196 - 10.82}{2} \approx -8$. So $P_2 \approx (-8, -6.91)$. This is far from $A$.

Hmm, but wait. The intersection points of $\omega_A$ and $\omega_C$ that are closest to a vertex. The problem says "The three intersection points closest to the vertices of $\triangle ABC$". 

Let me reconsider. Each pair of circles meets in two points. We need to figure out which intersection points are "closest to the vertices".

Let me reconsider the configuration. $\omega_A$ is near $A$ (well, its tangent points to $AB, AC$ are on the sides, and it's tangent to $\omega$ at the bottom). Actually $\omega_A$ is a big circle (radius 12) centered at $(0, -6)$.

Hmm, let me reconsider. All three circles have radius 12. Their centers form an equilateral triangle centered at $O$ with... distance from $O$ to each center is $6$. So centers are at distance $6$ from $O$, forming equilateral triangle of "radius" $6$.

Centers: $\omega_A$ at $(0, -6)$, $\omega_B$ at $(3\sqrt3, 3)$, $\omega_C$ at $(-3\sqrt3, 3)$.

Let me verify these form equilateral triangle: distance between $\omega_B$ and $\omega_C$ centers: $|3\sqrt3 - (-3\sqrt3)| = 6\sqrt3$. Distance $\omega_A$ to $\omega_B$: $\sqrt{(3\sqrt3)^2 + (3-(-6))^2} = \sqrt{27 + 81} = \sqrt{108} = 6\sqrt3$. Yes, equilateral with side $6\sqrt3$.

Now, two circles of radius $12$ whose centers are $6\sqrt3 \approx 10.39$ apart. Since $6\sqrt3 < 24 = 2 \times 12$, they intersect in two points.

The intersection points of $\omega_A$ and $\omega_C$: found $P_1 \approx (2.81, 3.91)$ and $P_2 \approx (-8, -6.91)$.

Let me reconsider which points form the two triangles.

Actually, let me just find all 6 intersection points and then figure out the triangles.

By symmetry, the 6 points should have nice structure.

Let me reconsider. $\omega_A \cap \omega_C$ gave $P_1 \approx (2.81, 3.91)$ and $P_2 \approx (-8, -6.91)$.

Let me find $\omega_A \cap \omega_B$.

$\omega_A$: $x^2 + y^2 + 12y = 108$.
$\omega_B$: center $(3\sqrt3, 3)$, radius 12: $(x - 3\sqrt3)^2 + (y-3)^2 = 144 \Rightarrow x^2 - 6\sqrt3 x + 27 + y^2 - 6y + 9 = 144 \Rightarrow x^2 + y^2 - 6\sqrt3 x - 6y = 108$.

Subtract: $12y - (-6\sqrt3 x - 6y) = 0 \Rightarrow 12y + 6\sqrt3 x + 6y = 0 \Rightarrow 18y + 6\sqrt3 x = 0 \Rightarrow 3y = -\sqrt3 x \Rightarrow x = -\sqrt3 y$.

Substitute into $\omega_A$: $3y^2 + (y+6)^2 = 144 \Rightarrow 4y^2 + 12y + 36 = 144 \Rightarrow 4y^2 + 12y - 108 = 0 \Rightarrow y^2 + 3y - 27 = 0$. Same equation!

$y = \frac{-3 \pm 3\sqrt{13}}{2}$, $x = -\sqrt3 y = \frac{3\sqrt3 \mp 3\sqrt{39}}{2}$.

$P_3 = \left(\frac{3\sqrt3 - 3\sqrt{39}}{2}, \frac{-3 + 3\sqrt{13}}{2}\right) \approx \left(\frac{5.196 - 10.82}{2}, 3.91\right) \approx (-2.81, 3.91)$.
$P_4 = \left(\frac{3\sqrt3 + 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2}\right) \approx (8, -6.91)$.

Now $\omega_B \cap \omega_C$:

$\omega_B$: $x^2 + y^2 - 6\sqrt3 x - 6y = 108$.
$\omega_C$: $x^2 + y^2 + 6\sqrt3 x - 6y = 108$.

Subtract: $-6\sqrt3 x - 6\sqrt3 x = 0 \Rightarrow -12\sqrt3 x = 0 \Rightarrow x = 0$.

Substitute $x = 0$ into $\omega_B$: $y^2 - 6y = 108 \Rightarrow y^2 - 6y - 108 = 0 \Rightarrow y = \frac{6 \pm \sqrt{36 + 432}}{2} = \frac{6 \pm \sqrt{468}}{2}$.

$\sqrt{468} = \sqrt{4 \cdot 117} = 2\sqrt{117} = 2 \cdot 3\sqrt{13} = 6\sqrt{13}$.

$y = \frac{6 \pm 6\sqrt{13}}{2} = 3 \pm 3\sqrt{13}$.

$P_5 = (0, 3 + 3\sqrt{13}) \approx (0, 3 + 10.82) = (0, 13.82)$.
$P_6 = (0, 3 - 3\sqrt{13}) \approx (0, 3 - 10.82) = (0, -7.82)$.

So the 6 points:
$P_1 \approx (2.81, 3.91)$ [$\omega_A \cap \omega_C$, near A]
$P_2 \approx (-8, -6.91)$ [$\omega_A \cap \omega_C$]
$P_3 \approx (-2.81, 3.91)$ [$\omega_A \cap \omega_B$, near A]
$P_4 \approx (8, -6.91)$ [$\omega_A \cap \omega_B$]
$P_5 \approx (0, 13.82)$ [$\omega_B \cap \omega_C$, near A]
$P_6 \approx (0, -7.82)$ [$\omega_B \cap \omega_C$]

Now, the three intersection points closest to the vertices. 

Vertex $A = (0, 18)$. Closest intersection points: $P_5 = (0, 13.82)$ (distance $\approx 4.18$), $P_1 = (2.81, 3.91)$ (distance $\approx 14.4$), $P_3 = (-2.81, 3.91)$ (distance $\approx 14.4$). 

Hmm, so the three closest to vertices... Let me think about which points are "closest to the vertices".

Actually, I think the problem means: for each vertex, the intersection point closest to it. But each intersection point is shared... Let me reconsider.

Actually, let me reconsider. The three intersection points closest to the vertices form a large equilateral triangle, and the other three form a smaller one.

Let me look at the points:
$P_5 = (0, 13.82)$: near vertex $A$ (top).
$P_1 \approx (2.81, 3.91)$ and $P_3 \approx (-2.81, 3.91)$: these are at height $3.91$, forming a horizontal pair.

Hmm, but $P_1, P_3, P_5$ — do they form an equilateral triangle? $P_5$ at top, $P_1, P_3$ at bottom symmetric. $P_1 P_3$ distance $= 5.62$. $P_5$ to $P_1$: $\sqrt{2.81^2 + (13.82 - 3.91)^2} = \sqrt{7.9 + 98.2} = \sqrt{106} \approx 10.3$. Not equilateral.

Let me reconsider. Maybe the "large" triangle is $P_1, P_3, P_6$ or something.

Let me reconsider the problem. Let me re-examine.

Actually, I wonder if I have the wrong circles. Let me reconsider.

Hmm, wait. Let me reconsider the problem. Actually, I bet the issue is which intersection points. Let me reconsider.

The three circles $\omega_A, \omega_B, \omega_C$. Their pairwise intersections give 6 points. Let me list them again:
- $\omega_A \cap \omega_C$: $P_1 \approx (2.81, 3.91)$, $P_2 \approx (-8, -6.91)$.
- $\omega_A \cap \omega_B$: $P_3 \approx (-2.81, 3.91)$, $P_4 \approx (8, -6.91)$.
- $\omega_B \cap \omega_C$: $P_5 \approx (0, 13.82)$, $P_6 \approx (0, -7.82)$.

Now, the three closest to vertices. Vertex $A$ is at top. The points closest to $A$... $P_5$ is directly below $A$. But $P_5$ is the intersection of $\omega_B$ and $\omega_C$, not circles related to $A$.

Hmm, let me reconsider. Actually, maybe I should reconsider which points are "closest to vertices".

Let me compute distances from each point to nearest vertex.

Vertices: $A = (0, 18)$, $B = (-9\sqrt3, -9) \approx (-15.59, -9)$, $C = (9\sqrt3, -9) \approx (15.59, -9)$.

$P_1 \approx (2.81, 3.91)$: dist to $A$: $\sqrt{2.81^2 + 14.09^2} \approx \sqrt{7.9 + 198.5} \approx 14.3$. dist to $C$: $\sqrt{(15.59-2.81)^2 + (9+3.91)^2} = \sqrt{12.78^2 + 12.91^2} \approx \sqrt{163.3 + 166.7} \approx \sqrt{330} \approx 18.2$. So closest to $A$, distance $\approx 14.3$.

$P_3 \approx (-2.81, 3.91)$: closest to $A$, distance $\approx 14.3$.

$P_5 \approx (0, 13.82)$: dist to $A$: $18 - 13.82 = 4.18$. Closest to $A$.

So the three points closest to vertex $A$ are $P_5, P_1, P_3$? But those don't form equilateral triangle as I noted.

Wait, I think I need to reconsider. "The three intersection points closest to the vertices of $\triangle ABC$" - maybe it means the three intersection points that are closest to the vertices collectively, i.e., we pick the 3 points that are nearest to the 3 vertices (one near each vertex).

By symmetry, near vertex $A$ (top), the closest intersection point is $P_5 = (0, 13.82)$. Near vertex $B$ (bottom left), by symmetry, the closest is the intersection of $\omega_A$ and $\omega_C$... wait let me think.

Hmm, let me reconsider. Let me reconsider the symmetry. The whole configuration has 3-fold rotational symmetry (120° rotations). 

$P_5 = (0, 13.82)$ is near $A$. Rotating $P_5$ by 120° and 240° gives points near $B$ and $C$.

Rotation by 120° (clockwise, i.e., $-120°$): maps $A \to C \to B \to A$ or $A \to B \to C$. Let me just compute.

Rotation by $120°$: $(x,y) \to (x \cos 120° - y \sin 120°, x \sin 120° + y \cos 120°) = (-x/2 - y\sqrt3/2, x\sqrt3/2 - y/2)$.

$P_5 = (0, 13.82) \to (0 - 13.82 \cdot \sqrt3/2, 0 - 13.82/2) = (-11.97, -6.91)$.

Hmm, that's near $B = (-15.59, -9)$. Distance $\sqrt{(-15.59+11.97)^2 + (-9+6.91)^2} = \sqrt{13.1 + 4.37} = \sqrt{17.5} \approx 4.18$. Yes close to $B$.

So the point near $B$ is the rotation of $P_5$. Let me identify it. $(-11.97, -6.91)$. Looking at my list, $P_2 \approx (-8, -6.91)$... hmm, $x$ doesn't match ($-11.97$ vs $-8$).

Let me recompute. $P_5 = (0, 3 + 3\sqrt{13})$. $3\sqrt{13} \approx 10.817$. So $P_5 = (0, 13.817)$.

Rotation by 120° (let's say counterclockwise to map $A \to B$; need to check orientation).

Hmm, let me set up orientation. $A = (0, 18)$ at top (90°). $B = (-9\sqrt3, -9)$ at 210°. $C = (9\sqrt3, -9)$ at 330°. So going counterclockwise (increasing angle): $A (90°) \to B (210°) \to C (330°) \to A$. So counterclockwise rotation by 120° maps $A \to B \to C$.

Rotation by 120° CCW: $(x, y) \to (x\cos120° - y \sin 120°, x \sin 120° + y \cos 120°)$.
$\cos 120° = -1/2$, $\sin 120° = \sqrt3/2$.
$(x,y) \to (-x/2 - y\sqrt3/2, x\sqrt3/2 - y/2)$.

$P_5 = (0, 13.817) \to (-0 - 13.817 \cdot 0.866, 0 - 13.817/2) = (-11.97, -6.908)$.

Hmm, so the point near $B$ is $(-11.97, -6.908)$. But in my list, $P_2 = (-8, -6.91)$ and $P_4 = (8, -6.91)$. Neither has $x = -11.97$.

Let me recompute $P_2$. $P_2 = \left(\frac{-3\sqrt3 - 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2}\right)$. $\sqrt{39} \approx 6.245$. $3\sqrt{39} \approx 18.73$. $3\sqrt3 \approx 5.196$. So $x = \frac{-5.196 - 18.73}{2} = \frac{-23.93}{2} = -11.96$. Oh I miscalculated earlier! $P_2 \approx (-11.96, -6.91)$, not $(-8, -6.91)$.

Let me redo: $P_2 = \left(\frac{-3\sqrt3 - 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2}\right)$.
$x = \frac{-5.196 - 18.73}{2} = -11.96$.
$y = \frac{-3 - 10.817}{2} = \frac{-13.817}{2} = -6.908$.
So $P_2 \approx (-11.96, -6.91)$. Yes! This matches the rotation of $P_5$. 

I made an arithmetic error before ($3\sqrt{39} \approx 18.73$, and $-5.196 - 18.73 = -23.93$, divided by 2 is $-11.96$, not $-8$).

Let me redo all points carefully.

$\sqrt{13} \approx 3.6056$, $3\sqrt{13} \approx 10.817$.
$\sqrt{39} \approx 6.2450$, $3\sqrt{39} \approx 18.735$.
$\sqrt3 \approx 1.7321$, $3\sqrt3 \approx 5.196$.

$P_1 = \left(\frac{-3\sqrt3 + 3\sqrt{39}}{2}, \frac{-3 + 3\sqrt{13}}{2}\right) = \left(\frac{-5.196 + 18.735}{2}, \frac{-3 + 10.817}{2}\right) = \left(\frac{13.539}{2}, \frac{7.817}{2}\right) = (6.77, 3.908)$.

$P_2 = \left(\frac{-3\sqrt3 - 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2}\right) = \left(\frac{-23.931}{2}, \frac{-13.817}{2}\right) = (-11.966, -6.908)$.

$P_3 = \left(\frac{3\sqrt3 - 3\sqrt{39}}{2}, \frac{-3 + 3\sqrt{13}}{2}\right) = \left(\frac{5.196 - 18.735}{2}, 3.908\right) = \left(\frac{-13.539}{2}, 3.908\right) = (-6.77, 3.908)$.

$P_4 = \left(\frac{3\sqrt3 + 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2}\right) = \left(\frac{23.931}{2}, -6.908\right) = (11.966, -6.908)$.

$P_5 = (0, 3 + 3\sqrt{13}) = (0, 13.817)$.

$P_6 = (0, 3 - 3\sqrt{13}) = (0, -7.817)$.

Let me verify $P_5$ is rotation of... Let me check rotation of $P_5$ by 120° CCW gives point near $B$: $(-11.97, -6.91) = P_2$. 

Now let me find rotation of $P_5$ by 240° CCW (= 120° CW): $(x, y) \to (-x/2 + y\sqrt3/2, -x\sqrt3/2 - y/2)$.
$P_5 = (0, 13.817) \to (13.817 \cdot 0.866, -13.817/2) = (11.97, -6.908) = P_4$. 

So $P_5, P_2, P_4$ form an equilateral triangle (the images of each other under 120° rotation). These are the points closest to the vertices $A, B, C$ respectively.

$P_5 \approx (0, 13.817)$ near $A$.
$P_2 \approx (-11.966, -6.908)$ near $B$.
$P_4 \approx (11.966, -6.908)$ near $C$.

These three form the "large equilateral triangle".

Side length: $P_5 P_4 = \sqrt{(11.966)^2 + (13.817 + 6.908)^2} = \sqrt{143.2 + 429.8} = \sqrt{573} \approx 23.9$. 

Hmm wait, let me reconsider. Actually let me reconsider which is the "large" and which is the "small" triangle.

The other three points: $P_1, P_3, P_6$.
$P_1 \approx (6.77, 3.908)$, $P_3 \approx (-6.77, 3.908)$, $P_6 \approx (0, -7.817)$.

Do these form an equilateral triangle? $P_1 P_3 = 13.54$. $P_1 P_6 = \sqrt{6.77^2 + (3.908 + 7.817)^2} = \sqrt{45.8 + 137.2} = \sqrt{183} \approx 13.53$. Yes! Equilateral with side $\approx 13.54$.

So the smaller triangle is $P_1, P_3, P_6$ with side length $\approx 13.54$.

Wait, but let me double check which is larger. Large triangle $P_5, P_2, P_4$ has side $\approx 23.9$. Small triangle $P_1, P_3, P_6$ has side $\approx 13.54$. 

Hmm, but the problem says the closest-to-vertices points form the large triangle, and the other three form the small triangle. So small triangle is $P_1, P_3, P_6$ with side $\approx 13.54$.

Let me compute the exact side length of $P_1 P_3$.

$P_1 = \left(\frac{-3\sqrt3 + 3\sqrt{39}}{2}, \frac{-3 + 3\sqrt{13}}{2}\right)$, $P_3 = \left(\frac{3\sqrt3 - 3\sqrt{39}}{2}, \frac{-3 + 3\sqrt{13}}{2}\right)$.

Same $y$-coordinate. Difference in $x$: $\frac{-3\sqrt3 + 3\sqrt{39}}{2} - \frac{3\sqrt3 - 3\sqrt{39}}{2} = \frac{-6\sqrt3 + 6\sqrt{39}}{2} = -3\sqrt3 + 3\sqrt{39} = 3\sqrt{39} - 3\sqrt3$.

So $P_1 P_3 = 3\sqrt{39} - 3\sqrt3 = \sqrt{9 \cdot 39} - \sqrt{9 \cdot 3} = \sqrt{351} - \sqrt{27}$.

So side length $= \sqrt{351} - \sqrt{27}$. Thus $a = 351$, $b = 27$, $a + b = 378$.

Wait, let me double-check this is the smaller triangle and verify with $P_1 P_6$.

$P_1 = \left(\frac{-3\sqrt3 + 3\sqrt{39}}{2}, \frac{-3 + 3\sqrt{13}}{2}\right)$, $P_6 = (0, 3 - 3\sqrt{13})$.

Let me compute $P_1 P_6^2$.

$P_1 x = \frac{3\sqrt{39} - 3\sqrt3}{2}$, $P_1 y = \frac{3\sqrt{13} - 3}{2}$.
$P_6 x = 0$, $P_6 y = 3 - 3\sqrt{13}$.

$\Delta x = \frac{3\sqrt{39} - 3\sqrt3}{2}$.
$\Delta y = \frac{3\sqrt{13} - 3}{2} - (3 - 3\sqrt{13}) = \frac{3\sqrt{13} - 3}{2} - \frac{6 - 6\sqrt{13}}{2} = \frac{3\sqrt{13} - 3 - 6 + 6\sqrt{13}}{2} = \frac{9\sqrt{13} - 9}{2}$.

$\Delta x^2 = \frac{(3\sqrt{39} - 3\sqrt3)^2}{4} = \frac{9 \cdot 39 - 2 \cdot 9\sqrt{39\cdot3} + 9 \cdot 3}{4} = \frac{351 - 18\sqrt{117} + 27}{4} = \frac{378 - 18\sqrt{117}}{4}$.

$\sqrt{117} = 3\sqrt{13}$, so $18\sqrt{117} = 54\sqrt{13}$.

$\Delta x^2 = \frac{378 - 54\sqrt{13}}{4}$.

$\Delta y^2 = \frac{(9\sqrt{13} - 9)^2}{4} = \frac{81 \cdot 13 - 2 \cdot 81\sqrt{13} + 81}{4} = \frac{1053 - 162\sqrt{13} + 81}{4} = \frac{1134 - 162\sqrt{13}}{4}$.

$P_1 P_6^2 = \frac{378 - 54\sqrt{13} + 1134 - 162\sqrt{13}}{4} = \frac{1512 - 216\sqrt{13}}{4} = 378 - 54\sqrt{13}$.

Hmm, and $(3\sqrt{39} - 3\sqrt3)^2 = 378 - 54\sqrt{13}$? Let me check: $(3\sqrt{39} - 3\sqrt3)^2 = 9 \cdot 39 - 2 \cdot 9 \cdot \sqrt{39}\sqrt3 + 9 \cdot 3 = 351 - 18\sqrt{117} + 27 = 378 - 18 \cdot 3\sqrt{13} = 378 - 54\sqrt{13}$. Yes! Great, so $P_1 P_6^2 = (P_1 P_3)^2$. Consistent, equilateral triangle confirmed.

So the smaller triangle has side length $3\sqrt{39} - 3\sqrt3 = \sqrt{351} - \sqrt{27}$.

$a = 351$, $b = 27$, $a + b = 378$.

Hmm wait, let me reconsider whether the smaller triangle is indeed $P_1 P_3 P_6$ and not the other one. Let me reconsider the problem statement: "The three intersection points closest to the vertices of $\triangle ABC$ are the vertices of a large equilateral triangle in the interior of $\triangle ABC$, and the other three intersection points are the vertices of a smaller equilateral triangle."

So the three points closest to vertices form the LARGE triangle. Those are $P_5$ (near $A$), $P_2$ (near $B$), $P_4$ (near $C$). And they form the large triangle. The other three $P_1, P_3, P_6$ form the small triangle.

Let me double check that $P_5, P_2, P_4$ are indeed the closest to vertices.

$P_5 = (0, 13.817)$: closest to $A = (0, 18)$, distance $4.183$.
$P_2 = (-11.966, -6.908)$: closest to $B = (-15.588, -9)$, distance $\sqrt{(-15.588+11.966)^2 + (-9+6.908)^2} = \sqrt{(-3.622)^2 + (-2.092)^2} = \sqrt{13.12 + 4.38} = \sqrt{17.5} = 4.18$.
$P_4 = (11.966, -6.908)$: closest to $C = (15.588, -9)$, distance $4.18$.

And these are the closest intersection points to each vertex. The large triangle side: $P_5 P_4 = \sqrt{(11.966)^2 + (13.817 + 6.908)^2} = \sqrt{143.18 + 429.75} = \sqrt{572.93} = 23.94$.

Let me compute exactly: $P_5 = (0, 3 + 3\sqrt{13})$, $P_4 = \left(\frac{3\sqrt3 + 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2}\right)$.

$\Delta x = \frac{3\sqrt3 + 3\sqrt{39}}{2}$, $\Delta y = (3 + 3\sqrt{13}) - \frac{-3 - 3\sqrt{13}}{2} = \frac{6 + 6\sqrt{13} + 3 + 3\sqrt{13}}{2} = \frac{9 + 9\sqrt{13}}{2}$.

$P_5 P_4^2 = \frac{(3\sqrt3 + 3\sqrt{39})^2 + (9 + 9\sqrt{13})^2}{4}$.

$(3\sqrt3 + 3\sqrt{39})^2 = 27 + 18\sqrt{117} + 351 = 378 + 54\sqrt{13}$.
$(9 + 9\sqrt{13})^2 = 81 + 162\sqrt{13} + 117 \cdot ... $ wait $81 \cdot 13

Time is up. Stop thinking and write the final answer now.