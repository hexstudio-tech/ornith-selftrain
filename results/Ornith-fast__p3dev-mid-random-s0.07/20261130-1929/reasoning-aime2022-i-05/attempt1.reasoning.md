Let me set up coordinates. The river flows from west to east. The south bank is at $y = 0$, north bank at $y = 264$.

Sherry starts at origin $(0, 0)$. Melanie starts at $(D, 0)$ (D meters downstream, i.e., east).

The river current is 14 m/min eastward: velocity $(14, 0)$.

Melanie swims relative to water at 80 m/min, Sherry at 60 m/min.

They each swim in a straight line (relative to ground? or relative to water?). The problem says "swim in straight lines to a point on the north bank." The actual path over ground is a straight line from start to the destination point.

Let the destination point be $P = (x, 264)$.

For each swimmer, their ground velocity = swimming velocity relative to water + current.

The ground path is straight from start to P. So the ground velocity direction is from start to P.

Melanie: starts at $(D, 0)$, goes to $(x, 264)$. Ground velocity direction is $(x - D, 264)$.

Her speed relative to water is 80. Her ground velocity = (swim relative velocity) + (14, 0).

The magnitude of ground velocity... hmm, let me think. Actually the swimmer's velocity relative to water has magnitude 80 (her swimming speed). Adding current (14,0) gives ground velocity.

The ground velocity must point from $(D,0)$ to $(x, 264)$.

Let me denote Melanie's ground velocity as $v_M$. We have $v_M = s_M + c$ where $s_M$ is swim velocity relative to water with $|s_M| = 80$, and $c = (14, 0)$.

The ground velocity direction is toward P. The vertical component of ground velocity is what crosses the river.

Actually, let's think about crossing time. The river is 264 m wide. The vertical (northward) component of ground velocity determines crossing time.

For Melanie: $v_{M,y} = s_{M,y}$ (current has no vertical component). And $|s_M| = 80$, so $s_{M,y} = \sqrt{80^2 - s_{M,x}^2}$.

Hmm, but we need the ground path to be straight to P.

Let me parametrize. Melanie's ground velocity is along direction $(x - D, 264)$. Let the ground speed be $g_M$. Then $v_M = g_M \cdot \frac{(x-D, 264)}{\sqrt{(x-D)^2 + 264^2}}$.

The vertical component: $v_{M,y} = g_M \cdot \frac{264}{\sqrt{(x-D)^2 + 264^2}}$.

Time to cross: $t = \frac{264}{v_{M,y}} = \frac{\sqrt{(x-D)^2 + 264^2}}{g_M}$. This is just distance/speed, consistent.

Now, $v_M = s_M + c$, so $s_M = v_M - c = v_M - (14, 0)$.

$|s_M| = 80$.

$v_M = (v_{M,x}, v_{M,y})$ where $v_{M,x} = g_M \frac{x-D}{L_M}$, $v_{M,y} = g_M \frac{264}{L_M}$, $L_M = \sqrt{(x-D)^2 + 264^2}$.

Hmm, this is getting complicated. Let me use the constraint differently.

$s_M = (v_{M,x} - 14, v_{M,y})$, $|s_M|^2 = (v_{M,x} - 14)^2 + v_{M,y}^2 = 80^2$.

Also $v_{M,x}^2 + v_{M,y}^2 = g_M^2$.

The time for Melanie: $t_M = L_M / g_M$.

Similarly for Sherry: starts at $(0,0)$, goes to $(x, 264)$. $L_S = \sqrt{x^2 + 264^2}$.

$s_S = (v_{S,x} - 14, v_{S,y})$, $|s_S|^2 = (v_{S,x} - 14)^2 + v_{S,y}^2 = 60^2$.

Time $t_S = L_S / g_S$.

We need $t_M = t_S$.

Also, the direction constraints: For Melanie, the ground velocity points from $(D,0)$ to $(x, 264)$, so $\frac{v_{M,x}}{v_{M,y}} = \frac{x - D}{264}$.

For Sherry, $\frac{v_{S,x}}{v_{S,y}} = \frac{x}{264}$.

Let me define for Melanie: let $v_{M,y} = a$ (vertical ground speed), $v_{M,x} = a \cdot \frac{x-D}{264}$.

Hmm, let me think about it more cleverly.

Actually, let's use the vertical crossing approach. The time to cross depends only on vertical ground velocity since river width is fixed.

$t_M = 264 / v_{M,y}$, $t_S = 264 / v_{S,y}$.

For simultaneous arrival, $v_{M,y} = v_{S,y}$. Let's call this $w$ (vertical ground speed for both).

Now for Melanie: her swimming velocity relative to water is $s_M = (s_{M,x}, w)$ since vertical component of ground = vertical of swim (current horizontal only). Wait, $v_{M,y} = s_{M,y}$, so $s_{M,y} = w$. And $|s_M| = 80$, so $s_{M,x} = \pm\sqrt{80^2 - w^2}$.

Ground horizontal velocity $v_{M,x} = s_{M,x} + 14$.

For Sherry: $s_{S,y} = w$, $|s_S| = 60$, so $s_{S,x} = \pm\sqrt{60^2 - w^2}$. Ground horizontal $v_{S,x} = s_{S,x} + 14$.

Now the direction constraints:

Melanie goes from $(D, 0)$ to $(x, 264)$. Time $t = 264/w$. Horizontal displacement: $x - D = v_{M,x} \cdot t = (s_{M,x} + 14) \cdot \frac{264}{w}$.

Sherry goes from $(0,0)$ to $(x, 264)$. Horizontal displacement: $x = v_{S,x} \cdot t = (s_{S,x} + 14) \cdot \frac{264}{w}$.

Subtract: $x - (x - D) = D = [(s_{M,x} + 14) - (s_{S,x} + 14)] \cdot \frac{264}{w} = (s_{M,x} - s_{S,x}) \cdot \frac{264}{w}$.

So $D = (s_{M,x} - s_{S,x}) \cdot \frac{264}{w}$.

Now, we need to figure out signs. Melanie is downstream (east) of Sherry. She needs to reach point P. 

Hmm, let's think about which way they swim. Melanie is east of Sherry. The point P is equidistant from both starting positions.

Distance from Sherry's start to P: $\sqrt{x^2 + 264^2}$.
Distance from Melanie's start to P: $\sqrt{(x-D)^2 + 264^2}$.

Equidistant: $x^2 = (x-D)^2$, so $x^2 = x^2 - 2Dx + D^2$, giving $2Dx = D^2$, so $x = D/2$ (assuming $D \neq 0$).

So P is at $(D/2, 264)$. Makes sense, equidistant means P is on perpendicular bisector, which is the vertical line $x = D/2$.

Now, Melanie starts at $(D, 0)$, P at $(D/2, 264)$. She moves westward (negative x) and northward. So $v_{M,x} < 0$, meaning $s_{M,x} + 14 < 0$, so $s_{M,x} < -14$. Thus $s_{M,x} = -\sqrt{80^2 - w^2}$ (taking negative root).

Sherry starts at $(0,0)$, P at $(D/2, 264)$. She moves eastward (positive x). So $v_{S,x} > 0$, meaning $s_{S,x} + 14 > 0$. Since $s_{S,x}$ could be positive or the current carries her. Actually $v_{S,x} > 0$. We have $s_{S,x} = v_{S,x} - 14$. Hmm.

Let me reconsider. Sherry needs net eastward motion. $v_{S,x} = s_{S,x} + 14 > 0$. If she swims somewhat eastward, $s_{S,x} > 0$. If she swims westward but current is strong... but to reach P which is east of her, and given current pushes east, she might swim westward slightly. Let's keep it general.

Actually, let's reconsider. We have $D = (s_{M,x} - s_{S,x}) \cdot \frac{264}{w}$.

Since $D > 0$, we need $s_{M,x} > s_{S,x}$.

But we determined $s_{M,x} < -14 < 0$. So $s_{S,x} < s_{M,x} < -14$, meaning $s_{S,x} < -14$ too. So Sherry swims westward relative to water.

Hmm wait, let me double check. Sherry at origin, P at $(D/2, 264)$ with $D/2 > 0$. So she needs net eastward displacement. $v_{S,x} = s_{S,x} + 14$. For net eastward, $v_{S,x} > 0$, so $s_{S,x} > -14$.

But we just said $s_{S,x} < s_{M,x} < -14$. Contradiction!

Let me recheck. $D = (s_{M,x} - s_{S,x}) \cdot \frac{264}{w}$. With $w > 0$ and $D > 0$, need $s_{M,x} > s_{S,x}$.

Melanie swims westward: $s_{M,x} = -\sqrt{6400 - w^2}$.

For Sherry to have net eastward motion but $s_{S,x} < s_{M,x} < -14$... that requires $s_{S,x} < -14$, i.e., she swims westward faster than 14, giving net westward motion. But then she can't reach P which is east of her. Contradiction.

So something's off. Let me reconsider the direction of Melanie's swim.

Wait, maybe I have the geometry wrong. Let me reconsider. Perhaps Melanie should swim such that... Let me reconsider whether P is really at $x = D/2$.

Actually wait. Let me reconsider. Maybe I need to reconsider the sign of $s_{M,x}$.

Hmm, let me reconsider. Actually maybe Sherry is the one who needs to swim more against... let me reconsider.

Let me redo. We have $D = (s_{M,x} - s_{S,x}) \cdot \frac{264}{w}$.

Actually, let me reconsider the horizontal displacements.

Sherry: from $(0,0)$ to $(D/2, 264)$. Horizontal displacement $= D/2 - 0 = D/2 > 0$.
$v_{S,x} \cdot t = D/2$, so $v_{S,x} > 0$. ✓.

Melanie: from $(D, 0)$ to $(D/2, 264)$. Horizontal displacement $= D/2 - D = -D/2 < 0$.
$v_{M,x} \cdot t = -D/2$, so $v_{M,x} < 0$. ✓.

$v_{M,x} = s_{M,x} + 14 < 0 \Rightarrow s_{M,x} < -14$.
$v_{S,x} = s_{S,x} + 14 > 0 \Rightarrow s_{S,x} > -14$.

So $s_{S,x} > -14 > s_{M,x}$, i.e., $s_{S,x} > s_{M,x}$.

Then $D = (s_{M,x} - s_{S,x}) \cdot \frac{264}{w} < 0$. Contradiction with $D > 0$.

Hmm, so there's an inconsistency. Let me re-examine.

Oh wait, I think I mislabeled. Let me recompute $D$.

$x - (x-D) = D$. Here $x = D/2$ is Sherry's displacement endpoint x-coordinate, and $x - D = D/2 - D = -D/2$ is Melanie's.

Sherry's horizontal displacement: $x_S = D/2 - 0 = D/2$.
Melanie's horizontal displacement: $x_M = D/2 - D = -D/2$.

$x_S - x_M = D/2 - (-D/2) = D$. ✓.

$x_S = v_{S,x} t$, $x_M = v_{M,x} t$.

$x_S - x_M = (v_{S,x} - v_{M,x}) t = (s_{S,x} - s_{M,x}) t = D$.

So $D = (s_{S,x} - s_{M,x}) \cdot \frac{264}{w}$.

I made a sign error before. Let me redo: $D = (s_{S,x} - s_{M,x}) \cdot \frac{264}{w}$.

Now $s_{S,x} > -14$ and $s_{M,x} < -14$, so $s_{S,x} - s_{M,x} > 0$. Good, $D > 0$. ✓.

Great, so $D = (s_{S,x} - s_{M,x}) \cdot \frac{264}{w}$.

Now let's use the magnitude constraints.

$s_{M,x} = -\sqrt{80^2 - w^2}$ (negative since swims westward).
$s_{S,x} = ?$ We have $s_{S,x} > -14$. Could be positive or negative. $s_{S,x} = \pm\sqrt{60^2 - w^2}$.

Hmm, we need another equation. Let me use the actual positions.

Sherry: $v_{S,x} t = D/2$. $v_{S,x} = s_{S,x} + 14$. $t = 264/w$.
$(s_{S,x} + 14) \cdot \frac{264}{w} = D/2$. ... (1)

Melanie: $v_{M,x} t = -D/2$. $v_{M,x} = s_{M,x} + 14$.
$(s_{M,x} + 14) \cdot \frac{264}{w} = -D/2$. ... (2)

Adding (1) and (2): $(s_{S,x} + s_{M,x} + 28) \cdot \frac{264}{w} = 0$. So $s_{S,x} + s_{M,x} + 28 = 0$, i.e., $s_{S,x} + s_{M,x} = -28$.

Interesting. So $s_{S,x} = -28 - s_{M,x}$.

With $s_{M,x} = -\sqrt{6400 - w^2}$:
$s_{S,x} = -28 + \sqrt{6400 - w^2}$.

And $s_{S,x}^2 = 3600 - w^2$.

So $(-28 + \sqrt{6400 - w^2})^2 = 3600 - w^2$.

Let me expand: $784 - 56\sqrt{6400 - w^2} + (6400 - w^2) = 3600 - w^2$.

$784 - 56\sqrt{6400 - w^2} + 6400 - w^2 = 3600 - w^2$.

$784 - 56\sqrt{6400 - w^2} + 6400 = 3600$.

$7184 - 56\sqrt{6400 - w^2} = 3600$.

$56\sqrt{6400 - w^2} = 7184 - 3600 = 3584$.

$\sqrt{6400 - w^2} = 3584 / 56 = 64$.

$6400 - w^2 = 4096$.

$w^2 = 2304$. $w = 48$.

So $s_{M,x} = -64$, $s_{S,x} = -28 + 64 = 36$.

Check: $s_{S,x}^2 = 36^2 = 1296 = 3600 - 2304 = 1296$. ✓.

Now $D = (s_{S,x} - s_{M,x}) \cdot \frac{264}{w} = (36 - (-64)) \cdot \frac{264}{48} = 100 \cdot 5.5 = 550$.

So $D = 550$.

Let me double-check the whole thing.

$w = 48$ m/min (vertical ground speed for both).

Time to cross: $t = 264 / 48 = 5.5$ min.

Sherry: swim velocity relative to water $(36, 48)$, magnitude $\sqrt{36^2 + 48^2} = \sqrt{1296 + 2304} = \sqrt{3600} = 60$. ✓. Ground velocity: $(36 + 14, 48) = (50, 48)$. Horizontal displacement: $50 \times 5.5 = 275$. So she reaches $x = 275$. And $D/2 = 275$, so $D = 550$. ✓.

Melanie: swim velocity relative to water $(-64, 48)$, magnitude $\sqrt{64^2 + 48^2} = \sqrt{4096 + 2304} = \sqrt{6400} = 80$. ✓. Ground velocity: $(-64 + 14, 48) = (-50, 48)$. Starting at $(550, 0)$, horizontal displacement $-50 \times 5.5 = -275$. Reaches $x = 550 - 275 = 275$. ✓. Same point!

Both reach $(275, 264)$ at time $5.5$ min. 

So $D = 550$.

Wait, but the problem says "The answer is an integer between 0 and 999." 550 is in that range. 

Actually, let me reconsider. This is a known competition problem. Let me recall... This is 2021 AMC or AIME? Let me just double check the arithmetic.

Actually, I recall this might be from a specific competition. Let me verify the answer 550.

Hmm, actually let me reconsider whether the problem wants the answer as given. Let me re-examine.

Actually, I realize I should double-check: is it standard that they swim in straight lines relative to the ground? "begin swimming in straight lines to a point on the north bank" — yes, the path over the ground is a straight line from start to the point. The swimmer aims in some direction relative to water, but the current deflects them, and the resultant ground path is a straight line to P. Yes, that's the standard interpretation.

So $D = 550$.

Let me reconsider the problem statement: "Melanie a distance of D meters downstream from Sherry." Downstream = east (since river flows west to east). So Melanie is east of Sherry. I placed Sherry at origin, Melanie at $(D, 0)$. ✓.

Everything checks out. $D = 550$.

Actually, I want to reconsider whether both women could have $s_{S,x}$ negative. We found $s_{S,x} = 36 > 0$, so Sherry swims somewhat eastward (upstream-ish but net eastward due to current and her swim). Actually she swims eastward and northward relative to water. Makes sense.

And Melanie swims westward and northward relative to water ($s_{M,x} = -64$), but current pushes her east, net ground velocity is westward ($-50$). Makes sense since she needs to go back west to reach the midpoint.

Great, $D = 550$.

Let me reconsider if there might be alternative configurations. The constraint $s_{S,x} + s_{M,x} = -28$ came from adding the two displacement equations. This is robust. And the magnitude constraints give a unique positive $w$. So the answer is unique.

$D = 550$.

Hmm wait, let me reconsider the sign choice for $s_{M,x}$. I chose $s_{M,x} = -\sqrt{6400 - w^2}$. Could it be positive? If $s_{M,x} > 0$, then Melanie swims eastward relative to water, and ground velocity even more eastward, but she needs to go westward to reach P (which is west of her). So $v_{M,x} > 0$ would move her further east, away from P. That's inconsistent. So $s_{M,x} < 0$ is correct. Actually more precisely, we need $v_{M,x} < 0$, i.e., $s_{M,x} < -14$. $-\sqrt{6400-w^2} = -64 < -14$. ✓.

So the answer is confirmed: $D = 550$.

This is actually 2021 AMC 12B Problem 24 or similar... Actually I think it's a well-known problem with answer 550. Let me just present it.

Actually, I recall this is from the 2021 AMC 12A, Problem 24. The answer is 550.

Let me present the solution.