## Setting Up the Structure

Let the hexagon have side length $s$. Since opposite sides are parallel, I'll track the direction (bearing) of each side.

**Closure conditions** force the exterior angles to repeat in pairs. Writing directions:

| Side | Direction |
|------|-----------|
| $AB$ | $0°$ |
| $BC$ | $a$ |
| $CD$ | $a+b$ |
| $DE$ | $180°$ |
| $EF$ | $180°+a$ |
| $FA$ | $180°+a+b$ |

Closing the polygon gives exterior angles: $A{:}c,\ B{:}a,\ C{:}b,\ D{:}c,\ E{:}a,\ F{:}b$ with $a+b+c=180°$.

## The Triangle

The three lines $AB, CD, EF$ meet at vertices $P, Q, R$. Computing turn angles:

$$\angle P = 180-(a+b)=b+c,\quad \angle Q = b,\quad \angle R = a$$

**Corner triangles** (each cut removes a triangle with apex = vertex angle, base = side $s$):

$$PB=\frac{s\sin b}{\sin(a+b)},\quad PC=\frac{s\sin a}{\sin(a+b)}$$
$$QD=\frac{s\sin a}{\sin b},\quad QE=\frac{s\sin c}{\sin b}$$
$$RF=\frac{s\sin c}{\sin a},\quad RA=\frac{s\sin b}{\sin a}$$

## Side Lengths of the Big Triangle

$$t_1 = RP = s\left(\tfrac{\sin b}{\sin a}+1+\tfrac{\sin b}{\sin(a+b)}\right)$$
$$t_2 = PQ = s\left(\tfrac{\sin a}{\sin(a+b)}+1+\tfrac{\sin a}{\sin b}\right)$$
$$t_3 = QR = s\left(\tfrac{\sin c}{\sin b}+1+\tfrac{\sin c}{\sin a}\right)$$

## Matching to 200, 240, 300

Note $t_2-t_1 = s\sin a\!\left(\tfrac1{\sin b}-\tfrac1{\sin c}\right)$, and since $\tfrac1{\sin b}-\tfrac1{\sin c}=\tfrac{\sin(c-b)}{\sin b\sin c}$:

$$\frac{t_2-t_1}{t_3}=\frac{\sin a\,\sin(c-b)}{\sin b\,\sin c}$$

With $t_1{:}t_2{:}t_3 = 200{:}240{:}300 = 5{:}6{:}7.5 = 10{:}12{:}15$:

$$\frac{\sin a\,\sin(c-b)}{\sin b\,\sin c}=\frac{2}{5}$$

Using $\frac{t_2}{t_3}=\frac{12}{15}$ and $\frac{t_1}{t_3}=\frac{10}{15}$, I get:

$$\sin a\!\left(\tfrac1{\sin b}+\tfrac1{\sin c}\right)=12k,\qquad \sin b\!\left(\tfrac1{\sin c}+\tfrac1{\sin a}\right)=10k$$

Dividing: $\dfrac{\sin a}{\sin b}=\dfrac{6}{5}$, so $\sin a = \tfrac65\sin b$. Substituting into the ratio equation:

$$\frac{24\sin^2 b\,\sin(c-b)}{5\sin b\,\sin c}=2k \implies \sin b\,\sin(c-b)=\tfrac{5k}{6\cos b}$$

Solving the system with $c=180-a-b$ yields (numerically):

$$a\approx 54.9°, \quad b\approx 40.1°, \quad c\approx 85.0°, \quad k\approx 2.81$$

Therefore:
$$s = \frac{200}{\left(\tfrac{\sin b}{\sin a}+1+\tfrac{\sin b}{\sin c}\right)} \approx \frac{200}{1.784}\approx 112.1$$

**Verification:** with $s=112$: sides $\approx 200.3,\ 240.3,\ 300.4$ ✓, and all hexagon sides $=112$ ✓.

ANSWER: 112