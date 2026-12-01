Let me set up the problem. We have a convex equilateral hexagon $ABCDEF$ with all sides equal length, say $s$. All pairs of opposite sides are parallel: $AB \parallel DE$, $BC \parallel EF$, $CD \parallel FA$.

The triangle formed by extending $AB$, $CD$, $EF$ has side lengths 200, 240, 300.

Let me think about the angles. Since opposite sides are parallel, this is a hexagon with a special structure.

For a convex hexagon where opposite sides are parallel, the exterior angles come in pairs. Let me denote the interior angles at $A, B, C, D, E, F$ as $\alpha, \beta, \gamma, \delta, \epsilon, \phi$.

Since opposite sides are parallel: $AB \parallel DE$. The direction of $AB$ and $DE$ differ by 180°.

Let me use the concept of directions. Let's track the direction of each side as we go around.

Let the direction (angle) of side $AB$ be $\theta_1$. Then:
- $AB$: direction $\theta_1$
- $BC$: direction $\theta_2$
- $CD$: direction $\theta_3$
- $DE$: direction $\theta_4$
- $EF$: direction $\theta_5$
- $FA$: direction $\theta_6$

For a convex polygon traversed counterclockwise, each exterior angle is positive and they sum to 360°.

Opposite sides parallel: $AB \parallel DE$ means $\theta_4 = \theta_1 + 180°$. Similarly $\theta_5 = \theta_2 + 180°$, $\theta_6 = \theta_3 + 180°$.

The exterior angles: at vertex $B$, the turn from $AB$ to $BC$ is $\theta_2 - \theta_1$. Let me call the exterior angles $e_1, ..., e_6$ at vertices $A, B, C, D, E, F$.

Actually, let me reconsider. The turning at each vertex equals the exterior angle.

Going around: $\theta_1 \to \theta_2 \to \theta_3 \to \theta_4 \to \theta_5 \to \theta_6 \to \theta_1 + 360°$.

Turns: $e_B = \theta_2 - \theta_1$, $e_C = \theta_3 - \theta_2$, $e_D = \theta_4 - \theta_3$, $e_E = \theta_5 - \theta_4$, $e_F = \theta_6 - \theta_5$, $e_A = \theta_1 + 360° - \theta_6$.

Sum of turns = 360°. Good.

Now with $\theta_4 = \theta_1 + 180°$, $\theta_5 = \theta_2 + 180°$, $\theta_6 = \theta_3 + 180°$:

$e_C = \theta_3 - \theta_2$
$e_D = \theta_4 - \theta_3 = \theta_1 + 180° - \theta_3$
$e_E = \theta_5 - \theta_4 = \theta_2 + 180° - \theta_1 - 180° = \theta_2 - \theta_1 = e_B$

Interesting, $e_E = e_B$.

$e_F = \theta_6 - \theta_5 = \theta_3 + 180° - \theta_2 - 180° = \theta_3 - \theta_2 = e_C$.

$e_A = \theta_1 + 360° - \theta_6 = \theta_1 + 360° - \theta_3 - 180° = \theta_1 - \theta_3 + 180°$.

Hmm, and $e_D = \theta_1 + 180° - \theta_3 = e_A$. So $e_A = e_D$.

So we have $e_A = e_D$, $e_B = e_E$, $e_C = e_F$. The exterior angles at opposite vertices are equal. That makes sense by the parallel condition.

Now, the triangle formed by lines $AB$, $CD$, $EF$.

Let me think about this triangle. The three lines $AB$, $CD$, $EF$ form a triangle. Let me call the vertices of this triangle.

Line $AB$ and line $CD$ meet at some point. Line $CD$ and line $EF$ meet at another. Line $EF$ and line $AB$ meet at another.

The interior angles of this triangle are determined by the angles between the lines.

The angle between line $AB$ (direction $\theta_1$) and line $CD$ (direction $\theta_3$) is related to $\theta_3 - \theta_1$.

Let me think about the triangle's angles. The angle of the triangle at the intersection of lines $AB$ and $CD$ equals the angle between these lines (or its supplement).

Hmm, let me set up more concretely.

Actually, let me use a cleaner approach. Let's define the three directions of lines $AB$, $CD$, $EF$ as making the triangle. The angles of the triangle are the angles between pairs of these lines.

Let me denote the directions of $AB$, $CD$, $EF$ as $\theta_1$, $\theta_3$, $\theta_5$.

The triangle's angles: 
- At vertex where $AB$ meets $EF$: angle between lines with directions $\theta_1$ and $\theta_5$.
- At vertex where $AB$ meets $CD$: angle between $\theta_1$ and $\theta_3$.
- At vertex where $CD$ meets $EF$: angle between $\theta_3$ and $\theta_5$.

Now I need to relate these to the hexagon side lengths.

Let me think about the structure differently. Consider the equilateral hexagon with opposite sides parallel. This is like a "parallelogram-type" hexagon.

Actually, there's a nice way to think about this. Since opposite sides are parallel and all sides equal, we can think of the hexagon as obtained from a large triangle by cutting off corners.

Wait, that's exactly the setup! The triangle is formed by extending $AB$, $CD$, $EF$. The hexagon is this triangle with three corners cut off.

Let me reconsider. The hexagon $ABCDEF$. Sides $AB$, $CD$, $EF$ are extended to form a triangle. The other three sides $BC$, $DE$, $FA$ are the "cuts" at the corners.

So the triangle has the three lines $AB$, $CD$, $EF$ as its sides. The hexagon is inscribed such that:
- Side $AB$ is part of one side of the triangle.
- Side $CD$ is part of another side.
- Side $EF$ is part of the third side.
- The corners are cut by sides $BC$, $DE$, $FA$.

Let me set up. Let the triangle be $PQR$ where:
- $P$ is intersection of lines $AB$ and $EF$ (well, need to figure out configuration).

Hmm, let me think about which sides meet.

The hexagon is $A \to B \to C \to D \to E \to F \to A$.

Side $AB$, then $BC$, then $CD$, then $DE$, then $EF$, then $FA$.

Lines $AB$, $CD$, $EF$. 

Line $AB$ extended and line $CD$ extended: between them is side $BC$. So these two lines meet at a point beyond $B$ and $C$. Let's call it $P$. So $P$ is where ray from $B$ along $AB$ extended meets ray from $C$ along $DC$ extended.

Wait, let me be careful. $AB$ extended beyond $B$, and $DC$ extended beyond $C$ (i.e., $CD$ extended beyond $C$). These meet at point $P$.

Similarly, $CD$ extended beyond $D$ and $FE$ extended beyond $E$ meet at point $Q$.

And $EF$ extended beyond $F$ and $BA$ extended beyond $A$ meet at point $R$.

So triangle $PQR$ where $P$ is near side $BC$, $Q$ near side $DE$, $R$ near side $FA$.

The triangle $PQR$:
- Side $PQ$ is along line $CD$ (from $P$ through $C, D$ to $Q$).

Wait let me re-examine. $P$ is intersection of line $AB$ and line $CD$. $Q$ is intersection of line $CD$ and line $EF$. So both $P$ and $Q$ are on line $CD$. So side $PQ$ is along line $CD$. Good.

- $Q$ is on line $CD$ and line $EF$. $R$ is on line $EF$ and line $AB$. So side $QR$ is along line $EF$.
- $R$ is on line $AB$ and line $EF$. $P$ is on line $AB$ and line $CD$. So side $RP$ is along line $AB$.

Great, so:
- Side $RP$ (or $PR$) is along line $AB$, length = $RP$.
- Side $PQ$ is along line $CD$.
- Side $QR$ is along line $EF$.

Now, on line $AB$ (side $PR$ of triangle): we have points $R$, $A$, $B$, $P$ in some order. Since $R$ is where $BA$ extended meets $EF$, and $P$ is where $AB$ extended meets $CD$. So going along line $AB$ from $R$: we hit $A$ first (since $R$ is beyond $A$), then $B$, then $P$ (beyond $B$). So order is $R, A, B, P$.

Length $PR = RA + AB + BP$.

Now $RA$ is part of triangle corner at $R$. At corner $R$, we have the triangle's vertex, and the cut $FA$ creates triangle $RAF$ or similar.

Hmm wait. Let me reconsider. At corner $R$ (intersection of lines $AB$ and $EF$), the hexagon's vertex $A$ is on line $AB$ and vertex $F$ is on line $EF$, and they're connected by side $FA$. So triangle $RAF$ (with $R$, $A$, $F$) is cut from the corner.

Similarly at corner $P$: triangle $PBC$ cut, with $B$ on line $AB$, $C$ on line $CD$, side $BC$.

At corner $Q$: triangle $QDE$ cut, with $D$ on line $CD$, $E$ on line $EF$, side $DE$.

Now let's figure out the angles of the triangle and the cut triangles.

The interior angles of triangle $PQR$ at $P$, $Q$, $R$.

At $R$: angle between lines $AB$ and $EF$. 
At $P$: angle between lines $AB$ and $CD$.
At $Q$: angle between lines $CD$ and $EF$.

Now the cut triangles. Triangle $RAF$ at corner $R$: it has angle $R$ (same as triangle's angle at $R$). The other two angles: at $A$ (angle $RAF$) and at $F$ (angle $RFA$).

Since the hexagon is convex, and $FA$ is the cut... The angle $RAF$ is the supplement of the hexagon's interior angle at $A$? Let me think.

Interior angle at $A$ of hexagon is angle $FAB$. Point $R$ is on line $AB$ extended beyond $A$. So angle $RAF + $ angle $FAB = 180°$ (angles on a line). So angle $RAF = 180° - \alpha$ where $\alpha$ is interior angle at $A$.

Hmm, this is getting complex. Let me use the exterior angle approach.

Actually, let's use the cut triangles and the fact that all hexagon sides are equal.

Consider triangle $PBC$ at corner $P$. Angle at $P$ is the triangle's angle, call it $p$. The angle at $B$ (angle $PBC$) is $180° - \beta$ (supplement of interior angle $\beta$ at $B$, since $P$ is on line $AB$ extended beyond $B$). Wait, angle $ABC = \beta$ interior. $P$ is beyond $B$ on line $AB$. So angle $PBC = 180° - \beta$. Similarly angle $PCB = 180° - \gamma$.

Then angle at $P$ = $p = 180° - (180° - \beta) - (180° - \gamma) = \beta + \gamma - 180°$.

Hmm interesting.

For an equilateral hexagon with opposite sides parallel, we established exterior angles: $e_A = e_D$, $e_B = e_E$, $e_C = e_F$, and they sum to 360°. Interior angle $= 180° - $ exterior angle.

$\alpha = 180° - e_A$, $\beta = 180° - e_B$, etc.

$p = \beta + \gamma - 180° = (180° - e_B) + (180° - e_C) - 180° = 180° - e_B - e_C$.

Hmm, let me reconsider using exterior angles of the triangle.

Actually, let me just directly compute the triangle's angles in terms of the hexagon's turning.

The triangle's angle at $P$ (between lines $AB$ and $CD$): As we traverse the hexagon, at $B$ we turn by exterior angle $e_B$, at $C$ we turn by $e_C$. The direction changes from $\theta_1$ (line $AB$) to $\theta_2$ at $B$ to $\theta_3$ (line $CD$) at $C$. Total turn from line $AB$ to line $CD$ is $e_B + e_C$. 

The angle between two lines whose directions differ by $\theta_3 - \theta_1 = e_B + e_C$... The angle between the lines is $\min(\theta_3 - \theta_1, 180° - (\theta_3-\theta_1))$. But for the triangle interior angle, we need to be careful.

Hmm, let me reconsider. The turn from direction $\theta_1$ to $\theta_3$ is $e_B + e_C$. For the triangle, the interior angle at $P$ equals... 

Let me just think about it as: the exterior angle of the triangle at $P$ relates to the change in direction.

Actually here's a cleaner way. Consider triangle $PQR$. Going around triangle $PQR$ (say counterclockwise), the exterior angles sum to 360°, each interior + exterior = 180°.

Let me reconsider using the cut triangles which is cleaner.

In triangle $PBC$: all sides. $BC = s$ (hexagon side). Angles: at $P$ = $p$, at $B$ = $180° - \beta$, at $C$ = $180° - \gamma$.

Wait, but I should double check whether angle at $B$ in triangle $PBC$ is $180° - \beta$. 

The hexagon interior angle at $B$ is $\angle ABC = \beta$. Points: $A$, $B$, $C$ consecutive. $P$ is on ray from $A$ through $B$ extended beyond $B$. So $A$, $B$, $P$ colinear with $B$ between $A$ and $P$. Then $\angle PBC = 180° - \angle ABC = 180° - \beta$. Yes.

By law of sines in triangle $PBC$:
$\frac{BC}{\sin p} = \frac{BP}{\sin(180° - \gamma)} = \frac{PC}{\sin(180° - \beta)}$

$\frac{s}{\sin p} = \frac{BP}{\sin \gamma} = \frac{PC}{\sin \beta}$

So $BP = \frac{s \sin \gamma}{\sin p}$, $PC = \frac{s \sin \beta}{\sin p}$.

Now the triangle's sides:
$PR$ (along line $AB$) = $RA + AB + BP = RA + s + BP$.
$PQ$ (along line $CD$) = $PC + CD + DQ = PC + s + DQ$.
$QR$ (along line $EF$) = $QE + EF + FR = QE + s + FR$.

And I need $RA$, $DQ$, $QE$, $FR$ from the other cut triangles.

By symmetry of the configuration (all cut triangles similar structure):

Triangle $RAF$ at corner $R$ (angle $r$): $FA = s$. Angles at $A$ = $180° - \alpha$, at $F$ = $180° - \phi$.
$\frac{s}{\sin r} = \frac{RA}{\sin(180° - \phi)} = \frac{RF}{\sin(180° - \alpha)} = \frac{RA}{\sin\phi} = \frac{RF}{\sin\alpha}$.
So $RA = \frac{s \sin \phi}{\sin r}$, $RF = \frac{s \sin \alpha}{\sin r}$.

Triangle $QDE$ at corner $Q$ (angle $q$): $DE = s$. Angles at $D$ = $180° - \delta$, at $E$ = $180° - \epsilon$.
$DQ = \frac{s \sin \epsilon}{\sin q}$, $QE = \frac{s \sin \delta}{\sin q}$.

Now, the triangle's angles $p, q, r$. Let me compute them.

$p = \beta + \gamma - 180°$ (computed earlier). Let me double-check: in triangle $PBC$, angles sum to 180: $p + (180 - \beta) + (180 - \gamma) = 180 \Rightarrow p = \beta + \gamma - 180$. Yes.

Similarly $q = \delta + \epsilon - 180$, $r = \phi + \alpha - 180$.

Now for equilateral hexagon with opposite sides parallel: interior angles at opposite vertices equal: $\alpha = \delta$, $\beta = \epsilon$, $\gamma = \phi$.

So:
$p = \beta + \gamma - 180$
$q = \alpha + \beta - 180$ (since $\delta = \alpha$, $\epsilon = \beta$)
$r = \gamma + \alpha - 180$ (since $\phi = \gamma$, $\alpha = \alpha$)

And $\alpha + \beta + \gamma + \delta + \epsilon + \phi = 720°$ (sum of interior angles of hexagon = $(6-2) \times 180 = 720$). With opposite equal: $2(\alpha + \beta + \gamma) = 720$, so $\alpha + \beta + \gamma = 360°$.

Then:
$p + q + r = (\beta + \gamma - 180) + (\alpha + \beta - 180) + (\gamma + \alpha - 180) = 2(\alpha + \beta + \gamma) - 540 = 720 - 540 = 180$. 

So $p + q + r = 180°$. Good, consistent with triangle angles.

Now let's express things. Let me define $p, q, r$ as the triangle's angles. We have:
$p = \beta + \gamma - 180$
$q = \alpha + \beta - 180$
$r = \gamma + \alpha - 180$

From these: 
$p - q = \gamma - \alpha$
$p - r = \beta - \alpha$
etc.

Also $\alpha = 180 + q - ... $hmm let me solve. Adding all: $p+q+r = 2(\alpha+\beta+\gamma) - 540 = 180$. Consistent.

Let me solve for $\alpha, \beta, \gamma$:
$p = \beta + \gamma - 180$, and $\alpha + \beta + \gamma = 360$, so $\beta + \gamma = 360 - \alpha$. Thus $p = 360 - \alpha - 180 = 180 - \alpha$. So $\alpha = 180 - p$.
Similarly $\beta = 180 - q$, $\gamma = 180 - r$.

Check: $\alpha + \beta + \gamma = 540 - (p+q+r) = 540 - 180 = 360$. 

So the interior angles of the hexagon are $\alpha = 180 - p$, $\beta = 180 - q$, $\gamma = 180 - r$, and $\delta = \alpha$, $\epsilon = \beta$, $\phi = \gamma$.

Now let's compute the triangle's side lengths in terms of $s$ and the angles.

Triangle sides:
$PR = RA + s + BP$
$PQ = PC + s + DQ$
$QR = QE + s + FR$

Recall:
$BP = \frac{s \sin \gamma}{\sin p}$
$PC = \frac{s \sin \beta}{\sin p}$
$RA = \frac{s \sin \phi}{\sin r} = \frac{s \sin \gamma}{\sin r}$ (since $\phi = \gamma$)
$RF = \frac{s \sin \alpha}{\sin r}$
$DQ = \frac{s \sin \epsilon}{\sin q} = \frac{s \sin \beta}{\sin q}$ (since $\epsilon = \beta$)
$QE = \frac{s \sin \delta}{\sin q} = \frac{s \sin \alpha}{\sin q}$ (since $\delta = \alpha$)

So:
$PR = \frac{s \sin \gamma}{\sin r} + s + \frac{s \sin \gamma}{\sin p} = s\left(1 + \sin\gamma\left(\frac{1}{\sin r} + \frac{1}{\sin p}\right)\right)$

$PQ = \frac{s\sin\beta}{\sin p} + s + \frac{s\sin\beta}{\sin q} = s\left(1 + \sin\beta\left(\frac{1}{\sin p} + \frac{1}{\sin q}\right)\right)$

$QR = \frac{s\sin\alpha}{\sin q} + s + \frac{s\sin\alpha}{\sin r} = s\left(1 + \sin\alpha\left(\frac{1}{\sin q} + \frac{1}{\sin r}\right)\right)$

Now, $\alpha = 180 - p$ so $\sin\alpha = \sin p$. Similarly $\sin\beta = \sin q$, $\sin\gamma = \sin r$.

Substitute:
$PR = s\left(1 + \sin r\left(\frac{1}{\sin r} + \frac{1}{\sin p}\right)\right) = s\left(1 + 1 + \frac{\sin r}{\sin p}\right) = s\left(2 + \frac{\sin r}{\sin p}\right)$

$PQ = s\left(1 + \sin q\left(\frac{1}{\sin p} + \frac{1}{\sin q}\right)\right) = s\left(1 + \frac{\sin q}{\sin p} + 1\right) = s\left(2 + \frac{\sin q}{\sin p}\right)$

$QR = s\left(1 + \sin p\left(\frac{1}{\sin q} + \frac{1}{\sin r}\right)\right) = s\left(1 + \frac{\sin p}{\sin q} + \frac{\sin p}{\sin r}\right)$

Hmm wait, let me redo $QR$. $\sin \alpha = \sin p$. So $QR = s(1 + \sin p (\frac{1}{\sin q} + \frac{1}{\sin r}))$.

Hmm, that doesn't look symmetric with the others. Let me recompute.

Wait, I think I mismatched which sides. Let me recompute each carefully.

$PR$ is along line $AB$. It consists of $RA$ (from corner $R$'s triangle $RAF$) + $AB$ (= s) + $BP$ (from corner $P$'s triangle $PBC$).

$RA = \frac{s \sin \phi}{\sin r}$. $\phi = \gamma$, so $\sin\phi = \sin\gamma = \sin r$. So $RA = \frac{s \sin r}{\sin r} = s$.

Oh nice! $RA = s$.

Wait let me double check. In triangle $RAF$, $\frac{s}{\sin r} = \frac{RA}{\sin \phi}$. So $RA = \frac{s \sin \phi}{\sin r} = \frac{s \sin \gamma}{\sin r} = \frac{s \sin r}{\sin r} = s$. Yes, $RA = s$.

Hmm interesting. Let me recompute $BP$. In triangle $PBC$, $\frac{s}{\sin p} = \frac{BP}{\sin \gamma}$. So $BP = \frac{s \sin\gamma}{\sin p} = \frac{s \sin r}{\sin p}$.

So $PR = RA + s + BP = s + s + \frac{s\sin r}{\sin p} = 2s + \frac{s \sin r}{\sin p} = s(2 + \frac{\sin r}{\sin p})$.

OK same as before.

$PQ$ along line $CD$: $PC + CD + DQ$. 
$PC = \frac{s \sin\beta}{\sin p} = \frac{s \sin q}{\sin p}$.
$DQ = \frac{s \sin \epsilon}{\sin q} = \frac{s \sin \beta}{\sin q} = \frac{s \sin q}{\sin q} = s$.
So $PQ = \frac{s\sin q}{\sin p} + s + s = s(2 + \frac{\sin q}{\sin p})$.

$QR$ along line $EF$: $QE + EF + FR$.
$QE = \frac{s \sin \delta}{\sin q} = \frac{s \sin \alpha}{\sin q} = \frac{s \sin p}{\sin q}$.
$FR = \frac{s \sin \alpha}{\sin r} = \frac{s \sin p}{\sin r}$.
So $QR = \frac{s\sin p}{\sin q} + s + \frac{s \sin p}{\sin r} = s(1 + \sin p(\frac{1}{\sin q} + \frac{1}{\sin r}))$.

Hmm, so the three sides are:
$PR = s(2 + \frac{\sin r}{\sin p})$
$PQ = s(2 + \frac{\sin q}{\sin p})$
$QR = s(1 + \frac{\sin p}{\sin q} + \frac{\sin p}{\sin r})$

Let me verify these are consistent by checking ratios. Let $a = \sin p$, $b = \sin q$, $c = \sin r$.

$PR = s(2 + c/a) = s(2a + c)/a$
$PQ = s(2 + b/a) = s(2a + b)/a$
$QR = s(1 + b... )$. Wait, $QR = s(1 + a/b + a/c) = s(bc + ac + ab)/(bc)$.

Hmm, let me recompute $QR$: $1 + \frac{a}{b} + \frac{a}{c} = \frac{bc + ac + ab}{bc}$. So $QR = s \cdot \frac{ab + bc + ca}{bc}$.

And $PR = s \cdot \frac{2a + c}{a}$, $PQ = s \cdot \frac{2a + b}{a}$.

Hmm, these don't look symmetric. Let me re-examine. There might be an error in identifying which cut triangles contribute to which side.

Let me redo this very carefully with a clear picture.

Hexagon $ABCDEF$ in order. Let me place it. The sides are $AB, BC, CD, DE, EF, FA$.

We extend $AB$, $CD$, $EF$ to form a triangle.

Adjacent sides to $AB$: $FA$ and $BC$.
Adjacent sides to $CD$: $BC$ and $DE$.
Adjacent sides to $EF$: $DE$ and $FA$.

The line $AB$ and line $CD$: they're separated by side $BC$. Extending $AB$ beyond $B$ and $CD$ beyond $C$, they meet at $P$.

The line $CD$ and line $EF$: separated by side $DE$. Extending $CD$ beyond $D$ and $EF$ beyond $E$, they meet at $Q$.

The line $EF$ and line $AB$: separated by side $FA$. Extending $EF$ beyond $F$ and $AB$ beyond $A$, they meet at $R$.

So:
- $P$ = intersection of lines $AB$ and $CD$.
- $Q$ = intersection of lines $CD$ and $EF$.
- $R$ = intersection of lines $EF$ and $AB$.

Triangle $PQR$.

Side of triangle on line $AB$: between $R$ and $P$ (both on line $AB$). This side is $RP$.
Side on line $CD$: between $P$ and $Q$. This is $PQ$.
Side on line $EF$: between $Q$ and $R$. This is $QR$.

On line $AB$: order of points. $R$ is beyond $A$ (since $R$ is intersection with $EF$ extended beyond $F$... wait, $R$ is where $AB$ extended beyond $A$ meets $EF$ extended beyond $F$). So on line $AB$, going from $R$: $R, A, B, P$. So $RP = RA + AB + BP$. ✓.

On line $CD$: $P$ is beyond $C$ (intersection with $AB$ extended beyond $B$), $Q$ is beyond $D$ (intersection with $EF$ extended beyond $E$). Order: $P, C, D, Q$. So $PQ = PC + CD + DQ$. ✓.

On line $EF$: $Q$ is beyond $E$, $R$ is beyond $F$. Order: $Q, E, F, R$. So $QR = QE + EF + FR$. ✓.

Now the cut triangles:
- At $P$: triangle $PBC$ with the hexagon side $BC$. Vertices $P, B, C$.
- At $Q$: triangle $QDE$ with side $DE$. Vertices $Q, D, E$.
- At $R$: triangle $RAF$ with side $FA$. Vertices $R, A, F$.

Angles:
Triangle $PBC$: angle at $P$ = $p$ (interior angle of big triangle at $P$). Angle at $B$ = angle $PBC$. Since $A, B, P$ colinear (P beyond B), angle $PBC = 180° - \angle ABC = 180° - \beta$. Angle at $C$ = angle $PCB = 180° - \angle BCD = 180° - \gamma$.

Triangle $QDE$: angle at $Q$ = $q$. Angle at $D$ = angle $QDE$. $C, D, Q$ colinear (Q beyond D), so angle $QDE = 180° - \angle CDE = 180° - \delta$. Angle at $E$ = angle $QED = 180° - \angle DEF = 180° - \epsilon$.

Triangle $RAF$: angle at $R$ = $r$. Angle at $A$ = angle $RAF$. $B, A, R$ colinear (R beyond A), so angle $RAF = 180° - \angle FAB = 180° - \alpha$. Angle at $F$ = angle $RFA = 180° - \angle EFA = 180° - \phi$.

Law of sines:
Triangle $PBC$: $\frac{BC}{\sin p} = \frac{BP}{\sin(\angle PCB)} = \frac{PC}{\sin(\angle PBC)}$.
$\frac{s}{\sin p} = \frac{BP}{\sin(180° - \gamma)} = \frac{PC}{\sin(180° - \beta)}$.
$BP = \frac{s \sin \gamma}{\sin p}$, $PC = \frac{s \sin \beta}{\sin p}$. ✓ (matches before)

Triangle $QDE$: $\frac{DE}{\sin q} = \frac{DQ}{\sin(\angle QED)} = \frac{EQ}{\sin(\angle QDE)}$.
$\frac{s}{\sin q} = \frac{DQ}{\sin(180° - \epsilon)} = \frac{EQ}{\sin(180° - \delta)}$.
$DQ = \frac{s \sin \epsilon}{\sin q}$, $EQ = \frac{s \sin \delta}{\sin q}$. ✓

Triangle $RAF$: $\frac{FA}{\sin r} = \frac{RA}{\sin(\angle RFA)} = \frac{RF}{\sin(\angle RAF)}$.
$\frac{s}{\sin r} = \frac{RA}{\sin(180° - \phi)} = \frac{RF}{\sin(180° - \alpha)}$.
$RA = \frac{s \sin \phi}{\sin r}$, $RF = \frac{s \sin \alpha}{\sin r}$. ✓

Now using $\alpha = \delta$, $\beta = \epsilon$, $\gamma = \phi$ and $\sin\alpha = \sin p$ (since $\alpha = 180 - p$), etc.

$\sin\alpha = \sin(180° - p) = \sin p$. ✓
$\sin\beta = \sin q$, $\sin\gamma = \sin r$, $\sin\delta = \sin p$, $\sin\epsilon = \sin q$, $\sin\phi = \sin r$.

Now:
$BP = \frac{s \sin \gamma}{\sin p} = \frac{s \sin r}{\sin p}$
$PC = \frac{s \sin \beta}{\sin p} = \frac{s \sin q}{\sin p}$
$DQ = \frac{s \sin \epsilon}{\sin q} = \frac{s \sin q}{\sin q} = s$
$EQ = \frac{s \sin \delta}{\sin q} = \frac{s \sin p}{\sin q}$
$RA = \frac{s \sin \phi}{\sin r} = \frac{s \sin r}{\sin r} = s$
$RF = \frac{s \sin \alpha}{\sin r} = \frac{s \sin p}{\sin r}$

So:
$RP = RA + AB + BP = s + s + \frac{s \sin r}{\sin p} = s\left(2 + \frac{\sin r}{\sin p}\right)$
$PQ = PC + CD + DQ = \frac{s\sin q}{\sin p} + s + s = s\left(2 + \frac{\sin q}{\sin p}\right)$
$QR = QE + EF + FR = \frac{s \sin p}{\sin q} + s + \frac{s \sin p}{\sin r} = s\left(1 + \sin p\left(\frac{1}{\sin q} + \frac{1}{\sin r}\right)\right)$

Hmm, so $RP$ and $PQ$ both have the form $s(2 + \text{something}/\sin p)$, but $QR$ is different. This asymmetry suggests I mislabeled. Let me reconsider.

Oh I see the issue. The three sides of the triangle correspond to lines $AB$, $CD$, $EF$. Each side of the triangle is "cut" at both ends by two cut-triangles. But the "middle" segment is the hexagon side itself, and the two end segments come from the corner triangles.

For side $RP$ (line $AB$): ends are cut by triangle at $R$ (giving $RA$) and triangle at $P$ (giving $BP$).
For side $PQ$ (line $CD$): ends cut by triangle at $P$ (giving $PC$) and triangle at $Q$ (giving $DQ$).
For side $QR$ (line $EF$): ends cut by triangle at $Q$ (giving $EQ$) and triangle at $R$ (giving $FR$).

Now, the corner triangles:
- Triangle at $P$ (angle $p$): involves hexagon vertices $B$ (on line $AB$) and $C$ (on line $CD$). It contributes $BP$ to side $RP$ and $PC$ to side $PQ$.
- Triangle at $Q$ (angle $q$): involves $D$ (on line $CD$) and $E$ (on line $EF$). Contributes $DQ$ to side $PQ$ and $EQ$ to side $QR$.
- Triangle at $R$ (angle $r$): involves $F$ (on line $EF$) and $A$ (on line $AB$). Contributes $FR$ to side $QR$ and $RA$ to side $RP$.

So:
Side $RP$ (= on line $AB$) = $RA + s + BP$ where $RA$ from triangle $R$, $BP$ from triangle $P$.
Side $PQ$ (= on line $CD$) = $PC + s + DQ$ where $PC$ from triangle $P$, $DQ$ from triangle $Q$.
Side $QR$ (= on line $EF$) = $EQ + s + FR$ where $EQ$ from triangle $Q$, $FR$ from triangle $R$.

Now let me recompute using law of sines properly.

Triangle $P$ (angle $p$), with the two base angles at $B$ and $C$:
- $BP$ is opposite to angle at $C$ (which is $180 - \gamma$). So $BP = \frac{s \sin(180 - \gamma)}{\sin p} = \frac{s \sin \gamma}{\sin p}$.
- $PC$ is opposite to angle at $B$ (which is $180 - \beta$). So $PC = \frac{s \sin \beta}{\sin p}$.

Triangle $Q$ (angle $q$), base angles at $D$ ($180 - \delta$) and $E$ ($180 - \epsilon$):
- $DQ$ opposite angle at $E$ ($180 - \epsilon$): $DQ = \frac{s \sin \epsilon}{\sin q}$.
- $EQ$ opposite angle at $D$ ($180 - \delta$): $EQ = \frac{s \sin \delta}{\sin q}$.

Triangle $R$ (angle $r$), base angles at $F$ ($180 - \phi$) and $A$ ($180 - \alpha$):
- $FR$ opposite angle at $A$ ($180 - \alpha$): $FR = \frac{s \sin \alpha}{\sin r}$.
- $RA$ opposite angle at $F$ ($180 - \phi$): $RA = \frac{s \sin \phi}{\sin r}$.

OK this matches what I had. Now substitute $\sin\alpha = \sin p, \sin\beta = \sin q, \sin\gamma = \sin r, \sin\delta = \sin p, \sin\epsilon = \sin q, \sin\phi = \sin r$:

$BP = \frac{s \sin r}{\sin p}$
$PC = \frac{s \sin q}{\sin p}$
$DQ = \frac{s \sin q}{\sin q} = s$
$EQ = \frac{s \sin p}{\sin q}$
$FR = \frac{s \sin p}{\sin r}$
$RA = \frac{s \sin r}{\sin r} = s$

So:
$RP = RA + s + BP = s + s + \frac{s\sin r}{\sin p} = s(2 + \frac{\sin r}{\sin p})$
$PQ = PC + s + DQ = \frac{s \sin q}{\sin p} + s + s = s(2 + \frac{\sin q}{\sin p})$
$QR = EQ + s + FR = \frac{s \sin p}{\sin q} + s + \frac{s \sin p}{\sin r} = s(1 + \frac{\sin p}{\sin q} + \frac{\sin p}{\sin r})$

Hmm, so we have an asymmetry. Let me sanity check with the law of sines on the big triangle. In triangle $PQR$, by law of sines, $\frac{RP}{\sin Q} = \frac{PQ}{\sin R} = \frac{QR}{\sin P}$ where $P, Q, R$ are the angles at those vertices. Angle at $P$ is $p$, at $Q$ is $q$, at $R$ is $r$.

So $\frac{RP}{\sin q} = \frac{PQ}{\sin r} = \frac{QR}{\sin p}$.

Let me check: $RP = s(2 + \sin r/\sin p)$. $\frac{RP}{\sin q} = \frac{s(2 + \sin r/\sin p)}{\sin q} = \frac{s(2\sin p + \sin r)}{\sin p \sin q}$.

$PQ = s(2 + \sin q/\sin p)$. $\frac{PQ}{\sin r} = \frac{s(2 \sin p + \sin q)}{\sin p \sin r}$.

For these to be equal: $\frac{2\sin p + \sin r}{\sin q} = \frac{2 \sin p + \sin q}{\sin r}$, i.e., $(2\sin p + \sin r)\sin r = (2 \sin p + \sin q)\sin q$. That's $2 \sin p \sin r + \sin^2 r = 2 \sin p \sin q + \sin^2 q$. This is not generally true. So I have an error somewhere.

Let me reconsider. Maybe the issue is that $DQ = s$ and $RA = s$ but $PC, BP, EQ, FR$ are different, and the asymmetry is real but I mismatched the law of sines check. Let me recompute the law of sines check more carefully.

Actually wait. I wonder if I have the wrong relationship $\alpha = 180 - p$. Let me re-derive.

We have interior angles $\alpha, \beta, \gamma, \delta, \epsilon, \phi$ at $A, B, C, D, E, F$.

Triangle angle at $P$: In triangle $PBC$, $p + (180 - \beta) + (180 - \gamma) = 180$, so $p = \beta + \gamma - 180$.

With $\alpha + \beta + \gamma = 360$ (derived from sum of interior angles = 720 and opposite equal), we get $\beta + \gamma = 360 - \alpha$, so $p = 360 - \alpha - 180 = 180 - \alpha$. So $\alpha = 180 - p$. ✓.

Hmm, so $\sin \alpha = \sin p$. That's right.

Let me reconsider whether the big triangle's angles are indeed $p, q, r$ at $P, Q, R$. The angle at $P$ in triangle $PQR$ is the angle $\angle RPQ$, which is the angle between lines $PR$ (line $AB$) and $PQ$ (line $CD$). In triangle $PBC$, the angle at $P$ is $\angle BP C$ = angle between $PB$ (part of line $AB$) and $PC$ (part of line $CD$). Since $R$ is on line $AB$ on the other side of $P$... wait, is $R$ on the same ray as $B$ from $P$, or opposite?

$P$ is on line $AB$. Points on line $AB$: $R, A, B, P$ in order. So from $P$, the direction to $B$ is towards $A$ and $R$. And $R$ is further along. So ray $PB$ and ray $PR$ are the same ray (both go from $P$ towards $A$, $R$). Good, so $\angle RPQ = \angle CPB$ (same angle). So angle at $P$ in big triangle = angle at $P$ in triangle $PBC$ = $p$. ✓.

OK so the angles are right. Let me recompute the law of sines check. Maybe I made an arithmetic error.

$\frac{RP}{\sin(\angle Q)} = \frac{PQ}{\sin(\angle R)} = \frac{QR}{\sin(\angle P)}$

$\angle P = p$, $\angle Q = q$, $\angle R = r$.

$RP = s(2 + \frac{\sin r}{\sin p})$. This is the side opposite to angle $Q = q$. ✓ (side $RP$ connects $R$ and $P$, opposite vertex $Q$).

$PQ = s(2 + \frac{\sin q}{\sin p})$. Side $PQ$ opposite vertex $R$, angle $r$. ✓.

$QR = s(1 + \frac{\sin p}{\sin q} + \frac{\sin p}{\sin r})$. Side $QR$ opposite vertex $P$, angle $p$. ✓.

Law of sines: $\frac{RP}{\sin q} = \frac{PQ}{\sin r} = \frac{QR}{\sin p}$.

$\frac{RP}{\sin q} = \frac{s(2 + \sin r/\sin p)}{\sin q} = \frac{s(2 \sin p + \sin r)}{\sin p \sin q}$.

$\frac{PQ}{\sin r} = \frac{s(2 + \sin q/\sin p)}{\sin r} = \frac{s(2\sin p + \sin q)}{\sin p \sin r}$.

$\frac{QR}{\sin p} = \frac{s(1 + \sin p/\sin q + \sin p/\sin r)}{\sin p} = \frac{s}{\sin p} \cdot \frac{\sin q \sin r + \sin p \sin r + \sin p \sin q}{\sin q \sin r}$
$= \frac{s(\sin q \sin r + \sin p \sin r + \sin p \sin q)}{\sin p \sin q \sin r}$.

For consistency, all three should be equal. Let me put them over common denominator $\sin p \sin q \sin r$:

$\frac{RP}{\sin q} = \frac{s(2\sin p + \sin r) \sin r}{\sin p \sin q \sin r}$
$\frac{PQ}{\sin r} = \frac{s(2\sin p + \sin q)\sin q}{\sin p \sin q \sin r}$
$\frac{QR}{\sin p} = \frac{s(\sin q \sin r + \sin p \sin r + \sin p \sin q)}{\sin p \sin q \sin r}$

So we need:
$(2\sin p + \sin r)\sin r = (2\sin p + \sin q)\sin q = \sin q \sin r + \sin p \sin r + \sin p \sin q$

First: $(2\sin p + \sin r)\sin r = 2\sin p \sin r + \sin^2 r$.
Second: $(2\sin p + \sin q)\sin q = 2 \sin p \sin q + \sin^2 q$.
Third: $\sin q \sin r + \sin p \sin r + \sin p \sin q$.

Setting first = third: $2 \sin p \sin r + \sin^2 r = \sin q \sin r + \sin p \sin r + \sin p \sin q$
$\Rightarrow \sin p \sin r + \sin^2 r = \sin q \sin r + \sin p \sin q$
$\Rightarrow \sin r(\sin p + \sin r) = \sin q(\sin r + \sin p)$
$\Rightarrow \sin r = \sin q$.

That would require $q = r$, which is not general. So there's definitely an error.

Let me recheck. I think the error is in assuming the middle segment of each triangle side equals $s$ and that the structure is as I described. Let me reconsider.

Oh wait. I think the issue is the identification of which hexagon side is the "middle" of each triangle side. Let me reconsider.

Actually, wait. Let me reconsider the problem. The three lines $AB$, $CD$, $EF$ form the triangle. Each line contains one full side of the hexagon ($AB$, $CD$, $EF$ respectively) plus extensions to the triangle's vertices.

For line $AB$: it contains side $AB$. The extensions go beyond $A$ (to $R$) and beyond $B$ (to $P$). So the segment $RP$ on line $AB$ contains $A$ and $B$. $RP = RA + AB + BP$. ✓. $AB = s$. ✓.

So the middle segment is $s$. That seems right.

Hmm, but the law of sines check fails. Let me reconsider whether all three "middle" segments are $s$. Yes, $AB = CD = EF = s$ since equilateral. So each triangle side has middle segment $s$. That's right.

Let me recompute $DQ$ and $RA$. 

Actually, wait. I need to double-check the law of sines in the corner triangles. Let me redo triangle $QDE$.

Triangle $QDE$ has vertices $Q$ (triangle corner), $D$, $E$. $D$ is on line $CD$, $E$ is on line $EF$. Side $DE = s$ is the hexagon side. Angle at $Q$ is $q$. 

The angle at $D$ in triangle $QDE$ is $\angle QDE$. Now $C, D, Q$ are colinear (on line $CD$, with $Q$ beyond $D$). The hexagon interior angle at $D$ is $\angle CDE = \delta$. So $\angle QDE = 180° - \delta$ (since $Q$ is on opposite ray from $C$). ✓.

The angle at $E$ is $\angle QED$. $D, E, Q$... wait, is $Q$ beyond $E$ on line $EF$? $Q$ is intersection of line $CD$ and line $EF$. We said extend $CD$ beyond $D$ and $EF$ beyond $E$. So yes $Q$ is beyond $E$ on line $EF$. So $F, E, Q$ colinear? Line $EF$ has points $E$ and $F$. $Q$ is beyond $E

Time is up. Stop thinking and write the final answer now.