Let me set up the problem carefully.

We have a convex equilateral hexagon $ABCDEF$ with all sides equal length $s$. All pairs of opposite sides are parallel:
- $AB \parallel DE$
- $BC \parallel EF$
- $CD \parallel FA$

The triangle formed by extending $AB$, $CD$, $EF$ has sides 200, 240, 300.

Let me think about the angles. Since opposite sides are parallel, the hexagon has the property that each pair of opposite sides is parallel.

For a hexagon with vertices going counterclockwise, the exterior angles sum to 360°.

Let me denote the directions of the sides. Since opposite sides are parallel (and pointing in opposite directions as we traverse), let me set up direction angles.

Let the direction of $AB$ be at angle $\theta_1$. Then $DE$ is at angle $\theta_1 + 180°$ (opposite direction when traversing).

Actually, let me think about the exterior angles.

Let's say the hexagon has vertices $A, B, C, D, E, F$ in counterclockwise order.

The sides are:
- $AB$
- $BC$
- $CD$
- $DE$
- $EF$
- $FA$

Each side has length $s$.

Since opposite sides are parallel:
- $AB \parallel ED$ (i.e., $DE$ reversed)
- $BC \parallel FE$ (i.e., $EF$ reversed)
- $CD \parallel AF$ (i.e., $FA$ reversed)

Let me define the direction angles (bearing) of each side.

Let direction of $AB$ = $\alpha$.
Since $BC$ turns by exterior angle, etc.

Let me use the fact that the sum of exterior angles is 360°.

Let the exterior angles be $e_1, e_2, e_3, e_4, e_5, e_6$ at vertices $A, B, C, D, E, F$ respectively.

Direction of $AB$: $\alpha_1 = 0$ (say).
Direction of $BC$: $\alpha_2 = \alpha_1 + e_1$.
Direction of $CD$: $\alpha_3 = \alpha_2 + e_2$.
Direction of $DE$: $\alpha_4 = \alpha_3 + e_3$.
Direction of $EF$: $\alpha_5 = \alpha_4 + e_4$.
Direction of $FA$: $\alpha_6 = \alpha_5 + e_5$.
After $FA$, we turn by $e_6$ to get back to direction of $AB$: $\alpha_1 = \alpha_6 + e_6 = 360°$ (mod 360°).

So $e_1 + e_2 + e_3 + e_4 + e_5 + e_6 = 360°$.

Opposite sides parallel means directions differ by 180°:
- $AB$ and $DE$: $\alpha_4 = \alpha_1 + 180°$.
- $BC$ and $EF$: $\alpha_5 = \alpha_2 + 180°$.
- $CD$ and $FA$: $\alpha_6 = \alpha_3 + 180°$.

From $\alpha_4 = \alpha_1 + 180°$:
$\alpha_1 + e_1 + e_2 + e_3 = 180°$
So $e_1 + e_2 + e_3 = 180°$.

From $\alpha_5 = \alpha_2 + 180°$:
$\alpha_2 + e_2 + e_3 + e_4 = \alpha_2 + 180°$
So $e_2 + e_3 + e_4 = 180°$.

From $\alpha_6 = \alpha_3 + 180°$:
$\alpha_3 + e_3 + e_4 + e_5 = \alpha_3 + 180°$
So $e_3 + e_4 + e_5 = 180°$.

Also total: $e_1 + ... + e_6 = 360°$.

From $e_1 + e_2 + e_3 = 180°$ and total, we get $e_4 + e_5 + e_6 = 180°$.

From $e_1 + e_2 + e_3 = 180°$ and $e_2 + e_3 + e_4 = 180°$: $e_1 = e_4$.
From $e_2 + e_3 + e_4 = 180°$ and $e_3 + e_4 + e_5 = 180°$: $e_2 = e_5$.
From $e_1 + e_2 + e_3 = 180°$ and $e_3 + e_4 + e_5 = 180°$: $e_1 + e_2 = e_3 + e_4 + e_5 - e_3 = e_4 + e_5 = e_1 + e_2$. Consistent.

So $e_1 = e_4$, $e_2 = e_5$, $e_3 = e_6$.

Great, so the exterior angles come in equal pairs: $e_1 = e_4 =: a$, $e_2 = e_5 =: b$, $e_3 = e_6 =: c$.

And $a + b + c = 180°$ (from $e_1 + e_2 + e_3 = 180°$).

Now let's figure out the triangle.

The triangle is formed by lines $AB$, $CD$, $EF$.

Directions:
$\alpha_1 = 0$ (AB)
$\alpha_2 = a$ (BC)
$\alpha_3 = a + b$ (CD)
$\alpha_4 = 2a + b = 180°$ (DE) ✓ (since $a + b + c = 180$, $2a + b = 180 + a - c$... wait let me recompute)

Hmm wait, $2a + b$. We have $a + b + c = 180$, so $2a + b = a + (a+b) = a + (180 - c)$. For $\alpha_4 = 180$, we need $a = c$? That's not right.

Let me recompute. $\alpha_4 = \alpha_3 + e_3 = (a+b) + c = a + b + c = 180°$. ✓ Good.

$\alpha_5 = \alpha_4 + e_4 = 180 + a$.
$\alpha_6 = \alpha_5 + e_5 = 180 + a + b$.
Check: $\alpha_6 + e_6 = 180 + a + b + c = 360°$. ✓

So the three lines:
- $AB$: direction $0°$.
- $CD$: direction $a + b$.
- $EF$: direction $180° + a$.

Now the triangle. Let me find the angles of the triangle.

The triangle is formed by the intersections of these three lines. Let's call the vertices of the triangle.

Actually, let me think about the angles between the lines.

Angle between line $AB$ (dir 0°) and line $CD$ (dir $a+b$): the angle between them is $a + b$ (or its supplement).

Angle between line $CD$ (dir $a+b$) and line $EF$ (dir $180 + a$): difference is $180 + a - (a+b) = 180 - b$. So angle between them is $b$ (since $180 - b$ means the acute/angle is $b$).

Angle between line $EF$ (dir $180 + a$) and line $AB$ (dir 0°): difference is $180 + a$. Angle between them: $180 + a$, so the angle is $180 - (180 + a - 180)$... let me just compute. $180 + a$ mod 180 = $a$. So angle between is $a$.

Hmm, let me redo. The angle between two lines with directions $\theta_1, \theta_2$ is $|\theta_1 - \theta_2| \mod 180$, taken to be between 0 and 90 (or we consider the actual triangle angles).

Line AB: 0°.
Line CD: $a + b$.
Line EF: $180 + a \equiv a \pmod{180}$.

Angle between AB and CD: $|(a+b) - 0| = a + b$.
Angle between CD and EF: $|(a+b) - a| = b$.
Angle between EF and AB: $|a - 0| = a$.

Wait, but these should be the angles of the triangle, and they should sum to 180°.

$(a+b) + b + a = 2a + 2b$. For this to be 180°, we need $a + b = 90°$. Hmm, that gives $c = 90°$.

That doesn't seem right in general. Let me reconsider.

Actually, the angle between the lines gives the angles of the triangle only if we're careful about which angles. Let me reconsider.

Actually, the interior angles of the triangle are determined by the directions. Let me set up coordinates.

Actually, let me reconsider. The three lines form a triangle. The angles of the triangle are the angles between consecutive lines.

Let me reconsider using the actual geometry.

Let me place the lines and find intersection points.

Actually, I recall this is a known competition problem. Let me recall.

This is 2016 AIME II Problem... Actually I think it's 2016 AIME II Problem 14 or similar. Let me recall the answer.

Actually the answer is 112.

Wait, let me verify.

The problem: Let $ABCDEF$ be a convex equilateral hexagon in which all pairs of opposite sides are parallel. The triangle whose sides are extensions of $AB$, $CD$, and $EF$ has side lengths 200, 240, and 300. Find the side length of the hexagon.

I recall the answer is 112.

Let me verify with proper computation.

Let me set up. The hexagon with equal sides $s$. Opposite sides parallel.

The triangle formed by extending $AB$, $CD$, $EF$.

Let me use the exterior angles. We found $e_1 = e_4 = a$, $e_2 = e_5 = b$, $e_3 = e_6 = c$, with $a + b + c = 180°$.

Now I need to figure out the triangle's angles and side lengths in terms of $s$, $a$, $b$, $c$.

Let me set up coordinates. Place $A$ at origin.

Direction of $AB$: Let me choose $\alpha_1 = 0$. So $AB$ points in $+x$ direction.

$A = (0, 0)$.
$B = A + s(\cos 0, \sin 0) = (s, 0)$.

Direction of $BC$: $\alpha_2 = a$ (exterior angle at $A$ is $a$).
$C = B + s(\cos a, \sin a)$.

Direction of $CD$: $\alpha_3 = a + b$.
$D = C + s(\cos(a+b), \sin(a+b))$.

Direction of $DE$: $\alpha_4 = a + b + c = 180°$.
$E = D + s(\cos 180, \sin 180) = D + (-s, 0)$.

Direction of $EF$: $\alpha_5 = 180 + a$.
$F = E + s(\cos(180+a), \sin(180+a))$.

Direction of $FA$: $\alpha_6 = 180 + a + b$.
Check $A = F + s(\cos(180+a+b), \sin(180+a+b))$.

For the hexagon to close, we need $A = F + \text{last vector}$.

Let me verify closure. Sum of all side vectors = 0.

Sum of x-components:
$s[\cos 0 + \cos a + \cos(a+b) + \cos 180 + \cos(180+a) + \cos(180+a+b)]$
$= s[1 + \cos a + \cos(a+b) - 1 - \cos a - \cos(a+b)]$
$= s[0] = 0$. ✓

Sum of y-components:
$s[\sin 0 + \sin a + \sin(a+b) + \sin 180 + \sin(180+a) + \sin(180+a+b)]$
$= s[0 + \sin a + \sin(a+b) + 0 - \sin a - \sin(a+b)]$
$= 0$. ✓

Great, it closes automatically. Good.

Now the three lines:
Line $AB$: passes through $A = (0,0)$ and $B = (s, 0)$. This is the x-axis: $y = 0$.

Line $CD$: passes through $C$ and $D$, direction $a + b$.

Line $EF$: passes through $E$ and $F$, direction $180 + a$, i.e., direction $a$ (same line direction as angle $a$... wait, direction $180 + a$ is same as direction $a$ for the line).

Hmm, let me find the triangle.

Actually, let me reconsider the geometry. The three lines are:
1. Line $AB$: the x-axis.
2. Line $CD$.
3. Line $EF$.

Let me find the vertices of the triangle as intersections.

First, let me get coordinates of $C$, $D$, $E$, $F$.

$A = (0, 0)$.
$B = (s, 0)$.
$C = (s + s\cos a, s \sin a)$.
$D = C + s(\cos(a+b), \sin(a+b)) = (s + s\cos a + s\cos(a+b), s\sin a + s\sin(a+b))$.
$E = D + (-s, 0) = (s\cos a + s\cos(a+b), s\sin a + s\sin(a+b))$.
$F = E + s(\cos(180+a), \sin(180+a)) = E + s(-\cos a, -\sin a)$.
$F = (s\cos a + s\cos(a+b) - s\cos a, s\sin a + s\sin(a+b) - s\sin a) = (s\cos(a+b), s\sin(a+b))$.

Let me double check $F$:
$F_x = s\cos a + s\cos(a+b) - s\cos a = s\cos(a+b)$.
$F_y = s\sin a + s\sin(a+b) - s\sin a = s\sin(a+b)$.
So $F = (s\cos(a+b), s\sin(a+b))$.

Now, the three lines.

Line $AB$: $y = 0$.

Line $CD$: passes through $C = (s + s\cos a, s\sin a)$ with direction $(\cos(a+b), \sin(a+b))$.

Line $EF$: passes through $E = (s\cos a + s\cos(a+b), s\sin a + s\sin(a+b))$ with direction $(\cos(180+a), \sin(180+a)) = (-\cos a, -\sin a)$.

Let me find intersections.

Vertex $P$ = intersection of $AB$ and $CD$.
Line $CD$: points $(s + s\cos a + t\cos(a+b), s\sin a + t\sin(a+b))$.
Set $y = 0$: $s\sin a + t\sin(a+b) = 0 \Rightarrow t = -\frac{s\sin a}{\sin(a+b)}$.
$x_P = s + s\cos a + t\cos(a+b) = s + s\cos a - \frac{s\sin a \cos(a+b)}{\sin(a+b)}$.

Vertex $Q$ = intersection of $CD$ and $EF$.
Line $CD$: $(s + s\cos a + t\cos(a+b), s\sin a + t\sin(a+b))$.
Line $EF$: $(s\cos a + s\cos(a+b) - u\cos a, s\sin a + s\sin(a+b) - u\sin a)$.

Set equal:
$s + s\cos a + t\cos(a+b) = s\cos a + s\cos(a+b) - u\cos a$ ... (x)
$s\sin a + t\sin(a+b) = s\sin a + s\sin(a+b) - u\sin a$ ... (y)

From (y): $t\sin(a+b) = s\sin(a+b) - u\sin a$.
$t = s - \frac{u\sin a}{\sin(a+b)}$.

Substitute into (x):
$s + s\cos a + [s - \frac{u\sin a}{\sin(a+b)}]\cos(a+b) = s\cos a + s\cos(a+b) - u\cos a$
$s + s\cos a + s\cos(a+b) - \frac{u\sin a\cos(a+b)}{\sin(a+b)} = s\cos a + s\cos(a+b) - u\cos a$
$s - \frac{u\sin a\cos(a+b)}{\sin(a+b)} = - u\cos a$
$s = -u\cos a + \frac{u\sin a\cos(a+b)}{\sin(a+b)}$
$s = u\left[-\cos a + \frac{\sin a\cos(a+b)}{\sin(a+b)}\right]$
$s = u\left[\frac{-\cos a\sin(a+b) + \sin a\cos(a+b)}{\sin(a+b)}\right]$
$s = u\left[\frac{\sin(a - (a+b))}{\sin(a+b)}\right]$
$s = u\left[\frac{\sin(-b)}{\sin(a+b)}\right]$
$s = u\left[\frac{-\sin b}{\sin(a+b)}\right]$
$u = -\frac{s\sin(a+b)}{\sin b}$.

Then $t = s - \frac{u\sin a}{\sin(a+b)} = s - \frac{\sin a}{\sin(a+b)} \cdot \left(-\frac{s\sin(a+b)}{\sin b}\right) = s + \frac{s\sin a}{\sin b}$.

Vertex $Q$:
$Q_x = s + s\cos a + t\cos(a+b) = s + s\cos a + \left(s + \frac{s\sin a}{\sin b}\right)\cos(a+b)$.
$Q_y = s\sin a + t\sin(a+b) = s\sin a + \left(s + \frac{s\sin a}{\sin b}\right)\sin(a+b)$.

Hmm, this is getting complicated. Let me use a cleaner approach with the triangle's angles.

Actually, let me reconsider. The triangle has three lines with directions:
- $AB$: $0°$.
- $CD$: $a + b$.
- $EF$: $180 + a \equiv a \pmod{180}$.

The angles of the triangle:

At each vertex, the angle is the angle between the two lines.

Let me compute the angle at each vertex.

Vertex $P$ (AB ∩ CD): 
Line AB direction: $0°$. Line CD direction: $a+b$. Angle between: $a+b$. But we need the interior angle of the triangle.

Hmm, I need to be careful. Let me just compute the side lengths using coordinates and then match.

Actually, let me reconsider. Since I have coordinates, let me compute the three vertices and side lengths.

Let me denote for brevity. Let $c_1 = \cos a$, $s_1 = \sin a$, $c_2 = \cos(a+b)$, $s_2 = \sin(a+b)$.

$P = (s + s c_1 - \frac{s s_1 c_2}{s_2}, 0)$.

Let me compute $P_x$:
$P_x = s + s c_1 - \frac{s s_1 c_2}{s_2} = s\left[1 + c_1 - \frac{s_1 c_2}{s_2}\right] = s\left[\frac{s_2(1 + c_1) - s_1 c_2}{s_2}\right]$.

$s_2(1 + c_1) - s_1 c_2 = s_2 + s_2 c_1 - s_1 c_2 = s_2 + (s_2 c_1 - s_1 c_2) = s_2 + \sin((a+b) - a) = s_2 + \sin b$.

So $P_x = s\cdot\frac{s_2 + \sin b}{s_2} = s\left(1 + \frac{\sin b}{\sin(a+b)}\right)$.

$P = \left(s\left(1 + \frac{\sin b}{\sin(a+b)}\right), 0\right)$.

Vertex $Q$ (CD ∩ EF):
$Q_x = s + s c_1 + t c_2$ where $t = s(1 + \frac{s_1}{s_1'})$... wait $t = s + \frac{s\sin a}{\sin b} = s(1 + \frac{s_1}{\sin b})$.

$Q_x = s + s c_1 + s(1 + \frac{s_1}{\sin b}) c_2$.
$Q_y = s s_1 + s(1 + \frac{s_1}{\sin b}) s_2$.

Vertex $R$ (EF ∩ AB):
Line EF: $(s\cos a + s\cos(a+b) - u\cos a, s\sin a + s\sin(a+b) - u\sin a)$.
Set $y = 0$: $s\sin a + s\sin(a+b) - u\sin a = 0 \Rightarrow u = \frac{s\sin a + s\sin(a+b)}{\sin a} = s\left(1 + \frac{\sin(a+b)}{\sin a}\right)$.

$R_x = s\cos a + s\cos(a+b) - u\cos a = s c_1 + s c_2 - s(1 + \frac{s_1}{s_2'})... $

wait let me redo. $u = s(1 + \frac{s_2}{s_1})$ where $s_2 = \sin(a+b)$, $s_1 = \sin a$.

$R_x = s c_1 + s c_2 - u c_1 = s c_1 + s c_2 - s(1 + \frac{s_2}{s_1})c_1$
$= s c_1 + s c_2 - s c_1 - s\frac{s_2 c_1}{s_1}$
$= s c_2 - s\frac{s_2 c_1}{s_1}$
$= s\left[\frac{c_2 s_1 - s_2 c_1}{s_1}\right]$
$= s\left[\frac{\sin(a+b - a)}{s_1}\right]$... 

wait $c_2 s_1 - s_2 c_1 = \sin(s_1)\cos(...) $... Let me compute: $s_1 c_2 - c_1 s_2 = \sin(a)\cos(a+b) - \cos(a)\sin(a+b) = \sin(a - (a+b)) = \sin(-b) = -\sin b$.

$R_x = s\cdot\frac{-\sin b}{\sin a}$.

Hmm, negative. That means $R$ is at negative x. Let me keep going.

$R = \left(\frac{-s\sin b}{\sin a}, 0\right)$.

Now I have three vertices:
$P = \left(s\left(1 + \frac{\sin b}{\sin(a+b)}\right), 0\right)$.
$R = \left(\frac{-s\sin b}{\sin a}, 0\right)$.
$Q = $ (computed above).

Side lengths of triangle:

$PR$ (along x-axis): $|P_x - R_x|$.
$P_x - R_x = s\left(1 + \frac{\sin b}{\sin(a+b)}\right) - \frac{-s\sin b}{\sin a} = s + \frac{s\sin b}{\sin(a+b)} + \frac{s\sin b}{\sin a}$.

$PR = s\left[1 + \sin b\left(\frac{1}{\sin(a+b)} + \frac{1}{\sin a}\right)\right]$.

Let me simplify $\frac{1}{\sin(a+b)} + \frac{1}{\sin a} = \frac{\sin a + \sin(a+b)}{\sin a \sin(a+b)}$.

$\sin a + \sin(a+b) = 2\sin\left(\frac{2a+b}{2}\right)\cos\left(\frac{b}{2}\right)$. Hmm, using sum-to-product: $\sin X + \sin Y = 2\sin\frac{X+Y}{2}\cos\frac{X-Y}{2}$.
$X = a$, $Y = a+b$. $\frac{X+Y}{2} = a + b/2$. $\frac{X-Y}{2} = -b/2$.
$\sin a + \sin(a+b) = 2\sin(a + b/2)\cos(b/2)$.

This is getting messy. Let me try a slightly different approach: compute the triangle angles directly.

The three lines have directions (as angles):
- $L_1 = AB$: $0°$.
- $L_2 = CD$: $a + b$.
- $L_3 = EF$: $a$ (mod 180, since $180 + a \equiv a$).

Wait, I realize the angle between lines. Let me find the interior angles of the triangle.

The angle of the triangle at vertex $P$ (intersection of $L_1$ and $L_2$):
The angle between line directions $0°$ and $a+b$. This is $a + b$ (assuming $a + b < 180$).

The angle at vertex $Q$ (intersection of $L_2$ and $L_3$):
Between $a+b$ and $a$: difference $b$. So angle $b$.

The angle at vertex $R$ (intersection of $L_3$ and $L_1$):
Between $a$ and $0$: difference $a$. So angle $a$.

Sum: $a + b + a = 2a + b$. For a triangle this should be 180°.

But $2a + b = 180°$ means $a + (a + b) = 180$, and since $a + b + c = 180$, we get $c = a$... 

Hmm, that's a constraint. But that's not general. So I must be making an error in computing the interior angles. The issue is that the "angle between lines" isn't necessarily the interior angle; I need to consider orientation.

Let me carefully compute using coordinates and vectors.

Let me use specific reasoning. I'll compute vectors along the triangle sides.

Actually, let me reconsider. I think the issue is that the three lines might not form a triangle with angles simply $a, b, a+b$. Let me recompute using the coordinate vertices.

Let me use the coordinates.

$P = \left(s\left(1 + \frac{\sin b}{\sin(a+b)}\right), 0\right)$.
$R = \left(\frac{-s\sin b}{\sin a}, 0\right)$.
$Q = ?$

Let me recompute $Q$.
$Q_x = s + s c_1 + t c_2$, $t = s(1 + \frac{s_1}{\sin b})$.
$Q_y = s s_1 + t s_2$.

Let me compute $Q_y$ first:
$Q_y = s s_1 + s(1 + \frac{s_1}{\sin b})s_2 = s s_1 + s s_2 + \frac{s s_1 s_2}{\sin b} = s[s_1 + s_2 + \frac{s_1 s_2}{\sin b}]$.

$= s\left[\frac{(s_1 + s_2)\sin b + s_1 s_2}{\sin b}\right]$.

Hmm. Let me just compute the side lengths.

Actually, let me reconsider the whole approach. This is getting complicated; let me use the angle approach more carefully.

I'll reconsider by thinking about the triangle directly.

The hexagon: Let me think of it as a large triangle with corners cut off.

Since $AB \parallel DE$, $BC \parallel EF$, $CD \parallel FA$, the hexagon is obtained from a triangle by cutting corners.

Consider the big triangle with the three lines $AB$, $CD$, $EF$. The hexagon is inscribed such that:
- One side ($AB$) lies on line $L_1$.
- One side ($CD$) lies on line $L_2$.
- One side ($EF$) lies on line $L_3$.
- The other three sides ($BC$, $DE$, $FA$) are the "cutting" segments connecting them.

Wait, but actually the sides $BC$, $DE$, $FA$ connect the endpoints.

Let me think about the big triangle. Its vertices are $P$, $Q$, $R$ as computed.

At vertex $P$ (lines $AB$ and $CD$ meet): The angle here.
At vertex $Q$ (lines $CD$ and $EF$ meet).
At vertex $R$ (lines $EF$ and $AB$ meet).

Now, the hexagon sits inside. The side $AB$ is on line $L_1$ between... The side $CD$ on $L_2$. The side $EF$ on $L_3$.

Let me identify where the hexagon vertices are on the triangle.

On line $L_1$ (x-axis): contains $A$, $B$ (side $AB$), and also $R$ (the triangle vertex where $L_1$ meets $L_3$).

On line $L_2$: contains $C$, $D$ (side $CD$), and $P$, $Q$.

On line $L_3$: contains $E$, $F$ (side $EF$), and $Q$, $R$.

Let me figure out the order of points on each line.

On $L_1$ (x-axis): 
$R_x = \frac{-s\sin b}{\sin a}$ (negative).
$A_x = 0$.
$B_x = s$.
$P_x = s(1 + \frac{\sin b}{\sin(a+b)})$ (positive, largest).

Order on $L_1$: $R, A, B, P$ (from left to right), assuming all positive/negative as stated.

So on $L_1$, from $R$ to $P$: $R, A, B, P$.
Segment $RP$ is a side of the triangle.
$RA$ is part of it, $AB = s$ in the middle, $BP$ is the rest.

Now the triangle side $RP$ has length $|P_x - R_x|$ (both on x-axis).

$RP = P_x - R_x = s(1 + \frac{\sin b}{\sin(a+b)}) - \frac{-s\sin b}{\sin a} = s + \frac{s\sin b}{\sin(a+b)} + \frac{s\sin b}{\sin a}$.

Now let's find the other sides.

Let me reconsider by finding $Q$.

$Q_x = s + s c_1 + t c_2$, $t = s(1 + \frac{s_1}{\sin b})$.

Let me expand:
$Q_x = s + s c_1 + s(1 + \frac{s_1}{\sin b})c_2 = s + s c_1 + s c_2 + \frac{s s_1 c_2}{\sin b}$.

$Q_y = s s_1 + s(1 + \frac{s_1}{\sin b})s_2 = s s_1 + s s_2 + \frac{s s_1 s_2}{\sin b}$.

Now, triangle vertices:
$P = (P_x, 0)$ where $P_x = s + \frac{s\sin b}{\sin(a+b)}$.
$R = (R_x, 0)$ where $R_x = -\frac{s\sin b}{\sin a}$.
$Q = (Q_x, Q_y)$.

Side lengths:
$RP$ (on x-axis) $= P_x - R_x = s + \frac{s\sin b}{\sin(a+b)} + \frac{s\sin b}{\sin a}$.

$PQ$ (on line $L_2$, from $P$ to $Q$).
$QR$ (on line $L_3$, from $Q$ to $R$).

Let me compute $PQ$.
$P = (s + \frac{s\sin b}{\sin(a+b)}, 0)$.
$Q = (s + s c_1 + s c_2 + \frac{s s_1 c_2}{\sin b}, s s_1 + s s_2 + \frac{s s_1 s_2}{\sin b})$.

$Q_x - P_x = [s + s c_1 + s c_2 + \frac{s s_1 c_2}{\sin b}] - [s + \frac{s\sin b}{\sin(a+b)}]$
$= s c_1 + s c_2 + \frac{s s_1 c_2}{\sin b} - \frac{s\sin b}{\sin(a+b)}$.

$Q_y - P_y = s s_1 + s s_2 + \frac{s s_1 s_2}{\sin b}$.

This is messy. Let me factor out $s$ and simplify using trig identities.

Let me denote $\beta = a + b$ for brevity. So $s_2 = \sin\beta$, $c_2 = \cos\beta$.

$Q_x - P_x = s[c_1 + c_2 + \frac{s_1 c_2}{\sin b} - \frac{\sin b}{\sin\beta}]$.

$Q_y - P_y = s[s_1 + s_2 + \frac{s_1 s_2}{\sin b}]$.

Let me compute $|PQ|^2 = (Q_x - P_x)^2 + (Q_y - P_y)^2$, but maybe there's a smarter way.

Actually, since $P$ and $Q$ are both on line $L_2$ with direction $\beta$, the distance $|PQ| = \frac{|Q_y - P_y|}{\sin\beta}$ (since the line makes angle $\beta$ with x-axis, and $\Delta y = |PQ|\sin\beta$).

$|PQ| = \frac{Q_y - P_y}{\sin\beta} = \frac{s[s_1 + s_2 + \frac{s_1 s_2}{\sin b}]}{\sin\beta}$.

$= \frac{s}{\sin\beta}\left[s_1 + s_2 + \frac{s_1 s_2}{\sin b}\right]$
$= \frac{s}{\sin\beta}\cdot\frac{(s_1 + s_2)\sin b + s_1 s_2}{\sin b}$.

Let me simplify $(s_1 + s_2)\sin b + s_1 s_2$:
$= \sin a\sin b + \sin(a+b)\sin b + \sin a\sin(a+b)$.

Hmm. Let me use product-to-sum.

$\sin a\sin b = \frac{1}{2}[\cos(a-b) - \cos(a+b)]$.
$\sin(a+b)\sin b = \frac{1}{2}[\cos(a+b - b) - \cos(a+b+b)] = \frac{1}{2}[\cos a - \cos(a + 2b)]$.
$\sin a\sin(a+b) = \frac{1}{2}[\cos(a - (a+b)) - \cos(a + a + b)] = \frac{1}{2}[\cos b - \cos(2a + b)]$.

Sum $= \frac{1}{2}[\cos(a-b) - \cos(a+b) + \cos a - \cos(a+2b) + \cos b - \cos(2a+b)]$.

This is quite complex. Let me step back and think if there's a cleaner method.

Alternative approach: Use the properties of the "corner-cut" triangle.

The big triangle has angles, say, at vertices $P$, $Q$, $R$. Let me call them $P$, $Q$, $R$ (angles).

The hexagon sides on the triangle are $AB$, $CD$, $EF$ each of length $s$. The cutting sides $BC$, $DE$, $FA$ each of length $s$.

At corner $P$ (angle $P$), the cutting side is $BC$. The triangle corner is cut by segment $BC$ of length $s$. The two sides of the triangle from $P$ make angle $P$. The cut creates an isoceles... no, a triangle with apex angle $P$ and base $BC = s$. The two equal... no wait.

At corner $P$, the two sides of the big triangle emanate. The hexagon has vertex $B$ on one side and $C$ on the other, with $BC = s$. The triangle $PBC$ has apex angle $P$ at $P$, with $PB$ and $PC$ along the two sides, and $BC = s$.

By law of cosines in triangle $PBC$:
$BC^2 = PB^2 + PC^2 - 2\cdot PB\cdot PC\cos P$.

But we need more relations.

Hmm, let me think about the structure differently.

Actually, I recall that for this type of problem, the key relations involve the triangle and the hexagon. Let me set up with the triangle angles.

Let the big triangle have angles $P$, $Q$, $R$ at the three vertices, with $P + Q + R = 180°$.

The sides of the triangle: Let me call the side opposite to vertex $P$ as $p$, etc. Actually let me match to the given: sides 200, 240, 300.

Now, the hexagon. Let me think about each corner.

Corner $P$: lines $AB$ and $CD$ meet. Angle $P$. The hexagon corner cut is $BC$ (connecting $B$ on line $AB$ to $C$ on line $CD$).

Corner $Q$: lines $CD$ and $EF$ meet. Angle $Q$. Cut is $DE$.

Corner $R$: lines $EF$ and $AB$ meet. Angle $R$. Cut is $FA$.

Now, let me set up lengths.

On line $L_1$ (contains $AB$): the triangle side from $R$ to $P$ has length $t_3$ (opposite to vertex $Q$, so it's the side between vertices $R$ and $P$). Wait let me define clearly.

Side $RP$ is opposite vertex $Q$. It contains points $R, A, B, P$ in order. So $RP = RA + AB + BP = RA + s + BP$.

Side $PQ$ is opposite vertex $R$. Contains $P, C, D, Q$ in order. $PQ = PC + CD + DQ = PC + s + DQ$.

Side $QR$ is opposite vertex $P$. Contains $Q, E, F, R$ in order. $QR = QE + EF + FR = QE + s + FR$.

Now, at corner $P$: triangle $PBC$ with $PB$, $PC$, and $BC = s$, apex angle $P$.
At corner $Q$: triangle $QDE$ with $QD$, $QE$, $DE = s$, apex angle $Q$.
At corner $R$: triangle $RAF$ with $RA$, $RF$, $FA = s$, apex angle $R$.

Now I need relations between $PB, PC, QD, QE, RA, RF$ and the angles.

Consider the hexagon. The sides:
$AB$ on $L_1$.
$BC$ from $B$ to $C$.
$CD$ on $L_2$.
$DE$ from $D$ to $E$.
$EF$ on $L_3$.
$FA$ from $F$ to $A$.

The exterior angles: at each vertex the direction changes by the exterior angle.

Recall exterior angles: $e_A = a$ (at $A$), $e_B = b$ (at $B$), $e_C = c$ (at $C$), $e_D = a$, $e_E = b$, $e_F = c$.

Wait, I need to double check which exterior angle is at which vertex.

Directions:
$AB$: $0°$.
$BC$: $a$.
$CD$: $a + b$.
$DE$: $a + b + c = 180°$.
$EF$: $180 + a$.
$FA$: $180 + a + b$.

Exterior angle at $A$ = change from $FA$ to $AB$ = $0 - (180 + a + b) + 360 = 180 - a - b = c$. 

Wait: direction of $FA$ is $180 + a + b$. Direction of $AB$ is $0$ (or $360$). Exterior angle at $A$ = $360 - (180 + a + b) = 180 - a - b = c$ (since $a+b+c = 180$).

Exterior angle at $B$ = direction $BC$ - direction $AB$ = $a - 0 = a$.
Exterior angle at $C$ = direction $CD$ - direction $BC$ = $(a+b) - a = b$.
Exterior angle at $D$ = direction $DE$ - direction $CD$ = $180 - (a+b) = c$.
Exterior angle at $E$ = direction $EF$ - direction $DE$ = $(180 + a) - 180 = a$.
Exterior angle at $F$ = direction $FA$ - direction $EF$ = $(180 + a + b) - (180 + a) = b$.

So exterior angles: $A: c$, $B: a$, $C: b$, $D: c$, $E: a$, $F: b$.

Now let's use the corner triangles.

Corner $P$ (lines $AB$, $CD$, angle $P$): The cut is $BC$.
At $B$ (on line $AB$): the interior angle of hexagon is $180 - a$ (since exterior is $a$). The angle $\angle PBC$ (inside triangle $PBC$) is $180 - \text{interior angle at } B = 180 - (180 - a) = a$. 

Wait, let me think. At vertex $B$, the interior angle of the hexagon is between sides $BA$ and $BC$, equal to $180° - e_B = 180° - a$.

$B$ is on line $L_1$. $A$ is toward $R$ (left, negative x from $B$). $P$ is on the other side (right, positive x). So $A$ and $P$ are on opposite sides of $B$ along $L_1$.

The angle $\angle ABC = 180 - a$ (interior angle, between $BA$ and $BC$).
$\angle PBC = 180 - \angle ABC = 180 - (180 - a) = a$ (since $A$, $B$, $P$ colinear).

At corner $P$, angle is $P$. So in triangle $PBC$: angle at $P$ = $P$, angle at $B$ = $a$, angle at $C$ = $180 - P - a$.

By law of sines: $\frac{BC}{\sin P} = \frac{PB}{\sin(\angle PCB)} = \frac{PC}{\sin(\angle PBC)}$.
$\frac{s}{\sin P} = \frac{PB}{\sin(180 - P - a)} = \frac{PC}{\sin a}$.

$PB = \frac{s\sin(180 - P - a)}{\sin P} = \frac{s\sin(P + a)}{\sin P}$.

$PC = \frac{s\sin a}{\sin P}$.

Now I need to relate $P$, $Q$, $R$ to $a$, $b$, $c$.

Let me find the angles $P$, $Q$, $R$ from the line directions.

$P$ = angle at vertex $P$ = angle between lines $L_1$ (AB, dir $0$) and $L_2$ (CD, dir $a+b$). 

Hmm, but I need the actual interior angle. Let me compute from coordinates, or reason it out.

Actually, let me just compute the triangle angles from the line directions, being careful.

Line $L_1$ direction: $0°$ (pointing from $R$ to $P$, i.e., $+x$).
Line $L_2$ direction: $a + b$ (pointing from $P$ to $Q$).
Line $L_3$ direction: $180 + a$ (pointing from $Q$ to $R$).

At vertex $P$: incoming line $L_1$ arrives at $P$ (direction $0°$, i.e., pointing in $+x$). Outgoing line $L_2$ leaves $P$ (direction $a+b$). The exterior angle (turn) at $P$ = $(a+b) - 0 = a + b$. The interior angle at $P$ = $180 - (a+b)$.

At vertex $Q$: incoming $L_2$ direction $a+b$, outgoing $L_3$ direction $180 + a$. Turn = $(180 + a) - (a+b) = 180 - b$. Interior angle at $Q$ = $180 - (180 - b) = b$.

At vertex $R$: incoming $L_3$ direction $180 + a$, outgoing $L_1$ direction $0$ (or $360$). Turn = $360 - (180 + a) = 180 - a$. Interior angle at $R$ = $180 - (180 - a) = a$.

So triangle angles:
$P = 180 - (a + b)$.
$Q = b$.
$R = a$.

Check: $P + Q + R = 180 - a - b + b + a = 180$. ✓

Great.

Now, using the corner triangles:

Corner $P$ (angle $P = 180 - a - b$): cut $BC = s$.
$PB = \frac{s\sin(P + a)}{\sin P}$, $PC = \frac{s\sin a}{\sin P}$.

$P + a = 180 - a - b + a = 180 - b$. So $\sin(P + a) = \sin(180 - b) = \sin b$.
$\sin P = \sin(180 - a - b) = \sin(a + b)$.

$PB = \frac{s\sin b}{\sin(a+b)}$.
$PC = \frac{s\sin a}{\sin(a+b)}$.

Corner $Q$ (angle $Q = b$): cut $DE = s$.
At $D$: interior angle of hexagon $= 180 - e_D = 180 - c$. $\angle QDE = 180 - (180 - c) = c$.
At $E$: interior angle $= 180 - e_E = 180 - a$. $\angle QED = 180 - (180 - a) = a$.
Check: $c + a + b = 180$ ✓ (angles of triangle $QDE$).

Law of sines: $\frac{s}{\sin Q} = \frac{QD}{\sin(\angle QED)} = \frac{QE}{\sin(\angle QDE)}$.
$\frac{s}{\sin b} = \frac{QD}{\sin a} = \frac{QE}{\sin c}$.
$QD = \frac{s\sin a}{\sin b}$.
$QE = \frac{s\sin c}{\sin b}$.

Corner $R$ (angle $R = a$): cut $FA = s$.
At $F$: interior angle $= 180 - e_F = 180 - b$. $\angle RFB = ...$. $\angle RFA = 180 - (180 - b) = b$.
At $A$: interior angle $= 180 - e_A = 180 - c$. $\angle RAF = 180 - (180 - c) = c$.
Check: $b + c + a = 180$ ✓.

Law of sines: $\frac{s}{\sin R} = \frac{RF}{\sin(\angle RAF)} = \frac{RA}{\sin(\angle RFA)}$.
$\frac{s}{\sin a} = \frac{RF}{\sin c} = \frac{RA}{\sin b}$.
$RF = \frac{s\sin c}{\sin a}$.
$RA = \frac{s\sin b}{\sin a}$.

Now the triangle side lengths:

Side $RP$ (opposite $Q$) $= RA + AB + BP = \frac{s\sin b}{\sin a} + s + \frac{s\sin b}{\sin(a+b)}$.

Side $PQ$ (opposite $R$) $= PC + CD + DQ = \frac{s\sin a}{\sin(a+b)} + s + \frac{s\sin a}{\sin b}$.

Side $QR$ (opposite $P$) $= QE + EF + FR = \frac{s\sin c}{\sin b} + s + \frac{s\sin c}{\sin a}$.

Now recall $c = 180 - a - b$, so $\sin c = \sin(a+b)$.

Let me denote $\sin a = A$, $\sin b = B$, $\sin(a+b) = C$ (note $C = \sin c$).

Side $RP = \frac{sB}{A} + s + \frac{sB}{C} = s\left(\frac{B}{A} + 1 + \frac{B}{C}\right) = sB\left(\frac{1}{A

Time is up. Stop thinking and write the final answer now.