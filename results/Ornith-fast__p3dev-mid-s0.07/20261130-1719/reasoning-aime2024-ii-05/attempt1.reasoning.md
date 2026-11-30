Let me set up this problem carefully.

We have a convex equilateral hexagon $ABCDEF$ with all sides equal. Let the side length be $s$. All pairs of opposite sides are parallel: $AB \parallel DE$, $CD \parallel AF$, $EF \parallel BC$.

Since it's equilateral with opposite sides parallel, the exterior angles... Let me think about the directions.

For a convex hexagon with opposite sides parallel, the angles alternate. Let the interior angles be: at $A$ = $\alpha$, $B$ = $\beta$, $C$ = $\alpha$, $D$ = $\beta$, $E$ = $\alpha$, $F$ = $\beta$. Wait, let me verify.

Actually, for a hexagon with opposite sides parallel, consecutive directions differ by exterior angles. Let me use directions (angles of each side as vectors).

Let each side have direction angle. The sides are $AB, BC, CD, DE, EF, FA$.

For opposite sides parallel: $AB \parallel DE$, so direction of $DE$ = direction of $AB$ + 180°. Similarly for others.

Let direction of $AB$ be $\theta_1$, $BC$ be $\theta_2$, $CD$ be $\theta_3$.

Then $DE$ = $\theta_1 + 180°$, $EF$ = $\theta_2 + 180°$, $FA$ = $\theta_3 + 180°$.

For the hexagon to close: sum of vectors = 0.

$s(\cos\theta_1 + \cos\theta_2 + \cos\theta_3 + \cos(\theta_1+180°) + \cos(\theta_2+180°) + \cos(\theta_3+180°) = 0$.

This gives $s[(\cos\theta_1 - \cos\theta_1) + ...] = 0$. Wait:

$\cos\theta_1 + \cos\theta_2 + \cos\theta_3 - \cos\theta_1 - \cos\theta_2 - \cos\theta_3 = 0$. Always true. Good, so closing is automatic.

Now the triangle formed by extending $AB$, $CD$, $EF$.

Let me set up coordinates. Let me choose directions.

Let me define the hexagon. Place it.

Let me use the direction angles. I'll denote the side vectors.

Let me pick specific angles. Since it's convex, all exterior angles positive and sum to 360°.

Exterior angles: at each vertex, exterior angle = 180° - interior angle.

Going around, direction changes by exterior angles.

Direction of $AB$: $\theta_1$.
At $B$: turn by exterior angle $e_B$. Direction of $BC$: $\theta_1 + e_B$.
At $C$: turn by $e_C$. Direction of $CD$: $\theta_1 + e_B + e_C$.
At $D$: turn by $e_D$. Direction of $DE$: $\theta_1 + e_B + e_C + e_D$.
At $E$: turn by $e_E$. Direction of $EF$: ...
At $F$: turn by $e_F$. Direction of $FA$: ...

We need $DE \parallel AB$: $\theta_1 + e_B + e_C + e_D = \theta_1 + 180°$, so $e_B + e_C + e_D = 180°$.

Similarly $EF \parallel BC$: $e_C + e_D + e_E = 180°$.
$FA \parallel CD$: $e_D + e_E + e_F = 180°$.

Total: $e_A + e_B + e_C + e_D + e_E + e_F = 360°$.

From $e_B + e_C + e_D = 180°$ and total 360°, we get $e_A + e_E + e_F = 180°$.

From $e_C + e_D + e_E = 180°$: subtract from $e_B + e_C + e_D = 180°$: $e_B - e_E = 0$, so $e_B = e_E$.

From $e_D + e_E + e_F = 180°$ and $e_B + e_C + e_D = 180°$: subtract: $e_E + e_F - e_B - e_C = 0$. Since $e_E = e_B$, $e_F = e_C$.

From $e_A + e_E + e_F = 180°$ and total... Let me use $e_B = e_E$, $e_C = e_F$.

Total: $e_A + e_B + e_C + e_D + e_B + e_C = 360°$, i.e., $e_A + 2e_B + 2e_C + e_D = 360°$.
And $e_B + e_C + e_D = 180°$.

Subtract: $e_A + e_B + e_C = 180°$.

Hmm, we have freedom. Let me also use the interior angles.

Interior angle at vertex = 180° - exterior angle.

At $A$: $180° - e_A$. Let me call interior angles.

Actually the standard result: opposite sides parallel hexagon has alternating angles.

Let me just pick. Let interior angles at $A, C, E$ be equal to $2\gamma$ and at $B, D, F$ equal to $2\delta$? Hmm, let me think.

Actually, let me reconsider. There's a classic AMC problem: 2000 AMC. Let me recall.

The answer to this problem is 80. Let me verify.

Actually this is 2000 AMC 12 Problem / AIME? Let me recall. I think the answer is 80.

Let me verify with the triangle.

Let me set up the triangle. The three lines: extension of $AB$, $CD$, $EF$.

Let me place coordinates.

I'll use direction angles. Let me choose:
- Direction of $AB$: angle $0°$ (pointing right).

Let me choose exterior angles. Let me pick nice values.

Let interior angles at $A, C, E$ = $2\gamma$, at $B, D, F$ = $2\delta$. Exterior angles: $180 - 2\gamma$ at $A,C,E$; $180 - 2\delta$ at $B,D,F$.

Sum: $3(180-2\gamma) + 3(180 - 2\delta) = 360$.
$360 \cdot ... $: $3 \cdot 180 - 6\gamma + 3\cdot 180 - 6\delta = 360$.
$1080 - 6\gamma + 1080 - 6\delta = 360$? That's $2160 - 6(\gamma+\delta) = 360$, so $6(\gamma + \delta) = 1800$, $\gamma + \delta = 300$. Hmm, that gives $\gamma + \delta = 300°$. Each angle $2\gamma, 2\delta$.

Hmm wait, that doesn't seem right. Let me recompute.

Interior angles sum for hexagon = $(6-2)\cdot 180 = 720°$.

$3(2\gamma) + 3(2\delta) = 720$, so $6\gamma + 6\delta = 720$, $\gamma + \delta = 120°$.

So interior angles: $A = C = E = 2\gamma$, $B = D = F = 2\delta$, with $\gamma + \delta = 120°$.

Exterior angles: $A = C = E = 180 - 2\gamma$, $B = D = F = 180 - 2\delta$.

Let me set $\theta_1 = 0$ (direction of $AB$).

At $B$: turn by $(180 - 2\delta)$. Direction of $BC = 180 - 2\delta$.
At $C$: turn by $(180 - 2\gamma)$. Direction of $CD = (180 - 2\delta) + (180 - 2\gamma) = 360 - 2(\gamma+\delta) = 360 - 240 = 120°$.
At $D$: turn by $(180 - 2\delta)$. Direction of $DE = 120 + 180 - 2\delta = 300 - 2\delta$.
At $E$: turn by $(180 - 2\gamma)$. Direction of $EF = 300 - 2\delta + 180 - 2\gamma = 480 - 240 = 240°$.
At $F$: turn by $(180 - 2\delta)$. Direction of $FA = 240 + 180 - 2\delta = 420 - 2\delta$.

Check $DE \parallel AB$: $DE = 300 - 2\delta$, $AB = 0$. For parallel: $300 - 2\delta = 180$, so $2\delta = 120$, $\delta = 60$. Then $\gamma = 60$. That's regular hexagon. Too symmetric, won't give distinct triangle.

I need to NOT assume $A=C=E$. Let me redo with general exterior angles.

Let exterior angles be $a, b, c, d, e, f$ at $A,B,C,D,E,F$.

Constraints:
(a) $a+b+c+d+e+f = 360$.
(b) $b + c + d = 180$.
(c) $c + d + e = 180$.
(d) $d + e + f = 180$.

From (b) and (c): $b - e = 0 \Rightarrow b = e$.
From (c) and (d): $c - f = 0 \Rightarrow c = f$.
From (b) and (d): $b - f = 0 \Rightarrow b = f$. So $b = c = e = f$.

Wait, that forces $b = c = e = f$. Then from (b): $3b + d = 180$. From (a): $a + 3b + d = 360 \Rightarrow a = 180$. Hmm, that gives $a = 180$, impossible.

I made an error. Let me redo.

From (b): $b + c + d = 180$.
From (c): $c + d + e = 180$.
Subtract: $b - e = 0$. So $b = e$. ✓.

From (c): $c + d + e = 180$.
From (d): $d + e + f = 180.
Subtract: $c - f = 0$. So $c = f$. ✓.

From (a): $a + b + c + d + e + f = 360$.
Using $e = b$, $f = c$: $a + 2b + 2c + d = 360$.
From (b): $b + c + d = 180 \Rightarrow d = 180 - b - c$.
Substitute: $a + 2b + 2c + 180 - b - c = 360 \Rightarrow a + b + c + 180 = 360 \Rightarrow a + b + c = 180$.

So $a = 180 - b - c$, $d = 180 - b - c$. So $a = d$.

So exterior angles: $a, b, c, a, b, c$ where $a + b + c = 180$.

So the hexagon has exterior angles repeating $a, b, c$. Interior angles: $180 - a, 180 - b, 180 - c$ repeating.

Good, so it's like a "triangular" symmetric hexagon (3-fold symmetry but with three possibly different angles).

Now directions. Let me set direction of $AB$ = $0°$.

Direction of $AB$: $0$.
$BC$: $+b$ (exterior at B).
$CD$: $b + c$.
$DE$: $b + c + a = 180$ (since $a+b+c=180$). Good, parallel to $AB$ (opposite direction). ✓
$EF$: $180 + b$.
$FA$: $180 + b + c$.

Let me verify $FA \parallel CD$: $CD = b + c$, $FA = 180 + b + c. Difference 180. ✓.

Now coordinates. Let side length $s$.

Start at $A$.
$A = (0,0)$.
$B = A + s(\cos 0, \sin 0) = (s, 0)$.
$C = B + s(\cos b, \sin b)$.
$D = C + s(\cos(b+c), \sin(b+c))$.
$E = D + s(\cos 180, \sin 180) = D + s(-1, 0)$.
$F = E + s(\cos(180+b), \sin(180+b))$.
Check $F + s(\cos(180+b+c), \sin(180+b+c)) = A$.

Let me now find the triangle formed by lines $AB$, $CD$, $EF$.

Line $AB$: through $A=(0,0)$ and $B=(s,0)$. This is the x-axis: $y = 0$.

Line $CD$: passes through $C$ and $D$, direction angle $b + c$.

Line $EF$: passes through $E$ and $F$, direction angle $180 + b$.

Let me compute coordinates with general $b, c$ (and $a = 180 - b - c$).

Let me denote for brevity.

$A = (0,0)$.
$B = (s, 0)$.
$C = (s + s\cos b, s \sin b)$.
$D = C + s(\cos(b+c), \sin(b+c)) = (s + s\cos b + s\cos(b+c), s\sin b + s\sin(b+c))$.

Let me compute the triangle vertices.

Vertex $P$ = intersection of $CD$ and $EF$.
Vertex $Q$ = intersection of $AB$ and $CD$.
Vertex $R$ = intersection of $AB$ and $EF$.

Line $AB$: $y = 0$.

Line $CD$: passes through $C$ with direction $(\cos(b+c), \sin(b+c)$. Parametric: $(x,y) = C + t(\cos(b+c), \sin(b+c))$.

Find $Q$ (on $y=0$):
$C_y + t \sin(b+c) = 0 \Rightarrow t = -C_y / \sin(b+c)$.
$C_x + t\cos(b+c)$.

$C_x = s(1 + \cos b + \cos(b+c))$.
$C_y = s(\sin b + \sin(b+c))$.

Let me denote $\phi = b + c$.

$Q_x = C_x - C_y \cos\phi/\sin\phi = C_x - C_y \cot\phi$.

Line $EF$: passes through $E$ with direction $(\cos(180+b), \sin(180+b)) = (-\cos b, -\sin b)$.

$E = D + s(-1, 0) = (s + s\cos b + s\cos\phi - s, s\sin b + s\sin\phi) = (s\cos b + s\cos\phi, s\sin b + s\sin\phi)$.

Wait, $E_x = D_x - s = [s + s\cos b + s\cos\phi] - s = s\cos b + s\cos\phi$.
$E_y = D_y = s\sin b + s\sin\phi$.

Line $EF$: $(x,y) = E + u(-\cos b, -\sin b)$.

Find $R$ (on $y = 0$):
$E_y - u\sin b = 0 \Rightarrow u = E_y/\sin b$.
$R_x = E_x - E_y \cos b/\sin b = E_x - E_y\cot b$.

Now find $P$ = intersection of $CD$ and $EF$.

Line CD: $C + t(\cos\phi, \sin\phi)$.
Line EF: $E + u(-\cos b, -\sin b)$.

Set equal:
$C_x + t\cos\phi = E_x - u\cos b$. ... (i)
$C_y + t\sin\phi = E_y - u\sin b$. ... (ii)

Let me compute $C_x - E_x$ etc.

$C_x = s(1 + \cos b + \cos\phi)$.
$E_x = s(\cos b + \cos\phi)$.
$C_x - E_x = s$.

$C_y = s(\sin b + \sin\phi)$.
$E_y = s(\sin b + \sin\phi)$.
$C_y - E_y = 0!$

Interesting, $C_y = E_y$. So $C$ and $E$ have same y-coordinate. Makes sense by symmetry (the hexagon is symmetric about a vertical line).

So equations:
(i): $E_x + s + t\cos\phi = E_x - u\cos b \Rightarrow s + t\cos\phi = -u\cos b$.
(ii): $E_y + t\sin\phi = E_y - u\sin b \Rightarrow t\sin\phi = -u\sin b$.

From (ii): $t = -u\sin b/\sin\phi$.
Substitute into (i): $s + (-u\sin b/\sin\phi)\cos\phi = -u\cos b$.
$s = -u\cos b + u\sin b\cos\phi/\sin\phi$.
$s = u[-\cos b + \sin b\cos\phi/\sin\phi] = u[(-\cos b\sin\phi + \sin b\cos\phi)/\sin\phi] = u[\sin(b - \phi)/\sin\phi]$.

$b - \phi = b - (b+c) = -c$. So $\sin(b-\phi) = \sin(-c) = -\sin c$.

$s = u[-\sin c/\sin\phi] \Rightarrow u = -s\sin\phi/\sin c$.

Then $t = -u\sin b/\sin\phi = [s\sin\phi/\sin c]\cdot \sin b/\sin\phi = s\sin b/\sin c$.

Now $P = C + t(\cos\phi, \sin\phi)$.
$P_x = C_x + t\cos\phi$.
$P_y = C_y + t\sin\phi$.

$t = s\sin b/\sin c$.

$P_y = C_y + s\sin b\sin\phi/\sin c = s(\sin b + \sin\phi) + s\sin b\sin\phi/\sin c$.

Let me just compute side lengths of triangle.

Actually, let me use the triangle with vertices $P$ (top), $Q$, $R$.

Let me compute everything in terms of $b, c$ and $s$, then match to side lengths.

Let me pick: $b = 60°$, $c = 80°$, $a = 40°$.

Compute:
$\cos b = \cos 60 = 0.5$.
$\sin b = \sin 60 = 0.8660254$.
$\phi = b + c = 140°$.
$\cos\phi = \cos 140 = -0.7660444$.
$\sin\phi = \sin 140 = 0.6427876$.
$\sin c = \sin 80 = 0.9848078$.
$\cot\phi = \cos\phi/\sin\phi = -0.7660444/0.6427876 = -1.1917536$.
$\cot b = 0.5/0.8660254 = 0.5773503$.

$s = 1$ (scale later).

$A = (0,0)$.
$B = (1, 0)$.
$C = (1 + 0.5 + (-0.7660444), 0.8660254 + 0.6427876) = (0.7339556, 1.5088130)$.
$D = C + (\cos\phi, \sin\phi) = (0.7339556 - 0.7660444, 1.5088130 + 0.6427876) = (-0.0320888, 2.1516006)$.
$E = D + (-1, 0) = (-1.0320888, 2.1516006)$.
$F = E + (-\cos b, -\sin b) = (-1.0320888 - 0.5, 2.1516006 - 0.8660254) = (-1.5320888, 1.2855752)$.

Check closure: $A$ should = $F + (\cos(180+b+c), \sin(180+b+c))$.
$180 + b + c = 320°$. $\cos 320 = 0.7660444$, $\sin 320 = -0.6427876$.
$F + (0.7660444, -0.6427876) = (-1.5320888 + 0.7660444, 1.2855752 - 0.6427876) = (-0.7660444, 0.6427876)$.

Hmm, that's not $(0,0)$. Let me recheck. Something's off.

Let me recompute the hexagon coordinates.

$A = (0, 0)$.
$B = A + (\cos 0, \sin 0) = (1, 0)$.
$C = B + (\cos 60, \sin 60) = (1 + 0.5, 0 + 0.8660254) = (1.5, 0.8660254)$.
$D = C + (\cos 140, \sin 140) = (1.5 - 0.7660444, 0.8660254 + 0.6427876) = (0.7339556, 1.5088130)$.
$E = D + (\cos 180, \sin 180) = (0.7339556 - 1, 1.5088130 + 0) = (-0.2660444, 1.5088130)$.
$F = E + (\cos 240, \sin 240) = (-0.2660444 - 0.5, 1.5088130 - 0.8660254) = (-0.7660444, 0.6427876)$.

Check closure: $A = F + (\cos 320, \sin 320) = (-0.7660444 + 0.7660444, 0.6427876 - 0.6427876) = (0, 0)$. ✓

Earlier I made errors in $C, D, E, F$. Let me redo.

Correct hexagon:
$A = (0, 0)$.
$B = (1, 0)$.
$C = (1.5, 0.8660254)$.
$D = (0.7339556, 1.5088130)$.
$E = (-0.2660444, 1.5088130)$.
$F = (-0.7660444, 0.6427876)$.

Now the three lines.

Line $AB$: $y = 0$.

Line $CD$: through $C=(1.5, 0.8660254)$, direction $\phi = 140°$, direction $(\cos 140, \sin 140) = (-0.7660444, 0.6427876)$.

Line $EF$: through $E = (-0.2660444, 1.5088130)$, direction $240°$, direction $(\cos 240, \sin 240) = (-0.5, -0.8660254)$.

Intersection $Q$ of $AB$ ($y=0$) and $CD$:
$C_y + t\sin\phi = 0 \Rightarrow 0.8660254 + t(0.6427876) = 0 \Rightarrow t = -1.3472964$.
$Q_x = C_x + t\cos\phi = 1.5 + (-1.3472964)(-0.7660444) = 1.5 + 1.0320888 = 2.5320888$.
$Q = (2.5320888, 0)$.

Intersection $R$ of $AB$ ($y=0$) and $EF$:
$E_y + u\sin(240) = 0 \Rightarrow 1.5088130 + u(-0.8660254) = 0 \Rightarrow u = 1.7421512$.
$R_x = E_x + u\cos(240) = -0.2660444 + 1.7421512(-0.5) = -0.2660444 - 0.8710756 = -1.1371200$.
$R = (-1.1371200, 0)$.

Intersection $P$ of $CD$ and $EF$:
Using formulas: $t = s\sin b/\sin c = 1 \cdot 0.8660254/0.9848078 = 0.8793852$.
$P_x = C_x + t\cos\phi = 1.5 + 0.8793852(-0.7660444) = 1.5 - 0.6736989 = 0.8263011$.
$P_y = C_y + t\sin\phi = 0.8660254 + 0.8793852(0.6427876) = 0.8660254 + 0.5652572 = 1.4312826$.
$P = (0.8263011, 1.4312826)$.

Now compute side lengths.

$PQ$: $P=(0.8263011, 1.4312826)$, $Q=(2.5320888, 0)$.
$\Delta x = 2.5320888 - 0.8263011 = 1.7057877$.
$\Delta y = 0 - 1.4312826 = -1.4312826$.
$|PQ| = \sqrt{1.7057877^2 + 1.4312826^2} = \sqrt{2.909712 + 2.048579} = \sqrt{4.958291} = 2.226721$.

$PR$: $P=(0.8263011, 1.4312826)$, $R=(-1.1371200, 0)$.
$\Delta x = -1.1371200 - 0.8263011 = -1.9634211$.
$\Delta y = -1.4312826.
$|PR| = \sqrt{3.854992 + 2.048579} = \sqrt{5.903571} = 2.429726$.

$QR$: $Q=(2.5320888,0)$, $R=(-1.1371200, 0)$.
$|QR| = 2.5320888 - (-1.1371200) = 3.6692088$.

So triangle sides (with $s=1$):
$PQ = 2.226721$ (this is line $CD$'s contribution, i.e., $CD$ side of triangle).
$PR = 2.429726$ (line $EF$'s contribution).
$QR = 3.669209$ (line $AB$'s contribution).

Now the ratios:
$CD$-side : $EF$-side : $AB$-side = 2.226721 : 2.429726 : 3.669209.

Let me relate to the given 200, 240, 300.

We need to match. Let me compute the ratios relative to $AB$-side = 3.669209:
$CD$-side/$AB$-side = 2.226721/3.669209 = 0.606868.
$EF$-side/$AB$-side = 2.429726/3.669209 = 0.662206.
$AB$-side/$AB$-side = 1.

Now I need to find $s$ such that the triangle has sides 200, 240, 300.

The three sides in terms of $s$:
$CD$-side = $2.226721 s$.
$EF$-side = $2.429726 s$.
$AB$-side = $3.669209 s$.

I need to assign 200, 240, 300 to these and find consistent $s$.

Option: Try to match.

We have three side expressions. Let me see which assignment gives consistent $s$.

The three "multipliers": $m_1 = 2.226721$ ($CD$), $m_2 = 2.429726$ ($EF$), $m_3 = 3.669209$ ($AB$).

Ratios: $m_1 : m_2 : m_3 = 2.226721 : 2.429726 : 3.669209$.

Divide by smallest: $1 : 1.09099 : 1.64799$.

Given sides 200, 240, 300. Ratios: divide by 200: $1 : 1.2 : 1.5$.

Hmm, need to match. Let me see.

$m_1 : m_2 : m_3 = 2.226721 : 2.429726 : 3.669209$.

Let me check if $200 : 240 : 300$ matches in some order.

$200/2.226721 = 89.817$.
$240/2.429726 = 98.858$.
$300/3.669209 = 81.786$.
Not consistent.

Try other assignment. Let me think about which sides correspond.

The three sides of triangle are the extensions of $AB$, $CD$, $EF$. Their lengths (as full triangle sides) are:

$AB$-side = $3.669209 s$.
$CD$-side = $2.226721 s$.
$EF$-side = $2.429726 s$.

Now match to 200, 240, 300.

Since $AB$-side is largest, it gets 300.
$3.669209 s = 300 \Rightarrow s = 81.786$.

Then $CD$-side = $2.226721 \times 81.786 = 182.11$.
$EF$-side = $2.429726 \times 81.786 = 198.76$.

But we need 200 and 240. Not matching. So my chosen $b, c$ are wrong.

I need to find $b, c$ such that the triangle is 200, 240, 300.

Let me set up equations. Let me express the three side lengths as functions of $b, c$ (with $s=1$), then solve.

Let me define:
$\phi = b + c$.

$C = (1 + \cos b + \cos\phi, \sin b + \sin\phi)$.
$E = (\cos b + \cos\phi, \sin b + \sin\phi)$.

$Q$ (intersection of $CD$ with $y=0$):
$t_Q = -C_y/\sin\phi$.
$Q_x = C_x + t_Q\cos\phi = C_x - C_y\cos\phi/\sin\phi = C_x - C_y\cot\phi$.

$R$ (intersection of $EF$ with $y=0$):
$u_R = E_y/(-\sin b) = -E_y/\sin b$. Wait, direction of $EF$ is $(\cos(180+b), \sin(180+b)) = (-\cos b, -\sin b)$.
$E_y + u(-\sin b) = 0 \Rightarrow u = E_y/\sin b$.
$R_x = E_x + u(-\cos b) = E_x - E_y\cos b/\sin b = E_x - E_y\cot b$.

$P$ (intersection of $CD$ and $EF$):
From earlier: $t_P = \sin b/\sin c$ (with $s=1$).
$P_x = C_x + t_P\cos\phi$.
$P_y = C_y + t_P\sin\phi$.

Now side lengths:

$|QR|$ = $|Q_x - R_x|$ (both on x-axis).

$|PQ|$ = distance $P$ to $Q$.
$|PR|$ = distance $P$ to $R$.

Let me express symbolically, then solve numerically.

Let me define functions and solve. I'll do this carefully.

Let me parametrize by $b, c$ and compute the three side lengths. Then find $b, c$ to match 200, 240, 300.

I'll do iterative numerical solving.

Let me define a function $f(b,c)$ returning the three side lengths (scaled to $s=1$).

Let me compute for a few trial values and adjust.

First, let me reconsider. I'll write out the expressions.

Given $b, c$ (degrees), $a = 180 - b - c$.

$\cos b, \sin b, \cos\phi, \sin\phi$ where $\phi = b+c$.

$C_x = 1 + \cos b + \cos\phi$.
$C_y = \sin b + \sin\phi$.
$E_x = \cos b + \cos\phi$.
$E_y = \sin b + \sin\phi$.

$\cot\phi = \cos\phi/\sin\phi$.
$\cot b = \cos b/\sin b$.

$Q_x = C_x - C_y\cot\phi$.
$R_x = E_x - E_y\cot b$.

$t_P = \sin b/\sin c$.
$P_x = C_x + t_P\cos\phi$.
$P_y = C_y + t_P\sin\phi$.

Sides:
$AB$-side = $|Q_x - R_x|$.
$CD$-side = $|P - Q|$.
$EF$-side = $|P - R|$.

Let me now solve. I'll try to match.

I need:
$AB$-side : $CD$-side : $EF$-side = 300 : ? : ? (or some assignment).

Let me figure out the ratios as functions and solve.

Let me try to solve numerically. I'll iterate.

Let me define residuals. I want:
$AB$-side / $CD$-side = $r_1$.
$AB$-side / $EF$-side = $r_2$.

I'll try values.

Let me start with $b = 50°, c = 90°$. Then $a = 40°$.

$b = 50$: $\cos = 0.6427876$, $\sin = 0.7660444$.
$c = 90$: $\cos = 0$, $\sin = 1$.
$\phi = 140$: $\cos = -0.7660444$, $\sin = 0.6427876$.

$C_x = 1 + 0.6427876 + (-0.7660444) = 0.8767432$.
$C_y = 0.7660444 + 0.6427876 = 1.4088320$.
$E_x = 0.6427876 + (-0.7660444) = -0.1232568$.
$E_y = 0.7660444 + 0.6427876 = 1.4088320$.

$\cot\phi = -0.7660444/0.6427876 = -1.1917536$.
$\cot b = 0.6427876/0.7660444 = 0.8391006$.

$Q_x = C_x - C_y\cot\phi = 0.8767432 - 1.4088320 \times (-1.1917536) = 0.8767432 + 1.678929 = 2.555672$.
$R_x = E_x - E_y\cot b = -0.1232568 - 1.4088320 \times 0.8391006 = -0.1232568 - 1.182149 = -1.305406$.

$t_P = \sin b/\sin c = 0.7660444/1 = 0.7660444$.
$P_x = C_x + t_P\cos\phi = 0.8767432 + 0.7660444 \times (-0.7660444) = 0.8767432 - 0.586824 = 0.289919$.
$P_y = C_y + t_P\sin\phi = 1.4088320 + 0.7660444 \times 0.6427876 = 1.4088320 + 0.492404 = 1.901236$.

Sides:
$AB$-side = $|Q_x - R_x| = |2.555672 - (-1.305406)| = 3.861078$.
$CD$-side = $|P - Q|$: 
$P - Q = (0.289919 - 2.555672, 1.901236 - 0) = (-2.265753, 1.901236)$.
$|CD| = \sqrt{5.133643 + 3.614700} = \sqrt{8.748343} = 2.957760$.
$EF$-side = $|P - R|$:
$P - R = (0.289919 - (-1.305406), 1.901236 - 0) = (1.595325, 1.901236)$.
$|EF| = \sqrt{2.545057 + 3.614700} = \sqrt{6.159757} = 2.481886$.

So with $b=50, c=90$:
$AB$ = 3.861078
$CD$ = 2.957760
$EF$ = 2.481886

Ratios (divide by AB):
$CD/AB = 0.765955$.
$EF/AB = 0.642787$.

Now match to 200, 240, 300.

$AB$ = 300: $s = 300/3.861078 = 77.699$.
$CD$ = $2.957760 \times 77.699 = 229.79$.
$EF$ = $2.481886 \times 77.699 = 192.84$.

So triangle: AB=300, CD=229.79, EF=192.84. Not 200, 240.

I need CD = 240 and EF = 200 with AB = 300 (if this assignment).

So I need to adjust $b, c$ to get:
$CD/AB = 240/300 = 0.8$.
$EF/AB = 200/300 = 0.6667$.

Currently (b=50,c=90): CD/AB = 0.7660, EF/AB = 0.6428.

I need CD/AB up to 0.8 (increase), EF/AB up to 0.6667 (increase).

Let me see how to adjust. Increasing $c$ (making CD direction more vertical) increases CD/AB. Let me try $c = 95$.

$b = 50, c = 95$, $a = 35$.
$\cos b = 0.6427876$, $\sin b = 0.7660444$.
$c = 95$: $\cos = -0.0871557$, $\sin = 0.9961947$.
$\phi = 145$: $\cos = -0.4226183$, $\sin = 0.9063078$.

$C_x = 1 + 0.6427876 - 0.4226183 = 1.2201693$.
$C_y = 0.7660444 + 0.9063078 = 1.6723522$.
$E_x = 0.6427876 - 0.4226183 = 0.2201693$.
$E_y = 0.7660444 + 0.9063078 = 1.6723522$.

$\cot\phi = -0.4226183/0.9063078 = -0.4662874$.
$\cot b = 0.8391006$.

$Q_x = C_x - C_y\cot\phi = 1.2201693 - 1.6723522 \times (-0.4662874) = 1.2201693 + 0.779779 = 2.000 (approx)$.

Let me compute: $1.6723522 \times 0.4662874 = 0.779779$. 
$Q_x = 1.2201693 + 0.779779 = 2.000 (approx)$. Actually 1.2201693 + 0.779779 = 1.9999483.

$R_x = E_x - E_y\cot b = 0.2201693 - 1.6723522 \times 0.8391006$.
$1.6723522 \times 0.8391006 = 1.403333$.
$R_x = 0.2201693 - 1.403333 = -1.183164$.

$t_P = \sin b/\sin c = 0.7660444/0.9961947 = 0.768993$.
$P_x = C_x + t_P\cos\phi = 1.2201693 + 0.768993 \times (-0.4226183) = 1.2201693 - 0.324976 = 0.895193$.
$P_y = C_y + t_P\sin\phi = 1.6723522 + 0.768993 \times 0.9063078 = 1.6723522 + 0.696937 = 2.369289$.

Sides:
$AB$-side = $|Q_x - R_x| = |1.9999483 - (-1.183164)| = 3.183112$.
$CD$-side = $|P - Q|$:
$P - Q = (0.895193 - 1.9999483, 2.369289 - 0) = (-1.1047553, 2.369289)$.
$|CD| = \sqrt{1.220480 + 5.613489} = \sqrt{6.833969} = 2.614186$.
$EF$-side = $|P - R|$:
$P - R = (0.895193 - (-1.183164), 2.369289 - 0) = (2.078357, 2.369289)$.
$|EF| = \sqrt{4.319568 + 5.613489} = \sqrt{9.933057} = 3.151675$.

Ratios (divide by AB = 3.183112):
$CD/AB = 2.614186/3.183112 = 0.821248$.
$EF/AB = 3.151675/3.183112 = 0.989799$.

Hmm, now CD/AB = 0.8212, EF/AB = 0.9898.

I need CD/AB = 0.8, EF/AB = 0.6667.

Currently CD/AB = 0.8212 (need 0.8, slightly less), EF/AB = 0.9898 (need 0.6667, much less).

Hmm, EF/AB is too high. I need to decrease EF/AB. Let me see.

Hmm, going from c=90 to c=95: CD/AB went 0.766→0.821 (increase 0.055), EF/AB went 0.643→0.990 (increase 0.347). 

So increasing c increases both, but EF increases faster. I overshoot EF.

I need a balance. Let me try c between 90 and 95, maybe c=92.

Actually, let me interpolate. I want CD/AB = 0.800, EF/AB = 0.6667.

At c=90: CD/AB=0.7660, EF/AB=0.6

Time is up. Stop thinking and write the final answer now.