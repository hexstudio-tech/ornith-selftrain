## Setting Up the Problem

Let the hexagon have side length $s$. Since opposite sides are parallel, I can represent the six side directions as $\vec{u_1}, \vec{u_2}, \vec{u_3}, -\vec{u_1}, -\vec{u_2}, -\vec{u_3}$, where:
- $AB \parallel DE$ (direction $\vec{u_1}$)
- $BC \parallel EF$ (direction $\vec{u_2}$)  
- $CD \parallel FA$ (direction $\vec{u_3}$)

Letting $\alpha_1, \alpha_2, \alpha_3$ be the direction angles, I set $x = \alpha_2 - \alpha_1$ and $y = \alpha_3 - \alpha_2$. Computing exterior angles gives interior angles:
$$A = D = x+y, \quad B = E = 180°-x, \quad C = F = 180°-y$$

## The Big Triangle

Extending $AB$, $CD$, $EF$ creates triangle $PQR$ where the hexagon is the triangle with three corners cut off. The triangle's angles are:
$$P = A + F - 180° = x, \quad Q = B + C - 180° = 180°-x-y, \quad R = D + E - 180° = y$$

Let the sides be $a$ (opposite $P$), $b$ (opposite $Q$), $c$ (opposite $R$). By the Law of Sines with $k = 2R$:
$$a = k\sin x, \quad b = k\sin(x+y), \quad c = k\sin y$$

## Finding the Side Length

Consider side $PQ$ (on line $AB$), which equals $PA + AB + BQ$. Using the Law of Sines on the corner triangles:
$$PA = \frac{s\sin y}{\sin x}, \qquad BQ = \frac{s\sin y}{\sin(x+y)}, \qquad AB = s$$

Since $PQ = c = k\sin y$:
$$k\sin y = \frac{s\sin y}{\sin x} + s + \frac{s\sin y}{\sin(x+y)}$$

Dividing by $\sin y$:
$$k = s\left(\frac{1}{\sin x} + \frac{1}{\sin y} + \frac{1}{\sin(x+y)}\right)$$

Substituting $\frac{1}{\sin x} = \frac{k}{a}$, $\frac{1}{\sin y} = \frac{k}{c}$, $\frac{1}{\sin(x+y)} = \frac{k}{b}$:
$$k = sk\left(\frac{1}{a} + \frac{1}{b} + \frac{1}{c}\right) \implies \boxed{\frac{1}{s} = \frac{1}{a} + \frac{1}{b} + \frac{1}{c}}$$

**Verification (regular hexagon):** With $x=y=60°$, the triangle is equilateral with $a=b=c=t$, giving $s = t/3$. Direct computation confirms extending alternate sides of a regular hexagon gives a triangle of side $3s$. ✓

## Computing the Answer

With $a = 200$, $b = 240$, $c = 300$ (the formula is symmetric, so order doesn't matter):
$$abc = 200 \cdot 240 \cdot 300 = 14{,}400{,}000$$
$$ab + bc + ca = 48{,}000 + 72{,}000 + 60{,}000 = 180{,}000$$
$$s = \frac{abc}{ab+bc+ca} = \frac{14{,}400{,}000}{180{,}000} = 80$$

ANSWER: 80