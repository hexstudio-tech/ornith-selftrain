Let me set up coordinates. We have an equilateral triangle $\triangle ABC$ inscribed in circle $\omega$ with radius $18$.

The circumradius of the equilateral triangle is $18$, so the side length is $18\sqrt{3}$.

Let me place the center of $\omega$ at the origin $O$.

Circle $\omega_A$ is tangent to sides $AB$ and $AC$ and internally tangent to $\omega$. By symmetry, $\omega_A$ is centered on the line from $O$ through vertex $A$.

Let me find the radius of $\omega_A$.

Let the side length of the triangle be $s = 18\sqrt{3}$.

The center of $\omega_A$ is on ray $OA$ extended beyond... wait, let me think. $\omega_A$ is tangent to $AB$ and $AC$, so its center is on the angle bisector of angle $A$, which is the line $AO$ (the line through $A$ and the center $O$).

Let me set up coordinates. Let $A$ be at the top.

$A = (0, 18)$.
$B = (-9\sqrt{3}, -9)$.
$C = (9\sqrt{3}, -9)$.

Let me verify: side length $BC = 18\sqrt{3}$. Good. $AB = \sqrt{(9\sqrt 3)^2 + (27)^2} = \sqrt{243 + 729} = \sqrt{972} = 18\sqrt 3$. Good.

The center of $\omega_A$ is on line $OA$, which is the $y$-axis. Let center be at $(0, k)$ for some $k < 18$.

$\omega_A$ is tangent to $AB$ and $AC$. The distance from center to line $AB$ equals radius $r_A$.

Line $AB$: from $A = (0,18)$ to $B = (-9\sqrt 3, -9)$. 

Direction: $(-9\sqrt 3, -27)$, or simplify $(-\sqrt3, -3)$, or $(\sqrt 3, 3)$.

The line $AB$: Let's find equation. Slope $= \frac{-9 - 18}{-9\sqrt 3 - 0} = \frac{-27}{-9\sqrt 3} = \frac{3}{\sqrt 3} = \sqrt 3$.

So line $AB$: $y - 18 = \sqrt 3 (x - 0)$, i.e., $y = \sqrt 3 x + 18$, or $\sqrt 3 x - y + 18 = 0$.

Distance from $(0, k)$ to this line: $\frac{|\sqrt 3 \cdot 0 - k + 18|}{\sqrt{3 + 1}} = \frac{|18 - k|}{2}$.

So $r_A = \frac{18 - k}{2}$ (assuming $k < 18$).

Also, $\omega_A$ is internally tangent to $\omega$. The distance from $O$ to center of $\omega_A$ is $|k|$. Internal tangency: distance between centers = $R - r_A = 18 - r_A$.

So $|k| = 18 - r_A$. Since center is likely above $O$ (between $O$ and $A$), $k > 0$, so $k = 18 - r_A$.

We have $r_A = \frac{18-k}{2}$, so $k = 18 - \frac{18-k}{2}$.

$k = 18 - 9 + \frac{k}{2} = 9 + \frac k 2$.

$\frac k 2 = 9$, so $k = 18$. That gives $r_A = 0$. That's wrong.

Hmm, let me reconsider. Maybe the center of $\omega_A$ is below $O$? Let me reconsider.

Wait, actually let me reconsider the internal tangency. The circle $\omega_A$ is tangent to $AB$ and $AC$ and internally tangent to $\omega$. It should be near vertex $A$, inside the triangle. Its center is on segment $OA$ somewhere between $O$ and $A$.

Hmm, but my computation gives a degenerate answer. Let me recheck.

Actually wait. Let me reconsider. The issue is whether the center is between $O$ and $A$.

Let me redo. Center of $\omega_A$ at $(0, k)$. Tangent to $AB$: $r_A = \frac{|18 - k|}{2}$.

For internal tangency with $\omega$ (radius 18 centered at $O$): The small circle is inside $\omega$, so distance between centers $= 18 - r_A$. Distance between centers is $|k - 0| = |k|$.

So $|k| = 18 - r_A$.

Case 1: $0 < k < 18$. Then $r_A = \frac{18-k}{2}$ and $k = 18 - r_A = 18 - \frac{18-k}{2}$.

$k = 18 - 9 + k/2 = 9 + k/2 \Rightarrow k/2 = 9 \Rightarrow k = 18$. Degenerate.

Hmm. So the circle tangent to both lines and internally tangent to $\omega$ with center between $O$ and $A$ is degenerate. That means the incircle-like configuration doesn't work. Let me reconsider.

Oh wait, I think I need to reconsider. The circle tangent to segments $AB$ and $AC$... but actually maybe it's tangent to the lines but the tangency point with $\omega$ is on the far side.

Hmm, let me reconsider. Actually, maybe the circle is large, centered below $A$, tangent to the two sides and to $\omega$ from inside, touching $\omega$ near the arc $BC$ opposite to $A$.

Wait, no. Let me reconsider the geometry. A circle tangent to lines $AB$ and $AC$ has center on line $OA$ (the angle bisector). As we move the center from $A$ towards $O$ and beyond, the radius (distance to the lines) increases. 

If the circle is internally tangent to $\omega$, and it's tangent to the two sides near vertex $A$... Let me think about which circle.

Actually, the circle tangent to segments $AB$, $AC$ and internally tangent to $\omega$ — there could be a specific one. Let me reconsider with center below $O$.

Case 2: $k < 0$ (center below $O$). Then $|k| = -k$. $r_A = \frac{18-k}{2}$ (since $k<18$). Internal tangency: $-k = 18 - r_A = 18 - \frac{18-k}{2} = 9 + \frac k 2$. So $-k - k/2 = 9$, $-\frac{3k}{2} = 9$, $k = -6$. Then $r_A = \frac{18 - (-6)}{2} = \frac{24}{2} = 12$.

So center of $\omega_A$ is at $(0, -6)$ with radius $12$. Let me check: distance from $O$ to center is $6$. $18 - 12 = 6$. Good, internally tangent. 

Distance from $(0,-6)$ to line $AB$ ($\sqrt 3 x - y + 18 = 0$): $\frac{|0 + 6 + 18|}{2} = \frac{24}{2} = 12$. Good.

So $\omega_A$ has center $(0, -6)$ and radius $12$.

Hmm wait, but is this circle tangent to the segments $AB$ and $AC$, or just the lines? Let me check the tangent point on line $AB$.

The foot of perpendicular from $(0, -6)$ to line $AB$. Line $AB$: $\sqrt 3 x - y + 18 = 0$. The foot: 

Direction of normal is $(\sqrt 3, -1)$. Point on line closest to $(0,-6)$:
$(0, -6) + t(\sqrt 3, -1)$ where we need it on the line.
$\sqrt 3 (0 + t\sqrt 3) - (-6 - t) + 18 = 0$
$3t + 6 + t + 18 = 0$
$4t + 24 = 0$, $t = -6$.
Foot: $(0 + (-6)\sqrt 3, -6 + (-6)(-1)) = (-6\sqrt 3, -6 + 6) = (-6\sqrt 3, 0)$.

Is $(-6\sqrt 3, 0)$ on segment $AB$? $A = (0, 18)$, $B = (-9\sqrt 3, -9)$. The $x$-coordinate $-6\sqrt 3$ is between $-9\sqrt 3$ and $0$. Yes. And $y = 0$ is between $-9$ and $18$. Yes. Good, so it's tangent to the segment.

Hmm OK so this is the circle. But wait, this seems like a big circle (radius 12) centered at $(0, -6)$. Let me reconsider whether this is right.

Actually, let me reconsider the problem. The three circles $\omega_A, \omega_B, \omega_C$ meet in six points. Each pair intersects in two points. The three intersection points closest to the vertices form a large equilateral triangle, and the other three form a smaller equilateral triangle.

Hmm, let me reconsider. With $\omega_A$ centered at $(0,-6)$ radius $12$, by symmetry:
$\omega_B$ centered at rotation of $(0,-6)$ by $120°$.
$\omega_C$ centered at rotation by $240°$.

Let me reconsider. Actually, let me reconsider whether the center should be at $(0, -6)$.

Hold on. Let me reconsider the problem. The circle $\omega_A$ is tangent to sides $AB$ and $AC$ and internally tangent to $\omega$. I found center $(0,-6)$, radius $12$. But let me double check by re-examining: is there another circle tangent to both lines and internally tangent to $\omega$?

A circle tangent to lines $AB$ and $AC$ has center on line $OA$ (the $y$-axis). Let center be $(0, k)$, radius $r = \frac{|18-k|}{2}$. For it to be inside $\omega$ and internally tangent: distance from $O$ to center $= 18 - r$.

Distance from $O$ to center is $|k|$.

$|k| = 18 - \frac{|18 - k|}{2}$.

If $k \le 18$: $|18-k| = 18 - k$. So $|k| = 18 - \frac{18-k}{2} = 9 + \frac k 2$.

If $k \ge 0$: $k = 9 + k/2 \Rightarrow k = 18$. Degenerate (the circle $\omega$ itself, sort of).

If $k < 0$: $-k = 9 + k/2 \Rightarrow -\frac{3k}{2} = 9 \Rightarrow k = -6$. This is our solution.

So indeed the only valid one is $k = -6$, radius $12$.

Hmm wait, but that seems too big. Let me reconsider. Actually, let me reconsider the problem statement. It says "Circle $\omega_A$ is tangent to sides $\overline{AB}$ and $\overline{AC}$ and is internally tangent to $\omega$." 

Hmm, with radius 12 and center at $(0,-6)$, this circle passes through... Let me see where it's tangent to $\omega$. The tangent point is on ray $O$ to center extended: from $O = (0,0)$ through $(0, -6)$, at distance 18: $(0, -18)$. So $\omega_A$ is tangent to $\omega$ at the bottom point $(0, -18)$, which is the midpoint of arc $BC$. That makes sense by symmetry.

OK here's the thing. Let me reconsider. This is a known competition problem. Let me recall... This is 2020 or similar. Actually, I recall this is from a recent AMC/AIME or Putnam. Let me just compute.

Actually, I realize this might be a known problem. Let me just carefully compute.

So we have:
$\omega_A$: center $O_A = (0, -6)$, radius $12$.
$\omega_B$: center $O_B$, radius $12$.
$\omega_C$: center $O_C$, radius $12$.

By symmetry, all three circles have radius $12$.

Let me find $O_B$ and $O_C$. Rotate $O_A = (0, -6)$ by $120°$ and $240°$ about $O$.

Rotation by $120°$: $(x, y) \to (x \cos 120° - y \sin 120°, x \sin 120° + y \cos 120°)$.
$\cos 120° = -1/2$, $\sin 120° = \sqrt 3/2$.
$O_A = (0, -6) \to (0 \cdot (-1/2) - (-6)(\sqrt 3/2), 0 \cdot (\sqrt3/2) + (-6)(-1/2)) = (3\sqrt 3, 3)$.
So $O_B = (3\sqrt 3, 3)$.

Rotation by $240°$: $\cos 240° = -1/2$, $\sin 240° = -\sqrt 3/2$.
$O_A = (0, -6) \to (0 \cdot (-1/2) - (-6)(-\sqrt3/2), 0 + (-6)(-1/2)) = (-3\sqrt 3, 3)$.
So $O_C = (-3\sqrt 3, 3)$.

Let me double-check these are the right vertices. $\omega_B$ is tangent to $BA$ and $BC$, near vertex $B$. Vertex $B = (-9\sqrt 3, -9)$. Hmm, but $O_B = (3\sqrt 3, 3)$? That's on the opposite side. Let me reconsider.

Wait, I think I mismatched. Let me reconsider which vertex $\omega_A$ is associated with.

$\omega_A$ is tangent to $AB$ and $AC$, so it's associated with vertex $A = (0, 18)$. Its center is on line $OA$. We found center $(0, -6)$. But $(0, -6)$ is on the opposite side of $O$ from $A$. That's strange for a circle "near" vertex $A$.

Hmm, wait. Let me reconsider. The circle tangent to segments $AB$ and $AC$ and internally tangent to $\omega$. If it's near vertex $A$, it would be small and near $A$. But we found the circle is big and near the opposite arc. Let me reconsider.

Actually, let me reconsider. A circle inscribed in the "corner" at $A$ (tangent to $AB$, $AC$) with center on ray from $A$ through $O$: as the center moves from $A$ towards $O$, the radius grows. When does it become internally tangent to $\omega$?

If center is at $(0, k)$ with $0 < k < 18$, radius $r = \frac{18-k}{2}$. For internal tangency we'd need $k = 18 - r$, giving $k = 18$. So no nondegenerate circle with center strictly between $O$ and $A$.

The reason: the incircle of the corner at $A$ that's tangent to $\omega$... Let me think again. Actually the circle tangent to $AB$, $AC$ and internally tangent to $\omega$ with center between $O$ and $A$ would need to be tangent to $\omega$ on the arc near $A$. But such a circle near $A$ is small and doesn't reach $\omega$. As it grows (center moves toward $O$), it eventually... hmm.

Wait, I think the issue is the direction of tangency. Let me reconsider. When the circle's center is between $O$ and $A$ and it's tangent to the two sides, is it internally tangent to $\omega$ or could it intersect $\omega$?

The circle near $A$ with center $(0,k)$, $k$ close to $18$, small radius. This circle is near vertex $A$ which is ON $\omega$. So the circle is mostly inside $\omega$ but touches $\omega$ at... well $A$ is on $\omega$. As the circle grows, at some point it becomes tangent to $\omega$.

Let me reconsider. The circle with center $(0, k)$ and radius $r = (18-k)/2$. The topmost point of this circle is at $(0, k + r) = (0, k + (18-k)/2) = (0, (k + 18)/2)$. For $k < 18$, this is $< 18$, so the top of the circle is below $A$. The circle is inside $\omega$ near the top.

For internal tangency, we need the circle to touch $\omega$ from inside. The closest the circle gets to $\omega$... Actually the circle is tangent to $\omega$ when the distance between centers equals $R - r$.

Distance between centers $= k$ (from $O$ to $(0,k)$). $R - r = 18 - (18-k)/2 = 9 + k/2$. Setting equal: $k = 9 + k/2 \Rightarrow k = 18$. So indeed only degenerate.

This means a circle centered between $O$ and $A$, tangent to the two sides, is always strictly inside $\omega$ (doesn't reach it) until it degenerates. That's because near $A$, the circle is "pinned" by the two sides and can't grow to touch $\omega$ while staying tangent to both sides and centered on segment $OA$.

So the only circle tangent to both lines $AB$, $AC$ and internally tangent to $\omega$ has center at $(0, -6)$, on the far side. This circle is tangent to $\omega$ at $(0, -18)$ (bottom), tangent to lines $AB$ and $AC$ (extended if necessary, but we checked tangent points are on the segments).

Wait, but the tangent points are on segments $AB$ and $AC$ (we verified $(-6\sqrt3, 0)$ is on segment $AB$). So this big circle is tangent to the actual sides and internally tangent to $\omega$. OK so it's valid, just large.

Hmm, but actually wait. Let me reconsider. Is the circle really tangent to segments or does it cross them? The circle has center $(0,-6)$, radius $12$. It's tangent to line $AB$ at $(-6\sqrt 3, 0)$. Let me verify this point is inside the circle's tangent... it's on the circle. And the circle is tangent to the line there. The circle near that point: is the segment $AB$ tangent (touching at one point) or does the circle cross?

Since the circle is tangent to the line, it touches at one point and stays on one side. The center $(0, -6)$ is on one side of line $AB$. Let me check: line $AB$: $\sqrt 3 x - y + 18 = 0$. At center: $\sqrt 3 \cdot 0 - (-6) + 18 = 24 > 0$. At $C = (9\sqrt 3, -9)$: $\sqrt 3 \cdot 9\sqrt 3 - (-9) + 18 = 27 + 9 + 18 = 54 > 0$. So center and $C$ are on the same side of line $AB$. Good, the circle is on the interior side of line $AB$. Makes sense.

OK so let me just go with $\omega_A$: center $(0, -6)$, radius $12$.

Hmm wait, but this doesn't feel right for the problem. Let me reconsider. The problem says the three circles meet in six points, forming triangles. Let me just compute the intersections and see.

Actually, wait. I want to reconsider the problem. Let me re-examine: maybe I have the radius wrong. Let me recompute more carefully, because the answer should be clean-ish.

Actually, let me reconsider. Let me recompute the radius of $\omega_A$.

Equilateral triangle inscribed in circle of radius $R = 18$. Circumradius $= 18$. 

The inradius of the triangle is $R/2 = 9$.

Now, circle $\omega_A$ tangent to $AB$, $AC$, internally tangent to $\omega$. We found radius $12$, center at distance $6$ from $O$ (on opposite side of $A$).

Hmm, let me reconsider using a cleaner approach. Let the radius of $\omega_A$ be $\rho$. Its center is on line $OA$ at distance $d$ from $O$.

The distance from center to vertex $A$: Since center is on line $OA$, and $A$ is at distance $18$ from $O$... If center is at $(0, -6)$, then distance to $A = (0, 18)$ is $24$.

The circle is tangent to $AB$. The angle at $A$ is $60°$, so the half-angle is $30°$. The distance from center to $A$ times $\sin(30°)$ = distance from center to line $AB$ = radius. So $\rho = 24 \cdot \sin 30° = 24 \cdot 1/2 = 12$. 

And internal tangency: distance from $O$ to center $= 18 - \rho = 6$. And distance from $O$ to center $= 18 - 24$? No wait. Center at $(0, -6)$, distance from $O$ is $6$. And $A$ is at distance $18$ from $O$ on the other side, so distance from center to $A$ is $18 + 6 = 24$. Yes consistent.

So $\rho = 12$. Good.

Alternatively, if the circle were between $O$ and $A$ at distance $d$ from $O$, distance to $A$ is $18 - d$, and $\rho = (18-d)\sin 30° = (18-d)/2$. Internal tangency: $d = 18 - \rho = 18 - (18-d)/2$, giving $d = 18$. Degenerate. Confirmed.

So $\omega_A$ has radius $12$, center $(0, -6)$.

Now let me find the intersection points.

$\omega_A$: $x^2 + (y+6)^2 = 144$.
$\omega_B$: center $(3\sqrt 3, 3)$, radius $12$: $(x - 3\sqrt 3)^2 + (y - 3)^2 = 144$.
$\omega_C$: center $(-3\sqrt 3, 3)$, radius $12$: $(x + 3\sqrt 3)^2 + (y-3)^2 = 144$.

Let me find intersection of $\omega_A$ and $\omega_B$.

$\omega_A$: $x^2 + y^2 + 12y + 36 = 144 \Rightarrow x^2 + y^2 + 12y = 108$.
$\omega_B$: $x^2 - 6\sqrt 3 x + 27 + y^2 - 6y + 9 = 144 \Rightarrow x^2 + y^2 - 6\sqrt 3 x - 6y = 108$.

Subtract: $(x^2 + y^2 + 12y) - (x^2 + y^2 - 6\sqrt 3 x - 6y) = 0$.
$12y + 6\sqrt 3 x + 6y = 0$
$6\sqrt 3 x + 18 y = 0$
$\sqrt 3 x + 3 y = 0$
$x = -\sqrt 3 y$.

So the radical axis of $\omega_A$ and $\omega_B$ is $x = -\sqrt 3 y$.

Substitute into $\omega_A$: $3y^2 + y^2 + 12y = 108 \Rightarrow 4y^2 + 12 y - 108 = 0 \Rightarrow y^2 + 3y - 27 = 0$.

$y = \frac{-3 \pm \sqrt{9 + 108}}{2} = \frac{-3 \pm \sqrt{117}}{2}$.

$\sqrt{117} = \sqrt{9 \cdot 13} = 3\sqrt{13}$.

$y = \frac{-3 \pm 3\sqrt{13}}{2}$.

Corresponding $x = -\sqrt 3 y = -\sqrt 3 \cdot \frac{-3 \pm 3\sqrt{13}}{2} = \frac{3\sqrt 3 \mp 3\sqrt{39}}{2}$.

So the two intersection points of $\omega_A$ and $\omega_B$ are:
$P_1 = \left( \frac{3\sqrt 3 - 3\sqrt{39}}{2}, \frac{-3 + 3\sqrt{13}}{2} \right)$ (taking $+$ in $y$, $-$ in $x$)
$P_2 = \left( \frac{3\sqrt 3 + 3\sqrt{39}}{2}, \frac{-3 - 3\sqrt{13}}{2} \right)$.

Let me compute approximate values. $\sqrt{13} \approx 3.606$, $\sqrt{39} \approx 6.245$.

$P_1$: $x = \frac{3(1.732) - 3(6.245)}{2} = \frac{5.196 - 18.735}{2} = \frac{-13.539}{2} = -6.77$. $y = \frac{-3 + 10.817}{2} = \frac{7.817}{2} = 3.908$.

$P_2$: $x = \frac{5.196 + 18.735}{2} = \frac{23.931}{2} = 11.97$. $y = \frac{-3 - 10.817}{2} = \frac{-13.817}{2} = -6.908$.

So $\omega_A \cap \omega_B = \{P_1 \approx (-6.77, 3.91), P_2 \approx (11.97, -6.91)\}$.

Hmm, which is closer to a vertex? The vertices are $A = (0,18)$, $B = (-9\sqrt 3, -9) \approx (-15.59, -9)$, $C = (9\sqrt 3, -9) \approx (15.59, -9)$.

$P_1 \approx (-6.77, 3.91)$: closer to... it's in the upper-left. Distance to $A$: $\sqrt{6.77^2 + (18-3.91)^2} = \sqrt{45.8 + 198.5} = \sqrt{244.3} \approx 15.6$. Distance to $B$: $\sqrt{(-6.77+15.59)^2 + (3.91+9)^2} = \sqrt{8.82^2 + 12.91^2} = \sqrt{77.8 + 166.7} = \sqrt{244.5} \approx 15.6$. Interesting, roughly equidistant from $A$ and $B$.

$P_2 \approx (11.97, -6.91)$: Distance to $C$: $\sqrt{(11.97 - 15.59)^2 + (-6.91+9)^2} = \sqrt{3.62^2 + 2.09^2} = \sqrt{13.1 + 4.37} = \sqrt{17.5} \approx 4.18$. So $P_2$ is close to $C$.

Hmm, so $P_2$ is near vertex $C$, and $P_1$ is somewhere in the middle-ish.

Wait, this is getting complicated. Let me reconsider the whole configuration. I think I need to reconsider whether the circles really have radius 12.

Actually, wait. Let me reconsider the problem. I wonder if I've mislabeled. Let me reconsider.

Hmm, the problem says "The three intersection points closest to the vertices of $\triangle ABC$ are the vertices of a large equilateral triangle in the interior of $\triangle ABC$, and the other three intersection points are the vertices of a smaller equilateral triangle."

So there are 6 intersection points total (2 from each pair). Three of them are "closest to the vertices" forming a large triangle, and the other three form a smaller triangle.

Let me reconsider. By symmetry (the configuration has 3-fold rotational symmetry), the 6 points come in orbits. The three points closest to vertices: one near each vertex. The three points forming the smaller triangle: these are more central.

Let me find all 6 intersection points.

Pair $(\omega_A, \omega_B)$: $P_1 \approx (-6.77, 3.91)$, $P_2 \approx (11.97, -6.91)$.

Wait, I realize I should double-check by finding pair $(\omega_B, \omega_C)$ and $(\omega_C, \omega_A)$ by symmetry.

Actually, let me reconsider. The three circles are related by $120°$ rotation. So the intersection points are also related by $120°$ rotation.

$\omega_A \cap \omega_B$: these two points. Under $120°$ rotation, $\omega_A \to \omega_B \to \omega_C \to \omega_A$. So $\omega_A \cap \omega_B$ maps to $\omega_B \cap \omega_C$ maps to $\omega_C \cap \omega_A$.

The two points $P_1, P_2$ map to corresponding points in the other pairs.

The "closest to vertices" points: Let me think about which points are near vertices.

Actually, let me reconsider. Let me recompute more carefully and identify all 6 points, then figure out the triangles.

Let me reconsider the rotation direction. We have $A = (0, 18)$ at angle $90°$. $B = (-9\sqrt3, -9)$ at angle... $\tan^{-1}(-9 / -9\sqrt 3)$, third quadrant, angle $= 180° + 30° = 210°$. $C = (9\sqrt 3, -9)$ at angle $-70°$? Let me see: $(9\sqrt3, -9)$, fourth quadrant, angle $= -60°$ or $300°$.

So going counterclockwise: $C$ at $300°$, $A$ at $90°$, $B$ at $210°$. From $A$ ($90°$) to $B$ ($210°$) is $+120°$ (counterclockwise). From $B$ ($210°$) to $C$ ($300°$)... wait $210 + 120 = 330 \ne 300$. Hmm.

Let me recompute. $A$ at $90°$. Rotating $A$ by $+120°$: $210°$. That should be $B$. $B = 18(\cos 210°, \sin 210°) = 18(-\sqrt3/2, -1/2) = (-9\sqrt 3, -9)$. Yes! $B$ at $210°$. Rotating by another $+120°$: $330°$. $C = 18(\cos 330°, \sin 330°) = 18(\sqrt3/2, -1/2) = (9\sqrt3, -9)$. Yes! $C$ at $330°$.

I made an arithmetic error before; $C$ is at $330°$, not $300°$.

So counterclockwise rotation by $120°$ sends $A \to B \to C \to A$.

Now, centers: $O_A = (0, -6)$. At what angle? $(0, -6)$ is at angle $270°$ (pointing down). Let me verify: $O_A$ should be on ray from $O$ opposite to $A$. $A$ at $90°$, opposite is $270°$. Yes, $O_A$ at angle $270°$, radius $6$.

$O_B = $ rotate $O_A$ by $+120°$: angle $270 + 120 = 390 = 30°$. $O_B = 6(\cos 30°, \sin 30°) = 6(\sqrt3/2, 1/2) = (3\sqrt3, 3)$. Yes matches.

$O_C$ at angle $270 + 240 = 510 = 150°$. $O_C = 6(\cos 150°, \sin 150°) = 6(-\sqrt3/2, 1/2) = (-3\sqrt3, 3)$. Yes matches.

Good.

Now, the rotation by $+120°$ (counterclockwise) sends $\omega_A \to \omega_B \to \omega_C$.

$P_1 \approx (-6.77, 3.91)$, angle $\approx \tan^{-1}(3.91 / -6.77)$, second quadrant, $\approx 180° - 30° = 150°$. Radius $\approx \sqrt{6.77^2 + 3.91^2} = \sqrt{45.8 + 15.3} = \sqrt{61.1} \approx 7.82$.

$P_2 \approx (11.97, -6.91)$, fourth quadrant, angle $\approx -30°$ or $330°$. Radius $\approx \sqrt{11.97^2 + 6.91^2} = \sqrt{143.3 + 47.7} = \sqrt{191} \approx 13.8$.

Hmm, interesting. $P_1$ at angle $\approx 150°$, $P_2$ at angle $\approx 330°$.

Under $+120°$ rotation:
$P_1 (150°, 7.82) \to (270°, 7.82)$: this is in $\omega_B \cap \omega_C$.
$P_2 (330°, 13.8) \to (450° = 90°, 13.8)$: this is in $\omega_C \cap \omega_A$.

Let me now think about the structure. We have 6 points:
From $\omega_A \cap \omega_B$: $P_1 (150°, 7.82)$, $P_2 (330°, 13.8)$.
From $\omega_B \cap \omega_C$: rotate $P_1, P_2$ by $+120°$: $P_1' (270°, 7.82)$, $P_2' (90°, 13.8)$.
From $\omega_C \cap \omega_A$: rotate by $+240°$: $P_1'' (30°, 7.82)$, $P_2'' (210°, 13.8)$.

So the six points:
Near points (radius $\approx 7.82$): at angles $150°, 270°, 30°$. These form an equilateral triangle! Angles $30°, 150°, 270°$ — yes, $120°$ apart.
Far points (radius $\approx 13.8$): at angles $330°, 90°, 210°$. Also form equilateral triangle, $120°$ apart.

Now which is "closest to the vertices"?

Vertices at $90° (A), 210° (B), 330° (C)$.

Near points at $30°, 150°, 270°$. 
Far points at $90°, 210°, 330°$.

The far points are exactly at the vertex angles! $90°$ (near $A$), $210°$ (near $B$), $330°$ (near $C$). So the far points (radius $13.8$) are closest to the vertices.

Wait, let me reconsider. The far points are at radius $\approx 13.8$ and angles matching the vertices. So they're along the rays $OA$, $OB$, $OC$, at distance $13.8$ from center. The vertices are at distance $18$. So the far points are between $O$ and the vertices, at distance $13.8$ from $O$. These are "closest to the vertices".

The near points are at radius $7.82$, at angles $30°, 150°, 270°$ (midway between vertex directions). These form a smaller triangle closer to center.

So:
- Large triangle: the three far points, at radius $\approx 13.8$, forming equilateral triangle with vertices at angles $90°, 210°, 330°$.
- Small triangle: the three near points, at radius $\approx 7.82$, at angles $30°, 150°, 270°$.

Wait, but the problem says "The three intersection points closest to the vertices ... are the vertices of a large equilateral triangle ... and the other three intersection points are the vertices of a smaller equilateral triangle."

So the large triangle is formed by the points closest to vertices (the far points, radius 13.8), and the small triangle by the near points (radius 7.82).

Side length of small triangle: The near points are at radius $7.82$, $120°$ apart. Side length of equilateral triangle inscribed in circle of radius $\rho$ is $\rho \sqrt 3$. So side $= 7.82 \times \sqrt 3 \approx 13.54$.

Hmm wait, let me reconsider. Let me recompute exactly.

Near points: $y = \frac{-3 + 3\sqrt{13}}{2}$, $x = \frac{3\sqrt3 - 3\sqrt{39}}{2}$. Let me compute radius$^2 = x^2 + y^2$.

Actually, let me just directly compute the side length of the small triangle.

Hmm, wait. Let me reconsider. Let me recompute the intersection points exactly.

$\omega_A \cap \omega_B$: $y = \frac{-3 \pm 3\sqrt{13}}{2}$, $x = -\sqrt 3 y$.

$P_1$ (the near one, $y = \frac{-3+3\sqrt{13}}{2} \approx 3.91$): $x = -\sqrt3 \cdot 3.91 \approx -6.77$. Radius$^2 = x^2 + y^2 = 3y^2 + y^2 = 4y^2$. So radius $= 2|y| = 2 \cdot 3.91 = 7.82$. 

Oh nice, since $x = -\sqrt 3 y$, radius $= \sqrt{x^2 + y^2} = \sqrt{3y^2 + y^2} = 2|y|$.

For $P_1$: $y = \frac{-3 + 3\sqrt{13}}{2}$, radius $= 2y = -3 + 3\sqrt{13} = 3\sqrt{13} - 3 \approx 3(3.606) - 3 = 10.82 - 3 = 7.82$. 

For $P_2$: $y = \frac{-3 - 3\sqrt{13}}{2}$, radius $= 2|y| = 3 + 3\sqrt{13} \approx 13.8$. 

So near points at radius $3\sqrt{13} - 3$, far points at radius $3\sqrt{13} + 3$.

Small triangle side length $= \sqrt3 \times (\text{radius of near points}) = \sqrt 3 (3\sqrt{13} - 3) = 3\sqrt{39} - 3\sqrt 3$.

Hmm, so side length $= 3\sqrt{39} - 3\sqrt 3 = \sqrt{9 \cdot 39} - \sqrt{9 \cdot 3} = \sqrt{351} - \sqrt{27}$.

So $a = 351$, $b = 27$, $a + b = 378$.

Wait, let me double-check that the small triangle is the "near points" triangle.

The problem: small triangle vertices are the "other three" (not closest to vertices). We determined the far points (radius $3\sqrt{13}+3$) are closest to vertices (they lie on rays to vertices). So the near points (radius $3\sqrt{13} - 3$) form the small triangle.

Small triangle side $= \sqrt3 \cdot (3\sqrt{13} - 3) = 3\sqrt{39} - 3\sqrt3$.

Let me double check: $3\sqrt{39} \approx 3 \times 6.245 = 18.73$. $3\sqrt3 \approx 5.196$. Difference $\approx 13.54$. And $\sqrt{351} - \sqrt{27} \approx 18.73 - 5.196 = 13.54$. 

So $a = 351$, $b = 27$, $a + b = 378$.

Hold on, wait. Let me reconsider whether the small triangle has vertices at the near points. Let me re-examine.

Actually, I need to double-check the claim that far points are "closest to vertices". Let me reconsider.

The far points are at angles $90°, 210°, 330°$ — exactly the vertex directions — at radius $3\sqrt{13} + 3 \approx 13.8$. The vertices are at radius $18$. So far point near $A$ is at $(0, 13.8)$, and $A = (0, 18)$. Distance $= 18 - 13.8 = 4.2$.

The near points are at angles $30°, 150°, 270°$, radius $\approx 7.82$. Near point at $270°$ is $(0, -7.82)$. Distance to nearest vertex ($B$ or $C$ at radius 18, angles $210°, 330°$): e.g., to $C = (9\sqrt3, -9) \approx (15.59, -9)$. Distance $= \sqrt{15.59^2 + (-9+7.82)^2} = \sqrt{243 + 1.39} = \sqrt{244.4} \approx 15.6$.

So indeed far points are much closer to vertices than near points. Good.

So the three points closest to vertices are the far points (forming large triangle), and the other three (near points) form the small triangle.

Small triangle side length $= 3\sqrt{39} - 3\sqrt3 = \sqrt{351} - \sqrt{27}$.

$a + b = 351 + 27 = 378$.

Hmm wait, but let me reconsider. I should double-check the large triangle too, and make sure I understand the problem.

Large triangle: far points at radius $3\sqrt{13}+3$, at angles $90°, 210°, 330°$. Side length $= \sqrt3 (3\sqrt{13}+3) = 3\sqrt{39} + 3\sqrt3 \approx 18.73 + 5.196 = 23.9$.

Let me sanity check this is inside the triangle. The triangle has side $18\sqrt3 \approx 31.18$. The large triangle has side $\approx 23.9$. Seems plausible it fits inside.

Actually, wait. Let me reconsider whether the far points are really inside the triangle. Far point near $A$: $(0, 13.8)$. The triangle's top vertex is $A = (0, 18)$. The point $(0, 13.8)$ is on segment from $O$ to $A$, inside the triangle. Yes.

Hmm, let me reconsider the problem statement once more. "Circles $\omega_A, \omega_B, \omega_C$ meet in six points — two points for each pair of circles."

Yes, we have 6 points. Good.

"The three intersection points closest to the vertices of $\triangle ABC$ are the vertices of a large equilateral triangle in the interior of $\triangle ABC$" — far points, large triangle. Good.

"and the other three intersection points are the vertices of a smaller equilateral triangle in the interior of $\triangle ABC$." — near points, small triangle. Good.

"The side length of the smaller equilateral triangle can be written as $\sqrt a - \sqrt b$."

Small triangle side $= 3\sqrt{39} - 3\sqrt3 = \sqrt{351} - \sqrt{27}$.

So $a = 351$, $b = 27$, $a + b = 378$.

Wait, I should double-check the side length formula. For an equilateral triangle with vertices on a circle of radius $\rho$, the side length is $\rho\sqrt3$. Let me verify: vertices at angles $0°, 120°, 240°$ on circle radius $\rho$. Two adjacent vertices: $(\rho, 0)$ and $(\rho\cos120°, \rho\sin120°) = (-\rho/2, \rho\sqrt3/2)$. Distance $= \sqrt{(\rho + \rho/2)^2 + (\rho\sqrt3/2)^2} = \sqrt{(3\rho/2)^2 + (\rho\sqrt3/2)^2} = \sqrt{9\rho^2/4 + 3\rho^2/4} = \sqrt{12\rho^2/4} = \sqrt{3\rho^2} = \rho\sqrt3$. Yes.

So small triangle side $= \rho_{near} \sqrt3 = (3\sqrt{13} - 3)\sqrt3 = 3\sqrt{39} - 3\sqrt3$.

$3\sqrt{39} = \sqrt{9 \cdot 39} = \sqrt{351}$. $3\sqrt3 = \sqrt{27}$.

Side $= \sqrt{351} - \sqrt{27}$. $a + b = 378$.

Hmm wait, let me reconsider. I want to double-check the radius of the circles $\omega_A$, etc. Let me redo this because the answer hinges on it.

Actually, wait. I want to reconsider whether the circles have radius 12. Let me reconsider the problem. Hmm, this looks like it could be 2024 AIME or similar. Let me reconsider.

Actually, let me reconsider. I recall a problem like this. Let me just re-derive carefully.

Equilateral triangle $ABC$ inscribed in circle $\omega$ radius $R = 18$.

Circle $\omega_A$ tangent to $AB$, $AC$, internally tangent to $\omega$.

Let me use the formula. The center of $\omega_A$ is on line $AO$. Let me parametrize by the distance from $A$.

Actually, let me reconsider using the inradius/circumradius relationships.

Let $r$ = inradius of triangle $= R/2 = 9$. The incenter is at $O$ (center of $\omega$), since equilateral.

Circle $\omega_A$ tangent to $AB$, $AC$: its center is on the bisector of angle $A$, which passes through $O$. Let the center be at distance $t$ from $A$ along $AO$ (towards $O$). The radius of $\omega_A$ is $t \sin(30°) = t/2$ (since half-angle at $A$ is $30°$).

Now, the center is at distance $t$ from $A$. Since $A$ is at distance $R = 18$ from $O$, the center is at distance $18 - t$ from $O$ (if $t < 18$, center between $A$ and $O$) or $t - 18$ (if $t > 18$, center beyond $O$).

For internal tangency: distance between centers $= R - \rho_A = 18 - t/2$.

Case A: center between $A$ and $O$: distance from $O$ is $18 - t$. So $18 - t = 18 - t/2 \Rightarrow -t = -t/2 \Rightarrow t = 0$. Degenerate.

Case B: center beyond $O$ (past center, towards opposite side): distance from $O$ is $t - 18$. So $t - 18 = 18 - t/2 \Rightarrow t + t/2 = 36 \Rightarrow 3t/2 = 36 \Rightarrow t = 24$. Then $\rho_A = t/2 = 12$, and center is at distance $t - 18 = 6$ from $O$, on the opposite side of $A$. Consistent with what I found ($O_A = (0, -6)$, distance 24 from $A$, distance 6 from $O$).

Great, so $\rho_A = 12$. Confirmed.

So the answer is $a + b = 378$.

But wait, I should double-check the intersection computation once more.

$\omega_A$: center $(0, -6)$, radius $12$. Equation: $x^2 + (y+6)^2 = 144$.
$\omega_B$: center $(3\sqrt3, 3)$, radius $12$. Equation: $(x - 3\sqrt3)^2 + (y-3)^2 = 144$.

Expand $\omega_A$: $x^2 + y^2 + 12y

Time is up. Stop thinking and write the final answer now.