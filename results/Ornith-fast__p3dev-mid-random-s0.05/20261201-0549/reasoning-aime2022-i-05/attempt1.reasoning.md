Let me set up coordinates. The river flows from west to east. The south bank is at $y = 0$, the north bank is at $y = 264$.

Sherry starts at origin $(0, 0)$. Melanie starts $D$ meters downstream (east) from Sherry, so Melanie starts at $(D, 0)$.

The river flows east at $14$ m/min.

Relative to the water, Melanie swims at $80$ m/min, Sherry swims at $60$ m/min.

They swim in straight lines (relative to ground) to a point on the north bank that is equidistant from their starting positions.

Let the endpoint be $(x, 264)$.

Equidistant from $(0,0)$ and $(D, 0)$: 
$x^2 + 264^2 = (x-D)^2 + 264^2$
$x^2 = (x-D)^2$
$x^2 = x^2 - 2Dx + D^2$
$0 = -2Dx + D^2$
$2Dx = D^2$
$x = D/2$ (assuming $D \neq 0$).

So the endpoint is $(D/2, 264)$.

Now, the velocity of each swimmer relative to ground = velocity relative to water + river velocity.

The river velocity is $(14, 0)$ (east).

Sherry's ground velocity: she needs to travel from $(0,0)$ to $(D/2, 264)$. Her ground displacement is $(D/2, 264)$.

Her speed relative to water is $60$. Her velocity relative to water has magnitude $60$, plus river velocity $(14, 0)$.

Ground velocity = water velocity + $(14, 0)$.

For Sherry to move in a straight line from $(0,0)$ to $(D/2, 264)$, her ground velocity must be in the direction $(D/2, 264)$.

Let Sherry's water velocity be $(v_{sx}, v_{sy})$ with $v_{sx}^2 + v_{sy}^2 = 60^2 = 3600$.

Ground velocity = $(v_{sx} + 14, v_{sy})$.

The direction must be $(D/2, 264)$, so:
$\frac{v_{sx} + 14}{D/2} = \frac{v_{sy}}{264}$

Let me denote the ground speed of Sherry as $s_S$. Time to cross = $\frac{\sqrt{(D/2)^2 + 264^2}}{s_S}$.

Actually, let's think about this more carefully. The ground velocity direction is $(D/2, 264)$. 

$v_{sy}/(v_{sx}+14) = 264/(D/2) = 528/D$.

Hmm, let me use the constraint that the direction of ground velocity is fixed.

Let me parametrize. For Sherry, ground velocity $= (v_{sx} + 14, v_{sy})$, magnitude of water velocity $= 60$.

The ground velocity must point toward $(D/2, 264)$. So ground velocity $= t_S \cdot (D/2, 264)$ for some scalar $t_S > 0$ (this is like $1/\text{time}$... actually let me just say ground velocity $= k_S (D/2, 264)$).

Actually, let's use time. Let $T$ be the common time.

Sherry's ground velocity $= \frac{(D/2, 264)}{T}$.
Her water velocity $= \frac{(D/2, 264)}{T} - (14, 0) = (D/(2T) - 14, 264/T)$.
Magnitude: $(D/(2T) - 14)^2 + (264/T)^2 = 3600$.

Melanie's ground velocity $= \frac{(D/2 - D, 264)}{T} = \frac{(-D/2, 264)}{T}$.
Her water velocity $= \frac{(-D/2, 264)}{T} - (14, 0) = (-D/(2T) - 14, 264/T)$.
Magnitude: $(-D/(2T) - 14)^2 + (264/T)^2 = 6400$.

So we have two equations:
$(D/(2T) - 14)^2 + (264/T)^2 = 3600$ ... (1)
$(D/(2T) + 14)^2 + (264/T)^2 = 6400$ ... (2)

Subtract (1) from (2):
$(D/(2T) + 14)^2 - (D/(2T) - 14)^2 = 6400 - 3600 = 2800$.

Using $a^2 - b^2 = (a+b)(a-b)$ where $a = D/(2T)+14$, $b = D/(2T)-14$:
$(a+b)(a-b) = (2 \cdot D/(2T))(28) = (D/T)(28) = 28 D/T$.

So $28 D/T = 2800$, giving $D/T = 100$, so $T = D/100$.

Now add equations or substitute. Let me denote $u = D/(2T)$ and $w = 264/T$.

From $T = D/100$: $u = D/(2 \cdot D/100) = 100/2 = 50$. And $w = 264/T = 264 \cdot 100/D = 26400/D$.

Plug into (1): $(50 - 14)^2 + (26400/D)^2 = 3600$.
$36^2 + (26400/D)^2 = 3600$.
$1296 + (26400/D)^2 = 3600$.
$(26400/D)^2 = 2304$.
$26400/D = 48$ (taking positive root).
$D = 26400/48 = 550$.

Let me verify: $26400/48 = 550$. Yes, $48 \times 550 = 26400$. 

Let me double check with equation (2): $(50+14)^2 + (26400/D)^2 = 64^2 + 48^2 = 4096 + 2304 = 6400$. ✓

So $D = 550$.

Wait, let me double-check the setup. $26400/D = 48$, so $D = 550$. Let me verify equation (1) again: $(50-14)^2 = 36^2 = 1296$. $(26400/550)^2 = 48^2 = 2304$. Sum $= 3600 = 60^2$. ✓

Let me verify the whole scenario. $D = 550$, $T = D/100 = 5.5$ minutes.

Sherry starts at $(0,0)$, endpoint at $(275, 264)$. Distance $= \sqrt{275^2 + 264^2} = \sqrt{75625 + 69696} = \sqrt{145321} = 381.2...$. Hmm, let me compute. $381^2 = 145161$. $382^2 = 145924$. So it's between. Actually $\sqrt{145321}$. Let me check: $381.2^2 = 145313.44$. $381.21^2 \approx 145321$. So distance $\approx 381.21$ m. Ground speed $= 381.21/5.5 = 69.3$ m/min.

Sherry's water velocity $= (275/5.5 - 14, 264/5.5) = (50 - 14, 48) = (36, 48)$. Magnitude $= \sqrt{36^2 + 48^2} = \sqrt{1296 + 2304} = \sqrt{3600} = 60$. ✓

Melanie starts at $(550, 0)$, endpoint at $(275, 264)$. Ground velocity $= ((275-550)/5.5, 264/5.5) = (-275/5.5, 48) = (-50, 48)$. Water velocity $= (-50 - 14, 48) = (-64, 48)$. Magnitude $= \sqrt{64^2 + 48^2} = \sqrt{4096 + 2304} = \sqrt{6400} = 80$. ✓

Great, everything checks out. $D = 550$.

The answer is $550$.