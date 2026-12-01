Let me set up coordinates. We have an equilateral triangle $\triangle ABC$ inscribed in circle $\omega$ with radius $18$.

The circumradius of the equilateral triangle is $18$, so the side length is $18\sqrt{3}$.

Let me place the center of $\omega$ at the origin $O$.

Circle $\omega_A$ is tangent to sides $AB$ and $AC$ and internally tangent to $\omega$. So $\omega_A$ is inscribed in the "corner" at vertex $A$, tangent to the two sides meeting at $A$, and tangent to the big circle from inside.

Let me figure out the radius and center of $\omega_A$.

The center of $\omega_A$ lies on the angle bisector from $A$, which passes through the center $O$.

Let me set up coordinates. Let $A$ be at the top.

$A = (0, 18)$.
$B = (-9\sqrt{3}, -9)$.
$C = (9\sqrt{3}, -9)$.

The angle at $A$ is $60°$, so the half-angle is $30°$.

Circle $\omega_A$ has center on the ray from $A$ toward $O$ (the negative $y$-direction from $A$). Let center be at $(0, 18 - d)$ where... wait let me think.

Actually the center is along the line from $A$ to $O$. $A = (0,18)$, $O = (0,0)$. So center of $\omega_A$ is at $(0, 18 - t)$ for some $t > 0$, i.e., below $A$.

The distance from center of $\omega_A$ to line $AB$ equals the radius $r_A$.

The distance from $A$ to the center of $\omega_A$ is $t$ (since $A = (0,18)$ and center is $(0, 18-t)$).

The relationship: the center is at distance $t$ from $A$ along the bisector. The radius $r_A = t \sin(30°) = t/2$.

Wait, let me reconsider. The distance from a point on the angle bisector to each side is (distance from vertex) $\times \sin(\text{half angle})$.

Half angle is $30°$, $\sin 30° = 1/2$. So $r_A = t \cdot \frac{1}{2}$.

Now, $\omega_A$ is internally tangent to $\omega$. The center of $\omega_A$ is at distance $18 - r_A$ from $O$ (since internally tangent, the distance between centers equals difference of radii).

Distance from $O = (0,0)$ to center $(0, 18-t)$ is $|18 - t|$.

Since $t < 18$ presumably, this is $18 - t$.

So $18 - t = 18 - r_A = 18 - t/2$.

Wait that gives $-t = -t/2$, so $t = 0$. That's wrong.

Let me reconsider. Hmm, $18 - t = 18 - t/2$ gives $t = t/2$, contradiction. Let me recheck.

Oh I see, I need to be careful. Let me redo.

Distance from $O$ to center of $\omega_A$ = $18 - r_A$ (internal tangency).

Center of $\omega_A$ is at $(0, 18 - t)$. Distance to $O$ is $18 - t$ (assuming $t < 18$).

$r_A = t/2$.

So $18 - t = 18 - t/2 \Rightarrow t = t/2$. Contradiction.

Hmm, that means my setup is off. Let me reconsider.

Oh wait, maybe the center is between $A$ and $O$, so it's at $(0, 18-t)$, and the distance to $O$ is $18 - t$. But for internal tangency, we need the small circle inside the big circle, tangent. Distance between centers $= R - r_A = 18 - r_A$.

$18 - t = 18 - t/2$? That's wrong.

Let me recompute $r_A$. Actually, wait. Let me reconsider the geometry.

Hmm, let me reconsider. Let's use the tangent condition more carefully.

The incircle-like circle in corner $A$. Its center is along $AO$ extended... Actually the center is on segment $AO$ (the bisector from $A$ goes through $O$).

Let center be at distance $x$ from $A$. Then $r_A = x \sin 30° = x/2$.

The center is at distance $18 - x$ from $O$ (since $AO = 18$, and center is between $A$ and $O$ at distance $x$ from $A$).

For internal tangency: distance between centers $= 18 - r_A$.
$18 - x = 18 - x/2$.
$-x = -x/2$. Still contradiction.

Something is wrong. Let me reconsider whether the center is between $A$ and $O$.

Hmm, if the circle is tangent to both $AB$ and $AC$ and internally tangent to $\omega$, and it's near vertex $A$... Let me reconsider.

Actually wait. Let me reconsider. The issue: as the circle grows, at some point it becomes tangent to $\omega$. Let me parametrize differently.

Let the center be at distance $s$ from $O$ along ray $OA$ (from $O$ toward $A$). So center $= (0, s)$ where $0 \le s \le 18$. Then distance from $A$ is $18 - s$.

$r_A = (18 - s) \sin 30° = (18-s)/2$.

Internal tangency: distance from $O$ to center is $s$, and this should equal $18 - r_A$.
$s = 18 - r_A = 18 - (18-s)/2 = 18 - 9 + s/2 = 9 + s/2$.
$s - s/2 = 9 \Rightarrow s/2 = 9 \Rightarrow s = 18$.

That gives $s = 18$, center at $A$. That's wrong too.

Hmm, I think I'm confusing myself. Let me reconsider.

Oh! I bet the issue is the direction. Let me reconsider. The circle tangent to segments $AB$ and $AC$ near vertex $A$... but actually maybe it's on the opposite side.

Wait, let me reconsider. Let me recompute. A circle tangent to lines $AB$ and $AC$ has center on the bisector line of angle $A$. The bisector from $A$ goes into the triangle toward $O$ and beyond.

If the center is between $A$ and $O$, at distance $x$ from $A$ (so distance $18 - x$ from $O$), radius $r = x/2$.

For the circle to be internally tangent to $\omega$: the farthest point of $\omega_A$ from $O$ in the direction away from $O$... hmm.

Actually, internal tangency means $\omega_A$ is inside $\omega$ and touches it. The point of tangency is on line $OA$ extended, on the far side.

Center of $\omega_A$ at $(0, 18 - x)$ (if $x$ from $A$ toward $O$, center is at height $18 - x$). For this to be tangent to $\omega$ internally, the top of $\omega_A$ (at height $18 - x + r$) should be at... no wait.

Hmm, let me think again. The center of $\omega_A$ is at $(0, 18-x)$. The circle $\omega_A$ has radius $r = x/2$. 

The point of $\omega_A$ closest to $A$ is at height $18 - x - r = 18 - x - x/2 = 18 - 3x/2$. For the circle to be near $A$ and tangent to sides, we need this to be... well it should stay below $A$, fine.

The point of $\omega_A$ farthest from $A$ (toward $O$) is at height $18 - x + r = 18 - x + x/2 = 18 - x/2$.

For internal tangency with $\omega$: The circle $\omega_A$ touches $\omega$ where? The center of $\omega_A$ is on the $y$-axis. $\omega$ is centered at origin with radius 18. The line through both centers is the $y$-axis. They're tangent where the $y$-axis meets $\omega$, at $(0, 18)$ or $(0, -18)$.

$(0, 18) = A$. For $\omega_A$ to be tangent to $\omega$ at $(0,18) = A$... but that's vertex $A$, and the circle is tangent to sides there. That doesn't work.

For tangency at $(0, -18)$: the bottom of $\omega_A$ would need to be at $(0,-18)$, i.e., $18 - x/2 = -18$?? No.

Hmm, I'm clearly making an error. Let me reconsider.

Oh, I see. The center of $\omega_A$ is at $(0, 18 - x)$ where this is between $A=(0,18)$ and $O = (0,0)$, so $18 - x \in [0, 18]$, meaning $x \in [0, 18]$.

The circle $\omega_A$ is tangent to $\omega$ internally. The tangency point is along the line connecting the centers $O$ and center$_A$, on the same side.

Center$_A = (0, 18-x)$. If $18 - x > 0$, center is above $O$. The tangency point is in the direction from $O$ to center$_A$, extended to $\omega$. That's the top, $(0, 18)$.

Distance from $O$ to center$_A$ is $18 - x$. For internal tangency, distance $= R - r = 18 - r$. So $18 - x = 18 - r$, giving $x = r$. But $r = x/2$, so $x = x/2$, contradiction again.

I keep getting contradictions. Let me reconsider the whole thing.

Oh! I think I mislabeled. Let me reconsider: maybe the circle is tangent to the sides but on the far side, i.e., the center is beyond $O$ from $A$.

Hmm, wait. Let me reconsider the problem. "Circle $\omega_A$ is tangent to sides $\overline{AB}$ and $\overline{AC}$ and is internally tangent to $\omega$."

Let me reconsider. Maybe I should think about which circle this is. A circle tangent to lines $AB$ and $AC$ (the full lines) is centered on the bisector. There are two bisector directions (the internal bisector from $A$, and... well the internal bisector ray from $A$ goes into the triangle).

Actually, the internal angle bisector from $A$ points toward the interior, toward $O$ and beyond to the midpoint of arc $BC$.

Let me reconsider. The center is on ray from $A$ through $O$. Let's say center is at $A + u \cdot \hat{u}$ where $\hat u$ is unit vector from $A$ to $O$, and $u > 0$ is distance from $A$.

$\hat u = (O - A)/|O - A| = (0, -18)/18 = (0, -1)$.

Center $= (0, 18) + u(0,-1) = (0, 18 - u)$.

Distance from $A$ to center is $u$. Radius $r = u \sin(30°) = u/2$.

Now, internal tangency with $\omega$ (radius 18, center $O$): distance between centers $= 18 - r$.

Distance between centers: center$_A = (0, 18-u)$, $O = (0,0)$. Distance $= |18 - u|$.

Case 1: $u < 18$. Distance $= 18 - u$. Equation: $18 - u = 18 - u/2 \Rightarrow u = u/2$. No solution.

Case 2: $u > 18$. Distance $= u - 18$. Equation: $u - 18 = 18 - u/2 \Rightarrow u + u/2 = 36 \Rightarrow 3u/2 = 36 \Rightarrow u = 24$. Then $r = 12$. Center at $(0, 18 - 24) = (0, -6)$.

Let me verify: center $(0,-6)$, radius $12$. Distance to $O$ is $6$. $18 - 12 = 6$. ✓. Internally tangent. 

Distance from center to line $AB$: Line $AB$ from $A = (0,18)$ to $B = (-9\sqrt 3, -9)$. Let me compute. Direction $B - A = (-9\sqrt 3, -27)$. Normal direction: $(27, -9\sqrt 3)$ or simplify $(3, -\sqrt 3)$. Line through $A=(0,18)$: $3(x - 0) - \sqrt 3 (y - 18) = 0 \Rightarrow 3x - \sqrt 3 y + 18\sqrt 3 = 0$.

Distance from $(0, -6)$: $|3\cdot 0 - \sqrt 3 \cdot (-6) + 18 \sqrt 3| / \sqrt{9 + 3} = |6\sqrt 3 + 18 \sqrt 3|/\sqrt{12} = 24\sqrt 3 / (2\sqrt 3) = 12$. ✓ 

So the radius of $\omega_A$ is $12$ and center is at $(0, -6)$.

Wait, but that seems large. Let me double check the tangency to the sides is to the actual segments $\overline{AB}$, $\overline{AC}$, not just the lines.

The tangent point on line $AB$: foot of perpendicular from center $(0,-6)$. Let me find it. Line $AB$: $3x - \sqrt 3 y + 18\sqrt 3 = 0$. Foot of perpendicular from $(0,-6)$:

Actually, let me just verify the tangent point is on segment $AB$.

The tangent point is where the perpendicular from center meets line $AB$. 

Parametrize line $AB$: $A + t(B - A) = (0, 18) + t(-9\sqrt 3, -27) = (-9\sqrt 3 t, 18 - 27 t)$, $t \in [0,1]$.

Vector from this point to center $(0, -6)$: $(9\sqrt 3 t, 18 - 27t + 6) = (9\sqrt 3 t, 24 - 27 t)$.

This should be perpendicular to direction $(-9\sqrt 3, -27)$:
$(9\sqrt 3 t)(-9\sqrt 3) + (24 - 27 t)(-27) = 0$
$-243 t - 648 + 729 t = 0$
$486 t = 648$
$t = 648/486 = 4/3$.

$t = 4/3 > 1$, so the tangent point is NOT on segment $AB$; it's beyond $B$. Hmm.

That's a problem. The circle tangent to lines $AB$ and $AC$ internally tangent to $\omega$ has tangent points outside the segments. So maybe the problem means the circle tangent to the segments, which would be a smaller circle.

Wait, let me reconsider. Let me recompute for the smaller circle (Case 1 gave no solution, but let me reconsider).

Hmm, actually maybe I have the configuration wrong. Let me reconsider.

Actually, wait. Let me reconsider the problem. Perhaps the circle $\omega_A$ is small, sitting in the corner near $A$, tangent to segments $AB$, $AC$, and tangent to $\omega$. But a small circle near $A$ tangent to both sides... as it grows it will eventually be tangent to $\omega$.

Let me reconsider. A circle tangent to segments $AB$ and $AC$ near vertex $A$ has center on segment $AO$ (between $A$ and $O$). As it grows, radius increases. When is it tangent to $\omega$?

Center at $(0, 18 - u)$, radius $u/2$, with $u \in [0, 18]$ (center between $A$ and $O$).

For internal tangency, we need the circle to touch $\omega$. The circle $\omega_A$ is inside $\omega$ as long as it doesn't cross. The closest $\omega_A$ gets to the boundary $\omega$ in the direction of $A$... 

Actually, the point of $\omega_A$ nearest to $A$ is $(0, 18 - u - u/2) = (0, 18 - 3u/2)$. As $u$ increases, this point moves down from $A$.

The circle $\omega_A$ will be internally tangent to $\omega$ when... hmm, when the distance between centers equals $18 - r$. We found this requires $u = 24 > 18$, which puts the center below $O$. So for $u \in [0, 18]$, the circle $\omega_A$ never reaches tangency with $\omega$; it stays strictly inside.

So actually the circle tangent to lines $AB, AC$ and internally tangent to $\omega$ is the large one with center $(0,-6)$, radius $12$. But its tangent points to the lines are outside the segments.

Hmm wait, but the problem says "tangent to sides $\overline{AB}$ and $\overline{AC}$". Maybe it does mean the lines, and the answer is the large circle. But then the tangent points are outside segments, which is weird phrasing.

Let me reconsider. Actually, maybe I have the triangle orientation such that the circle is on the wrong side. Let me reconsider.

Hold on. Let me reconsider. Actually, I wonder if the problem intends the circle to be tangent to the two sides and to the arc $BC$ (the arc not containing $A$). Let me reconsider.

The large circle $\omega_A$ with center $(0, -6)$ and radius $12$: it's tangent to $\omega$ at $(0, -18)$, which is the midpoint of arc $BC$ not containing $A$. And it's tangent to lines $AB$, $AC$ extended. This circle passes near $B$ and $C$.

Hmm, let me reconsider whether the tangent points being outside the segment is actually fine for the problem. The problem says "tangent to sides $\overline{AB}$ and $\overline{AC}$". In many competition problems, "side" can loosely mean the line containing the side. But the tangent point being outside the segment is a concern.

Wait, let me recompute the tangent point. I got $t = 4/3$. Let me double-check.

Line $AB$: from $A = (0,18)$ to $B = (-9\sqrt 3, -9)$.
Direction: $B - A = (-9\sqrt 3, -9 - 18) = (-9\sqrt 3, -27)$.

Center of $\omega_A$: $(0, -6)$.

Foot of perpendicular from $(0,-6)$ to line $AB$.

Let me use the formula. Point $P = A = (0, 18)$. Direction $\vec d = (-9\sqrt 3, -27)$, $|\vec d|^2 = 243 + 729 = 972$.

$\vec{AP_0}$ where $P_0$ = center $= (0, -6)$. $\vec{AP_0} = (0 - 0, -6 - 18) = (0, -24)$.

$t = \vec{AP_0} \cdot \vec d / |\vec d|^2 = (0 \cdot -9\sqrt 3 + (-24)(-27))/972 = (648)/972 = 2/3$.

Oh I made an arithmetic error before. $t = 2/3$, which is in $[0,1]$! Good.

Let me recompute. $\vec{AP_0} \cdot \vec d = (0)(-9\sqrt3) + (-24)(-27) = 648$. $|\vec d|^2 = (-9\sqrt3)^2 + (-27)^2 = 243 + 729 = 972$. $t = 648/972 = 0.6667 = 2/3$. 

So tangent point is at $A + (2/3)(B - A) = (0, 18) + (2/3)(-9\sqrt 3, -27) = (-6\sqrt 3, 18 - 18) = (-6\sqrt 3, 0)$.

That's on segment $AB$ (since $t = 2/3 \in [0,1]$). 

Let me verify distance from center $(0,-6)$ to $(-6\sqrt 3, 0)$: $\sqrt{(6\sqrt 3)^2 + 6^2} = \sqrt{108 + 36} = \sqrt{144} = 12$. ✓ Great, radius 12.

So the circle $\omega_A$ has center $(0, -6)$ and radius $12$. It's tangent to segments $AB$ and $AC$ (at points $(-6\sqrt 3, 0)$ and $(6\sqrt 3, 0)$) and internally tangent to $\omega$ at $(0, -18)$.

Good, so my earlier arithmetic error is fixed. The radius is $12$.

Now let me reconsider. By symmetry, $\omega_B$ and $\omega_C$ are the analogous circles.

Let me find all three centers.

$A = (0, 18)$, center of $\omega_A$ at $(0, -6)$.
$B = (-9\sqrt 3, -9)$, center of $\omega_B$: by symmetry (rotation by $120°$), ...

Actually, let me reconsider. The center of $\omega_A$ is at distance $6$ from $O$, on the opposite side of $O$ from $A$. I.e., center$_A = -\frac{6}{18} A = -\frac13 A = (0, -6)$. Yes.

Similarly, center$_B = -\frac13 B = (3\sqrt 3, 3)$.
center$_C = -\frac13 C = (-3\sqrt 3, 3)$.

Each circle has radius $12$.

Let me double check center$_B$: $B = (-9\sqrt 3, -9)$, $-\frac13 B = (3\sqrt 3, 3)$. Distance from $O$: $\sqrt{27 + 9} = \sqrt{36} = 6$. ✓.

So:
- $\omega_A$: center $(0, -6)$, radius $12$.
- $\omega_B$: center $(3\sqrt 3, 3)$, radius $12$.
- $\omega_C$: center $(-3\sqrt 3, 3)$, radius $12$.

Now, these three circles pairwise intersect in two points each, giving 6 points total. We need to find these.

Let me find intersection of $\omega_B$ and $\omega_C$.

$\omega_B$: $(x - 3\sqrt 3)^2 + (y - 3)^2 = 144$.
$\omega_C$: $(x + 3\sqrt 3)^2 + (y-3)^2 = 144$.

Subtract: $(x - 3\sqrt 3)^2 - (x + 3\sqrt 3)^2 = 0 \Rightarrow -12\sqrt 3 x = 0 \Rightarrow x = 0$.

So intersection points have $x = 0$. Plug into $\omega_C$: $(0 + 3\sqrt 3)^2 + (y-3)^2 = 144 \Rightarrow 27 + (y-3)^2 = 144 \Rightarrow (y-3)^2 = 117 \Rightarrow y - 3 = \pm\sqrt{117} = \pm 3\sqrt{13}$.

$y = 3 \pm 3\sqrt{13}$.

$\sqrt{13} \approx 3.606$. So $y \approx 3 + 10.82 = 13.82$ or $y \approx 3 - 10.82 = -7.82$.

So intersection points of $\omega_B$ and $\omega_C$: $(0, 3 + 3\sqrt{13})$ and $(0, 3 - 3\sqrt{13})$.

The one closer to vertex... hmm, which vertices? $\omega_B$ and $\omega_C$ are associated with $B$ and $C$. The intersection points are on the $y$-axis (the axis of symmetry through $A$). 

The point $(0, 3 - 3\sqrt{13}) \approx (0, -7.82)$ is closer to the bottom (toward $BC$), and $(0, 3 + 3\sqrt{13}) \approx (0, 13.82)$ is closer to $A$.

Hmm, the problem says "The three intersection points closest to the vertices of $\triangle ABC$". Let me think about which intersection points are closest to vertices.

Actually, let me reconsider. Each pair of circles intersects in two points. The three "closest to vertices" form a large triangle, the other three form a smaller triangle.

Let me find all six intersection points.

Pairs:
1. $\omega_B \cap \omega_C$: $(0, 3 \pm 3\sqrt{13})$.
2. $\omega_A \cap \omega_C$: by symmetry.
3. $\omega_A \cap \omega_B$: by symmetry.

Let me use the 3-fold symmetry. The configuration has rotational symmetry of $120°$ about $O$.

Rotation by $120°$ maps $A \to B \to C \to A$? Let me check. Rotating $A = (0,18)$ by $-120°$ (clockwise) or $+120°$?

Rotation by $120°$ counterclockwise: $(x, y) \to (x \cos 120° - y \sin 120°, x \sin 120° + y \cos 120°) = (x(-1/2) - y(\sqrt3/2), x(\sqrt3/2) + y(-1/2))$.

$A = (0, 18) \to (0 - 18 \cdot \sqrt3/2, 0 - 18 \cdot 1/2) = (-9\sqrt 3, -9) = B$. 

So rotation by $+120°$ CCW maps $A \to B \to C \to A$. Good.

Now, the intersection points:

$\omega_B \cap \omega_C = \{(0, 3 + 3\sqrt{13}), (0, 3 - 3\sqrt{13})\}$.

By symmetry, $\omega_A \cap \omega_A$... wait. Let me think about which pairs map to which.

Rotation by $120°$ maps $\omega_A \to \omega_B \to \omega_C \to \omega_A$. So pair $(\omega_B, \omega_C) \to (\omega_C, \omega_A) \to (\omega_A, \omega_B)$.

So the three pairs are related by $120°$ rotation.

The intersection points of $\omega_B \cap \omega_C$ are on the $y$-axis. Under $120°$ rotation, they map to intersection points of $\omega_C \cap \omega_A$, which are on the line through $O$ and... the axis of symmetry through $A$? Wait, the $y$-axis is the axis of symmetry through $A$ (and midpoint of $BC$).

Hmm, let me reconsider. The axis of symmetry of the configuration: rotation by $120°$. The $y$-axis is fixed only as a set under reflection, not rotation. Under $120°$ rotation, the $y$-axis maps to a different line.

Let me just compute all intersection points directly.

Actually, let me reconsider. Let me reconsider which points are "closest to the vertices."

Let me reconsider the geometry. The three circles each have radius 12 and centers at distance 6 from $O$. 

Circle $\omega_A$ centered at $(0,-6)$: it passes through points at distance 12 from $(0,-6)$. It contains $O$? Distance from $(0,-6)$ to $O$ is $6 < 12$, yes $O$ is inside $\omega_A$. It passes through $(0, 6)$ (top) and $(0, -18)$ (bottom). Also $(\pm 12, -6)$ etc.

Hmm, let me just find all 6 intersection points and then figure out the triangles.

$\omega_B \cap \omega_C$: $(0, 3 + 3\sqrt{13})$ and $(0, 3 - 3\sqrt{13})$.

$3\sqrt{13} \approx 10.817$.
Point $P_1 = (0, 13.817)$, Point $P_2 = (0, -7.817)$.

Now $\omega_A \cap \omega_C$. Let me compute.
$\omega_A$: $x^2 + (y+6)^2 = 144$.
$\omega_C$: $(x + 3\sqrt 3)^2 + (y - 3)^2 = 144$.

Expand $\omega_A$: $x^2 + y^2 + 12 y + 36 = 144 \Rightarrow x^2 + y^2 + 12y = 108$.
Expand $\omega_C$: $x^2 + 6\sqrt 3 x + 27 + y^2 - 6 y + 9 = 144 \Rightarrow x^2 + y^2 + 6\sqrt 3 x - 6 y = 108$.

Subtract: $12 y - (6\sqrt 3 x - 6 y) = 0 \Rightarrow 12 y - 6\sqrt 3 x + 6 y = 0 \Rightarrow 18 y - 6 \sqrt 3 x = 0 \Rightarrow 3 y = \sqrt 3 x \Rightarrow x = \sqrt 3 y$.

So the radical axis is $x = \sqrt 3 y$. Plug into $\omega_A$: $(\sqrt 3 y)^2 + (y + 6)^2 = 144 \Rightarrow 3 y^2 + y^2 + 12 y + 36 = 144 \Rightarrow 4 y^2 + 12 y - 108 = 0 \Rightarrow y^2 + 3 y - 27 = 0$.

$y = \frac{-3 \pm \sqrt{9 + 108}}{2} = \frac{-3 \pm \sqrt{117}}{2} = \frac{-3 \pm 3\sqrt{13}}{2}$.

$y \approx \frac{-3 + 10.817}{2} = \frac{7.817}{2} = 3.908$ or $y \approx \frac{-3 - 10.817}{2} = \frac{-13.817}{2} = -6.908$.

Corresponding $x = \sqrt 3 y$: 
For $y \approx 3.908$: $x \approx 6.771$. Point $\approx (6.771, 3.908)$.
For $y \approx -6.908$: $x \approx -11.964$. Point $\approx (-11.964, -6.908)$.

Now $\omega_A \cap \omega_B$. By symmetry (or compute):
$\omega_A$: $x^2 + y^2 + 12 y = 108$.
$\omega_B$: $(x - 3\sqrt 3)^2 + (y-3)^2 = 144 \Rightarrow x^2 - 6\sqrt 3 x + 27 + y^2 - 6 y + 9 = 144 \Rightarrow x^2 + y^2 - 6\sqrt 3 x - 6 y = 108$.

Subtract from $\omega_A$: $12 y - (-6\sqrt 3 x - 6 y) = 0 \Rightarrow 12 y + 6\sqrt 3 x + 6 y = 0 \Rightarrow 18 y + 6 \sqrt 3 x = 0 \Rightarrow x = -\sqrt 3 y$.

Plug into $\omega_A$: $3 y^2 + (y+6)^2 = 144 \Rightarrow 4y^2 + 12 y - 108 = 0 \Rightarrow y^2 + 3y - 27 = 0$. Same as before.

$y = \frac{-3 \pm 3\sqrt{13}}{2}$, $x = -\sqrt 3 y$.

For $y \approx 3.908$: $x \approx -6.771$. Point $\approx (-6.771, 3.908)$.
For $y \approx -6.908$: $x \approx 11.964$. Point $\approx (11.964, -6.908)$.

So the six intersection points:
From $\omega_B \cap \omega_C$: $(0, 13.817)$ and $(0, -7.817)$.
From $\omega_A \cap \omega_C$: $(6.771, 3.908)$ and $(-11.964, -6.908)$.
From $\omega_A \cap \omega_B$: $(-6.771, 3.908)$ and $(11.964, -6.908)$.

Now let me identify the two triangles.

The three points closest to vertices: Let me think. Vertex $A = (0, 18)$ is closest to $(0, 13.817)$. Vertex $B = (-9\sqrt 3, -9) \approx (-15.59, -9)$ is closest to $(-11.964, -6.908)$. Vertex $C = (9\sqrt 3, -9) \approx (15.59, -9)$ is closest to $(11.964, -6.908)$.

So the "large" triangle has vertices:
$Q_A = (0, 13.817) = (0, 3 + 3\sqrt{13})$.
$Q_B = (-11.964, -6.908) = (-\sqrt 3 \cdot \frac{-3 - 3\sqrt{13}}{2}, \frac{-3-3\sqrt{13}}{2})$. Wait let me recompute.

Hmm wait. Let me recompute $Q_B$. Vertex $B$ is closest to which point? $B = (-15.59, -9)$. The candidate points near there: $(-11.964, -6.908)$ (from $\omega_A \cap \omega_C$) and $(-6.771, 3.908)$ (far). So $Q_B = (-11.964, -6.908)$.

Let me express exactly. $Q_B$ is from $\omega_A \cap \omega_C$ with $y = \frac{-3 - 3\sqrt{13}}{2}$, $x = \sqrt 3 y = \sqrt 3 \cdot \frac{-3 - 3\sqrt{13}}{2} = \frac{-3\sqrt 3 - 3\sqrt{39}}{2}$.

$Q_C = (11.964, -6.908)$ from $\omega_A \cap \omega_B$ with $y = \frac{-3 - 3\sqrt{13}}{2}$, $x = -\sqrt 3 y = \frac{3\sqrt 3 + 3\sqrt{39}}{2}$.

So the large triangle vertices:
$Q_A = (0, 3 + 3\sqrt{13})$.
$Q_B = \left(\frac{-3\sqrt 3 - 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2}\right)$.
$Q_C = \left(\frac{3\sqrt 3 + 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2}\right)$.

Let me verify this is equilateral. $Q_B$ and $Q_C$ have same $y$-coordinate, symmetric about $y$-axis. Distance $Q_B Q_C = 2 \cdot \frac{3\sqrt 3 + 3\sqrt{39}}{2} = 3\sqrt 3 + 3\sqrt{39}$.

Distance $Q_A$ to midpoint of $Q_B Q_C$: midpoint is $(0, \frac{-3-3\sqrt{13}}{2})$. $Q_A = (0, 3 + 3\sqrt{13})$. Distance $= (3 + 3\sqrt{13}) - \frac{-3 - 3\sqrt{13}}{2} = 3 + 3\sqrt{13} + \frac{3 + 3\sqrt{13}}{2} = \frac{2(3 + 3\sqrt{13}) + 3 + 3\sqrt{13}}{2} = \frac{3(3 + 3\sqrt{13})}{2} = \frac{9 + 9\sqrt{13}}{2}$.

For equilateral triangle with side $s$, height is $\frac{\sqrt 3}{2} s$. Here base $s = 3\sqrt 3 + 3\sqrt{39}$, height should be $\frac{\sqrt 3}{2}(3\sqrt 3 + 3\sqrt{39}) = \frac{9 + 3\sqrt{117}}{2} = \frac{9 + 9\sqrt{13}}{2}$. ✓ (since $\sqrt{117} = \sqrt{9 \cdot 13} = 3\sqrt{13}$). 

So the large triangle has side $3\sqrt 3 + 3\sqrt{39}$.

Now the smaller triangle: the other three points:
$R_A = (0, -7.817) = (0, 3 - 3\sqrt{13})$.
$R_B$ from $\omega_A \cap \omega_C$ with $y = \frac{-3 + 3\sqrt{13}}{2} \approx 3.908$, $x = \sqrt 3 y \approx 6.771$. So $R_B \approx (6.771, 3.908)$.

Hmm wait, but which is closest to which vertex? Let me reconsider. The smaller triangle vertices are:
From $\omega_B \cap \omega_C$: $(0, 3 - 3\sqrt{13}) \approx (0, -7.817)$.
From $\omega_A \cap \omega_C$: $(6.771, 3.908)$ [the one with $y = \frac{-3+3\sqrt{13}}{2}$].
From $\omega_A \cap \omega_B$: $(-6.771, 3.908)$ [the one with $y = \frac{-3 + 3\sqrt{13}}{2}$].

Let me verify these form an equilateral triangle. 
$R_A = (0, 3 - 3\sqrt{13})$.
$R_C' = (6.771, 3.908)$, $R_B' = (-6.771, 3.908)$.

Wait, I need to be careful with labeling but let me just compute the side length.

$R_B'$ and $R_C'$ (the two with $y \approx 3.908$) are symmetric about $y$-axis at $x = \pm 6.771$. Distance between them $= 2 \times 6.771 = 13.543$.

$2 \times 6.771 = 13.543$. Exactly: $2 \times \sqrt 3 \cdot \frac{-3 + 3\sqrt{13}}{2} = \sqrt 3(-3 + 3\sqrt{13}) = -3\sqrt 3 + 3\sqrt{39}$.

$-3\sqrt 3 + 3\sqrt{39} \approx -5.196 + 18.73 = 13.54$. ✓.

So the small triangle has side length $3\sqrt{39} - 3\sqrt 3$.

Let me double-check it's equilateral. The two points at $y = 3.908$: $(\pm 6.771, 3.908)$. Third point $(0, -7.817)$. 

Distance from $(0, -7.817)$ to $(6.771, 3.908)$: $\sqrt{6.771^2 + (3.908 + 7.817)^2} = \sqrt{45.85 + 137.56} = \sqrt{183.4} = 13.54$. ✓.

Great, so the smaller triangle has side length $3\sqrt{39} - 3\sqrt 3$.

Let me write it as $\sqrt a - \sqrt b$. 

$3\sqrt{39} - 3\sqrt 3 = \sqrt{9 \cdot 39} - \sqrt{9 \cdot 3} = \sqrt{351} - \sqrt{27}$.

So $a = 351$, $b = 27$, $a + b = 378$.

Wait, let me double-check the problem statement interpretation. "The side length of the smaller equilateral triangle can be written as $\sqrt a - \sqrt b$." So side $= \sqrt{351} - \sqrt{27}$. $a + b = 351 + 27 = 378$.

Hmm wait, but let me double check which triangle is "smaller". Large triangle side $= 3\sqrt 3 + 3\sqrt{39} \approx 5.196 + 18.73 = 23.9$. Small triangle side $\approx 13.54$. Indeed small is smaller. Good.

But wait, I should double-check that the "smaller" triangle is indeed the one I identified as the "other three intersection points." Let me re-examine.

The problem says: "The three intersection points closest to the vertices of $\triangle ABC$ are the vertices of a large equilateral triangle in the interior of $\triangle ABC$, and the other three intersection points are the vertices of a smaller equilateral triangle in the interior of $\triangle ABC$."

So the closest-to-vertices points form the LARGE triangle, and the other three form the SMALL triangle. I found:
- Closest to vertices: $Q_A, Q_B, Q_C$ with side $3\sqrt 3 + 3\sqrt{39} \approx 23.9$ (large). ✓
- Other three: $R_A, R_B', R_C'$ with side $3\sqrt{39} - 3\sqrt 3 \approx 13.5$ (small). ✓

So the smaller triangle side is $3\sqrt{39} - 3\sqrt 3 = \sqrt{351} - \sqrt{27}$.

$a + b = 351 + 27 = 378$.

Hold on, wait. Let me reconsider. Let me re-examine whether the "other three" points actually form a triangle in the interior and re-examine the configuration. Let me reconsider the six points:

1. $(0, 13.817)$ — near $A$. [$\omega_B \cap \omega_C$]
2. $(0, -7.817)$ — near center/bottom. [$\omega_B \cap \omega_C$]
3. $(6.771, 3.908)$ — right side. [$\omega_A \cap \omega_C$]
4. $(-11.964, -6.908)$ — lower left. [$\omega_A \cap \omega_C$]
5. $(-6.771, 3.908)$ — left side. [$\omega_A \cap \omega_B$]
6. $(11.964, -6.908)$ — lower right. [$\omega_A \cap \omega_B$]

Closest to vertices:
- $A = (0, 18)$: closest is point 1 $(0, 13.817)$.
- $B = (-15.59, -9)$: closest is point 4 $(-11.964, -6.908)$.
- $C = (15.59, -9)$: closest is point 6 $(11.964, -6.908)$.

These three (1, 4, 6) form the large triangle. ✓.

Other three (2, 3, 5):
- $(0, -7.817)$
- $(6.771, 3.908)$
- $(-6.771, 3.908)$

These form the small triangle. ✓.

So the answer is $378$.

Wait, I should double-check the claim that these "other three" points are in the interior of $\triangle ABC$. Point 2 is $(0, -7.817)$. The bottom side $BC$ is at $y = -9$. So $(0, -7.817)$ is above $BC$, inside. Points 3 and 5 at $(\pm 6.771, 3.908)$: these are inside. Yes, all interior.

And the large triangle: point 1 $(0, 13.817)$ is inside (below $A = (0,18)$). Points 4, 6 at $(\pm 11.964, -6.908)$: inside? The sides $AB$ and $AC$... point 6 $(11.964, -6.908)$. Side $AC$ from $A=(0,18)$ to $C = (9\sqrt 3, -9) \approx (15.59, -9)$. Is $(11.964, -6.908)$ inside? It should be, since the circle intersection points are inside. Let me just trust the symmetry.

Actually, let me reconsider. Let me double-check point 6 is inside triangle. Line $AC$: from $A = (0, 18)$ to $C = (9\sqrt 3, -9)$. 

Direction $C - A = (9\sqrt 3, -27)$. Normal: $(27, 9\sqrt 3)$ or $(3, \sqrt 3)$. Line: $3x + \sqrt 3 (y - 18)$... let me redo. Line through $A$ with normal $(3, \sqrt 3)$: $3(x - 0) + \sqrt 3 (y - 18) = 0 \Rightarrow 3x + \sqrt 3 y - 18 \sqrt 3 = 0$.

For point $O = (0,0)$: $0 + 0 - 18\sqrt 3 < 0$. For point 6 $(11.964, -6.908)$: $3(11.964) + \sqrt 3(-6.908) - 18\sqrt 3 = 35.89 - 11.96 - 31.18 = -7.25 < 0$. Same side as $O$, so inside. ✓.

Good.

So the smaller triangle has side length $\sqrt{351} - \sqrt{27}$, and $a + b = 378$.

Hmm wait, let me reconsider the problem statement: "The side length of the smaller equilateral triangle can be written as $\sqrt a - \sqrt b$." I want to make sure $a$ and $b$ are positive integers and this is the simplest form. $351 = 27 \cdot 13 = 3^3 \cdot 13$. $27 = 3^3$. So $\sqrt{351} - \sqrt{27} = 3\sqrt{39} - 3\sqrt 3$. This is a valid representation. $a = 351, b = 27$.

But could there be another representation? The problem says "can be written as $\sqrt a - \sqrt b$", implying a specific form. $351 + 27 = 378$.

Actually, let me reconsider. Is it possible they want it in a different form? Like maybe I made an arithmetic error and the actual answer is different. Let me recompute more carefully.

Let me recompute the intersection of $\omega_B$ and $\omega_C$.

$\omega_B$: center $(3\sqrt 3, 3)$, radius $12$.
$\omega_C$: center $(-3\sqrt 3, 3)$, radius $12$.

Both have radius 12. The intersection points are on the perpendicular bisector of the line joining centers, which is the $y$-axis ($x = 0$) since centers are symmetric about $y$-axis at $y = 3$.

Distance from center $(3\sqrt 3, 3)$ to point $(0, y)$: $\sqrt{27 + (y-3)^2} = 12 \Rightarrow 27 + (y-3)^2 = 144 \Rightarrow (y-3)^2 = 117 \Rightarrow y = 3 \pm \sqrt{117} = 3 \pm 3\sqrt{13}$. ✓.

So $\omega_B \cap \omega_C = \{(0, 3 + 3\sqrt{13}), (0, 3 - 3\sqrt{13})\}$. ✓.

Now for the small triangle, the relevant points are:
- $(0, 3 - 3\sqrt{13})$ from $\omega_B \cap \omega_C$.
- Two points from $\omega_A \cap \omega_B$

Time is up. Stop thinking and write the final answer now.