Let me set up coordinates. The river flows west to east. The south bank is at $y = 0$, north bank at $y = 264$.

The river velocity is $14$ m/min in the $+x$ (east) direction.

Melney and Sherry sit on the south bank. Melanie is a distance $D$ downstream (east) from Sherry.

Let Sherry's starting position be at origin $(0, 0)$.
Melanie's starting position is at $(D, 0)$.

They swim to a point $P = (x, 264)$ on the north bank, equidistant from their starting positions.

Equidistant condition: distance from Sherry to P = distance from Melanie to P.

Sherry: $\sqrt{x^2 + 264^2}$
Melanie: $\sqrt{(x-D)^2 + 264^2}$

Setting equal: $x^2 = (x-D)^2 = x^2 - 2Dx + D^2$
So $0 = -2Dx + D^2$, giving $x = D/2$.

So the point is at $(D/2, 264)$.

Now, relative to the water, each swims at a certain speed. The actual velocity is the swim velocity (relative to water) plus the river velocity $(14, 0)$.

The swimmers aim in straight lines relative to the ground. Wait, let me think.

Actually, they swim in straight lines (relative to the ground) to reach point P. The swim velocity relative to water plus current gives ground velocity.

Let me think about Sherry. She starts at $(0,0)$, needs to reach $(D/2, 264)$.

Her ground velocity direction is along $(D/2, 264)$. Let's say her ground velocity is $t_S \cdot (D/2, 264)$ for some $t_S > 0$ (this is actually time since magnitude gives speed... wait let me be careful).

Actually, let the ground velocity be $\vec{v}_S = (v_{Sx}, v_{Sy})$.

$\vec{v}_S = \vec{w}_S + (14, 0)$ where $\vec{w}_S$ is swim velocity relative to water, $|\vec{w}_S| = 60$.

The direction of $\vec{v}_S$ must be toward $(D/2, 264)$, i.e., $\vec{v}_S = s \cdot (D/2, 264)$ for some $s > 0$.

The time to cross: $y$-component: $v_{Sy} = s \cdot 264$. Time $T = 264 / v_{Sy} = 1/s$.

Wait, $s \cdot 264 = 264 / T$, so $s = 1/T$.

$v_{Sx} = s \cdot D/2 = D/(2T)$.
$v_{Sy} = 264/T$.

$\vec{w}_S = (v_{Sx} - 14, v_{Sy}) = (D/(2T) - 14, 264/T)$.

$|\vec{w}_S|^2 = 60^2 = 3600$.

$(D/(2T) - 14)^2 + (264/T)^2 = 3600$. ... (Sherry)

For Melanie. She starts at $(D, 0)$, reaches $(D/2, 264)$.

Displacement: $(D/2 - D, 264) = (-D/2, 264)$.

Ground velocity $\vec{v}_M = u \cdot (-D/2, 264)$, $u = 1/T$ (same time).

$v_{Mx} = -D/(2T)$, $v_{Sy} = 264/T$.

$\vec{w}_M = (v_{Mx} - 14, v_{My}) = (-D/(2T) - 14, 264/T)$.

$|\vec{w}_M|^2 = 80^2 = 6400$.

$(-D/(2T) - 14)^2 + (264/T)^2 = 6400$.

Let me denote $a = D/(2T)$ and $b = 264/T$.

Sherry: $(a - 14)^2 + b^2 = 3600$.
Melanie: $(-a - 14)^2 + b^2 = 6400$, i.e., $(a + 14)^2 + b^2 = 6400$.

Subtract: $(a+14)^2 - (a-14)^2 = 6400 - 3600 = 2800$.

$(a^2 + 28a + 196) - (a^2 - 28a + 196) = 56a = 2800$.

$a = 50$.

So $D/(2T) = 50$, $D = 100 T$.

Now find $b$. From Sherry: $(50 - 14)^2 + b^2 = 3600$.
$36^2 + b^2 = 3600$.
$1296 + b^2 = 3600$.
$b^2 = 2304$.
$b = 48$.

So $264/T = 48$, $T = 264/48 = 5.5$.

$D = 100 T = 100 \cdot 5.5 = 550$.

Let me verify.

$T = 5.5$ min.
$D = 550$.
$a = D/(2T) = 550/11 = 50$. ✓
$b = 264/5.5 = 48$. ✓

Sherry: ground velocity $(50, 48)$. Speed relative to water: $(50-14, 48) = (36, 48)$. Magnitude $\sqrt{36^2 + 48^2} = \sqrt{1296 + 2304} = \sqrt{3600} = 60$. ✓

Melanie: ground velocity $(-50, 48)$. Swim velocity relative to water: $(-50 - 14, 48) = (-64, 48)$. Magnitude $\sqrt{64^2 + 48^2} = \sqrt{4096 + 2304} = \sqrt{6400} = 80$. ✓

Distance check: 
Sherry start $(0,0)$, point $(275, 264)$. Distance $\sqrt{275^2 + 264^2}$.
$275^2 = 75625$, $264^2 = 69696$. Sum = 145321. $\sqrt{145321} = 381.2...$

Actually let me compute: $381^2 = 145161$. $382^2 = 145924$. So between. $\approx 381.2$.

Time = 381.2/60 = 6.35 min. Hmm, but T = 5.5. Let me recheck.

Wait, the ground speed for Sherry is $\sqrt{50^2 + 48^2} = \sqrt{2500 + 2304} = \sqrt{4804} = 69.3$.

Distance = $\sqrt{275^2 + 264^2} = 381.2$. Time = 381.2/69.3 = 5.5. ✓

Good.

Melanie start $(550, 0)$, point $(275, 264)$. Displacement $(-275, 264)$. Distance $\sqrt{275^2 + 264^2} = 381.2$. Ground speed $\sqrt{50^2 + 48^2} = 69.3$. Time = 5.5. ✓

Equidistant: both 381.2. ✓

So $D = 550$.

Great.