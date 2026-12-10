# Lord Section 4: reference frame indices

## What the frame indices mean

<!-- CLAIMS: C-001 -->
Use Lord's printed pages 436–437 of *General relativity from gauge invariance* (1971). Let $a,b=0,1,2,3$ label a frame and $\mu,\nu,\rho=0,1,2,3$ label components in a second basis, which will be a coordinate basis in the worked example. A frame is a choice of four linearly independent directions at each point. The invertible array $h_a{}^\mu$ converts frame directions to components in the second basis. Its inverse is $h_\mu{}^a$. Write $d_a$ for the original directional derivative, and set $d_\mu=h_\mu{}^a d_a$. For a vector with frame components $v^b$, define $v^\rho=h_b{}^\rho v^b$. Use the frame metric $\eta_{ab}=\operatorname{diag}(1,-1,-1,-1)$.

## Metric and inverse frame, Eqs. (4-33)–(4-36)

<!-- CLAIMS: C-002 -->
The reference vectors are the four columns indexed by $\mu$ in the array with entries $h_a{}^\mu$. Their scalar products are $g^{\mu\nu}=h_a{}^\mu\eta^{ab}h_b{}^\nu$. Taking the inverse gives $g_{\mu\nu}=h_\mu{}^a\eta_{ab}h_\nu{}^b$. Multiplying by the two frame factors then gives $h_a{}^\mu g_{\mu\nu}h_b{}^\nu=\eta_{ab}$. For a covector $v_\mu$, its frame value is $v_a=h_a{}^\mu v_\mu$. Check L-D13 verifies the metric and frame identities for the example below.

## Compatible derivatives, Eqs. (4-37) and (4-38)

<!-- CLAIMS: C-003 -->
Let $C_{ba}{}^c$ be the connection on the lower frame index $b$, with the minus sign for a lower index used in Lord's Eq. (4-17). Let $\Gamma^\rho{}_{\mu a}$ be the connection on upper second-basis components with $a$ denoting the direction of differentiation. Use the plus sign on the upper index and the minus sign on the lower index. The condition that transports the conversion array consistently is
$$
D_a h_b{}^\rho
=d_a h_b{}^\rho-C_{ba}{}^c h_c{}^\rho
+\Gamma^\rho{}_{\mu a}h_b{}^\mu=0.
$$
The derivative term in the scan of Eq. (4-37) is $d_a h_a{}^\rho$. That term must differentiate the same row $b$ as on the left. Otherwise its contribution does not even carry the free index $b$. Check L-D14 compares the printed and corrected derivatives on a nonconstant frame in both Python and Wolfram.

<!-- CLAIMS: C-004 -->
For an upper component, the companion formula is
$$
D_a v^\rho=d_a v^\rho+\Gamma^\rho{}_{\mu a}v^\mu .
$$
The scan of Eq. (4-38) prints $\mu$ as the upper index on the left, but $\mu$ is summed on the right. The free index on both sides is $\rho$. To obtain the formula, differentiate $v^\rho=h_b{}^\rho v^b$ with the product rule. Substitute the relation for $d_a h_b{}^\rho$ from the conversion-array equation. The term involving $\Gamma^\rho{}_{\mu a}$ cancels when added to $d_a v^\rho$. The result is $D_a v^\rho=h_b{}^\rho (d_a v^b+C_{ca}{}^b v^c)$. Check L-D15 verifies this equality for the example.

## Commutator in the second basis, Eq. (4-39)

<!-- CLAIMS: C-005 -->
A commutator is $[P,Q]=PQ-QP$. Define $X_{ab}{}^c$ by $[d_a,d_b]=X_{ab}{}^c d_c$. Evaluate $[h_\mu{}^a d_a,h_\nu{}^b d_b]$ on a test function using the product rule. The two derivative-of-coefficient terms give
$$
[d_\mu,d_\nu]=Y_{\mu\nu}{}^\rho d_\rho,\qquad
Y_{\mu\nu}{}^\rho=h_\mu{}^a h_\nu{}^b X_{ab}{}^c h_c{}^\rho
+(d_\mu h_\nu{}^c-d_\nu h_\mu{}^c)h_c{}^\rho.
$$
Check L-D16 verifies cancellation in the coordinate basis of the following example while its original frame commutator remains nonzero.

## Worked example

<!-- CLAIMS: C-006 -->
In coordinates $(t,x,y,z)$ take $d_0=\partial_t$, $d_1=e^t\partial_x$, $d_2=\partial_y$, $d_3=\partial_z$, so $h=\operatorname{diag}(1,e^t,1,1)$. Take $C_{ba}{}^c=0$ for this example. The compatible connection has $\Gamma^1{}_{1\,0}=-1$ with coordinate component labels numbered from zero. The derivative of $h_1{}^1$ along $d_0$ is $e^t$ and cancels the corresponding connection term. The printed derivative $d_0 h_0{}^1$ gives zero by itself, leaving the nonzero residual $-e^t$. Meanwhile $[d_0,d_1]=d_1$. Passing to the second basis gives coordinate derivatives, since $d_x=e^{-t}d_1=\partial_x$. Both contributions to $Y_{t x}{}^x$ can be read directly: $1$ from the projected frame bracket and $-1$ from the derivative of $e^{-t}$ (L-D14, L-D16).

<!-- CLAIMS: C-007 -->
The separate Python example uses $h=\operatorname{diag}(1,1+t,1,1)$ at $t=2$ and rational arithmetic. The Wolfram example keeps $t$ symbolic with $e^t$. The corrected derivatives agree in both witnesses. These tests concern index consistency and change of basis. The subsequent curvature and torsion identities in Lord's Section 4 remain outside this report (L-D13, L-D14, L-D15, L-D16).
