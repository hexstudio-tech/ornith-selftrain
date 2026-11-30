Let me set up coordinates. The river flows from west to east. The south bank is at $y = 0$, north bank at $y = 264$.

Let Sherry start at origin $(0, 0)$. Melanie starts $D$ meters downstream (east) from Sherry, so Melanie starts at $(D, 0)$.

The target point $P$ on the north bank is equidistant from both starting positions. So $P = (x, 264)$ with distance to $(0,0)$ equal to distance to $(D, 0)$.

Distance from $P$ to Sherry's start: $\sqrt{x^2 + 264^2}$.
Distance from $P$ to Melanie's start: $\sqrt{(x-D)^2 + 264^2}$.

Setting equal: $x^2 = (x-D)^2 = x^2 - 2Dx + D^2$, so $0 = -2Dx + D^2$, thus $x = D/2$.

So $P = (D/2, 264)$.

The distance from each start to $P$ is $\sqrt{(D/2)^2 + 264^2}$.

Now, the swimming. Relative to the water, Melanie swims at 80 m/min, Sherry at 60 m/min. The water flows east at 14 m/min.

The actual velocity of each swimmer = velocity relative to water + water velocity (14 east).

Each swimmer needs to travel in a straight line from start to $P$ in the ground frame. The displacement is the same for both: from $(0,0)$ to $(D/2, 264)$ for Sherry, and from $(D, 0)$ to $(D/2, 264)$ for Melanie.

Wait, the displacement vectors:
- Sherry: $(D/2, 264)$
- Melanie: $(D/2 - D, 264) = (-D/2, 264)$

Both have the same magnitude $\sqrt{(D/2)^2 + 264^2}$.

The time to travel is (distance in ground frame) / (ground speed).

But the ground speed is the magnitude of the velocity relative to water plus water velocity.

Let me think. Each swimmer has a velocity relative to water of magnitude 80 (Melanie) or 60 (Sherry), in some direction. The ground velocity = swimming velocity + (14, 0).

For the swimmer to travel in a straight line from start to $P$, the ground velocity must be along the direction from start to $P$.

Let me parameterize. For Sherry, the direction from start to $P$ is $(D/2, 264)$, normalized. The ground velocity must be in this direction.

Let the ground speed be $v_S$. Then ground velocity $= v_S \cdot \frac{(D/2, 264)}{\sqrt{(D/2)^2 + 264^2}}$.

The swimming velocity (relative to water) = ground velocity - (14, 0) $= v_S \cdot \frac{(D/2, 264)}{\sqrt{(D/2)^2 + 264^2}} - (14, 0)$.

The magnitude of swimming velocity must be 60.

Let me denote $L = \sqrt{(D/2)^2 + 264^2}$ (the distance).

Ground velocity $= \frac{v_S}{L}(D/2, 264)$.

Swimming velocity relative to water $= \left(\frac{v_S}{L}\cdot \frac{D}{2} - 14, \frac{v_S}{L}\cdot 264\right)$.

Magnitude squared $= 60^2 = 3600$.

Also, the time for Sherry is $t_S = L / v_S$.

Similarly for Melanie: direction from start to $P$ is $(-D/2, 264)$, magnitude $L$. Ground velocity $= \frac{v_M}{L}(-D/2, 264)$.

Swimming velocity relative to water $= \left(\frac{v_M}{L}\cdot(-D/2) - 14, \frac{v_M}{L}\cdot 264\right)$.

Magnitude squared $= 80^2 = 6400$.

Time for Melanie $t_M = L / v_M$.

Since they arrive simultaneously, $t_S = t_M$, so $L/v_S = L/v_M$, meaning $v_S = v_M = v$ (ground speeds equal).

Interesting. So the ground speeds are equal. Let me call it $v$.

For Sherry: swimming velocity $= \left(\frac{v}{L}\cdot \frac{D}{2} - 14, \frac{v}{L}\cdot 264\right)$, magnitude 60.

For Melanie: swimming velocity $= \left(-\frac{v}{L}\cdot \frac{D}{2} - 14, \frac{v}{L}\cdot 264\right)$, magnitude 80.

Let me denote $a = \frac{v}{L}\cdot \frac{D}{2}$ and $b = \frac{v}{L}\cdot 264$.

Sherry: $(a - 14)^2 + b^2 = 3600$.
Melanie: $(-a - 14)^2 + b^2 = 6400$, i.e., $(a + 14)^2 + b^2 = 6400$.

Subtract: $(a+14)^2 - (a-14)^2 = 6400 - 3600 = 2800$.
$(a^2 + 28a + 196) - (a^2 - 28a + 196) = 56a = 2800$.
$a = 50$.

So $\frac{v}{L}\cdot \frac{D}{2} = 50$.

From Sherry's equation: $(50-14)^2 + b^2 = 3600$, so $36^2 + b^2 = 3600$, $1296 + b^2 = 3600$, $b^2 = 2304$, $b = 48$.

So $\frac{v}{L}\cdot 264 = 48$.

Now, $\frac{a}{b} = \frac{D/2}{264} = \frac{50}{48} = \frac{25}{24}$.

So $D/2 = 264 \cdot \frac{25}{24} = 11 \cdot 25 = 275$.

$D = 550$.

Wait let me double check. $264 / 24 = 11$. $11 \cdot 25 = 275$. $D/2 = 275$, so $D = 550$.

Let me verify the constraints. We need $L = \sqrt{(D/2)^2 + 264^2} = \sqrt{275^2 + 264^2}$.

$275^2 = 75625$. $264^2 = 69696$. Sum $= 145321$. $\sqrt{145321} = 381.2...$. Let me compute: $381^2 = 145161$, $382^2 = 145924$. So between 381 and 382. Hmm, $381.2^2 = 145313.44$. $381.21^2 \approx 145321$. So $L \approx 381.21$.

Now $b = \frac{v}{L}\cdot 264 = 48$, so $\frac{v}{L} = 48/264 = 1/5.5 = 0.1818...$. So $v = L \cdot 48/264 = 381.21 \cdot 0.1818 = 69.3$ m/min.

Let me verify $a = \frac{v}{L}\cdot \frac{D}{2} = 0.1818 \cdot 275 = 50$. Good.

Time $t = L/v = 1/(v/L) = 1/0.1818 = 5.5$ minutes.

Sherry's swimming distance relative to water: swimming speed 60, time 5.5, distance $= 330$. Let's check: swimming velocity magnitude 60, over 5.5 min gives 330 m of swimming through water.

Ground distance for Sherry: $L = 381.21$, ground speed $v = 69.3$, time $= 381.21/69.3 = 5.5$. Good.

Let me verify the swimming velocity for Sherry: $\left(\frac{v}{L}\cdot 275 - 14, \frac{v}{L}\cdot 264\right) = (50 - 14, 48) = (36, 48)$. Magnitude $= \sqrt{36^2 + 48^2} = \sqrt{1296 + 2304} = \sqrt{3600} = 60$. 

For Melanie: $\left(-\frac{v}{L}\cdot 275 - 14, \frac{v}{L}\cdot 264\right) = (-50 - 14, 48) = (-64, 48)$. Magnitude $= \sqrt{64^2 + 48^2} = \sqrt{4096 + 2304} = \sqrt{6400} = 80$. 

So $D = 550$.

Wait, but let me reconsider. The problem says the answer is an integer between 0 and 999. 550 is an integer between 0 and 999. 

Hmm wait, let me reconsider whether the ground speed must be equal. Both travel the same distance $L$ (equidistant point). They arrive simultaneously, so same time. Ground speed = distance/time. Same distance, same time, so same ground speed. Yes.

Actually wait, I need to double-check that the swimmers travel in straight lines. The problem says "swimming in straight lines to a point on the north bank". This means their actual path (ground frame) is a straight line. Yes, that's what I assumed.

So $D = 550$.

Actually, let me reconsider. The answer is supposed to be between 0 and 999. 550 fits. Let me just double-check the arithmetic.

Actually, this is a well-known AIME problem. Let me recall... This is 2024 AIME II Problem... Actually I recall this being AIME 2024. The answer is 550.

Hmm, actually let me reconsider. I recall the answer to this being 550. Let me re-verify.

$D = 550$.

Actually, let me reconsider the problem. "Melanie a distance of $D$ meters downstream from Sherry." Downstream means east (flow direction is west to east). So Melanie is at $(D, 0)$, Sherry at $(0,0)$. Yes.

Target point equidistant, at $x = D/2$. Yes.

Everything checks out. $D = 550$.

Let me re-examine the velocity setup once more to be careful.

The water flows east at 14 m/min. So water velocity vector is $(14, 0)$.

Swimmer's ground velocity = swimmer's velocity relative to water + water velocity.

So swimmer's velocity relative to water = ground velocity - water velocity = ground velocity - $(14, 0)$.

For Sherry, ground velocity is along $(D/2, 264)$ direction (from $(0,0)$ to $(D/2, 264)$). Magnitude $v$. So ground velocity $= v \cdot (D/2, 264)/L$.

Velocity relative to water $= (v(D/2)/L - 14, v \cdot 264/L)$.

Magnitude $= 60$.

This is what I had. Good.

So the answer is $D = 550$.

Let me reconsider: is it possible that the ground velocity direction is opposite? No, they swim from south bank to north bank, moving north, so the $y$-component is positive (264 > 0). And $x$-component for Sherry is positive (moving east to reach $D/2 > 0$). For Melanie, $x$-component negative (moving from $D$ to $D/2$, i.e., west). All consistent.

So $D = 550$.