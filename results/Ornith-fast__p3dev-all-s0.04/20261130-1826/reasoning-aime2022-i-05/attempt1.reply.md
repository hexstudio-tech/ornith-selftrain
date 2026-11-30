## Setting Up Coordinates

Let the south bank be at $y = 0$ and north bank at $y = 264$. The river flows east at 14 m/min.

- **Sherry** starts at $(0, 0)$, swim speed 60
- **Melanie** starts at $(D, 0)$, swim speed 80

## Equidistant Condition

Let the target point be $P = (x, 264)$. Setting distances equal:

$$x^2 + 264^2 = (x-D)^2 + 264^2 \implies x = \frac{D}{2}$$

## Ground Velocity Equations

Ground velocity = water velocity + swim velocity. Writing the speed equation for each swimmer (with time $t$, and $a = D/2$):

**Sherry** (displacement $(a, 264)$):
$$\left(\frac{a}{t} - 14\right)^2 + \left(\frac{264}{t}\right)^2 = 3600$$

**Melanie** (displacement $(-a, 264)$):
$$\left(\frac{a}{t} + 14\right)^2 + \left(\frac{264}{t}\right)^2 = 6400$$

## Solving

Subtracting Sherry from Melanie:

$$\frac{56a}{t} = 2800 \implies \frac{a}{t} = 50$$

Substituting into Sherry's equation:

$$(50 - 14)^2 + \frac{264^2}{t^2} = 3600$$
$$1296 + \frac{69696}{t^2} = 3600$$
$$\frac{69696}{t^2} = 2304 \implies t^2 = 30.25 \implies t = 5.5$$

Therefore:
$$D = 2a = 2(50t) = 100(5.5) = 550$$

## Verification

- **Target point:** $(275, 264)$
- **Sherry:** ground velocity $(50, 48)$ → swim $(36, 48)$, speed $= 60$ ✓
- **Melanie:** ground velocity $(-50, 48)$ → swim $(-64, 48)$, speed $= 80$ ✓
- Both take $t = 5.5$ min; distances equal ✓

ANSWER: 550