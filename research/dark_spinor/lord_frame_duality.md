# Lord’s dual frame derivatives and metric compatibility

## Dual connection signs

<!-- CLAIMS: C-001 -->
Let $d_a$ be a frame derivative that obeys the product rule. Frame labels $a,b,c,e,f$ range from 0 to 3. The coefficients $C_{ba}{}^e$ have field slot $b$, derivative slot $a$ and output slot $e$. Define the derivative of a frame covector $u_b$ as $D_a u_b=d_a u_b-C_{ba}{}^e u_e$. Extend $D_a$ on contractions by the Leibniz rule. For an upper frame vector $v^b$, require $D_a(u_bv^b)=d_a(u_bv^b)$ for any such covector. The connection terms must cancel under contraction. This requires $D_a v^b=d_a v^b+C_{ea}{}^b v^e$. The two signs agree with Lord’s Eqs. (4-17) and (4-18) (L-D41).

## Correct justification for metric skew-symmetry

<!-- CLAIMS: C-002 -->
Use constant frame metric $\eta_{be}$ of signature $(+---)$ and frame gamma matrices $\gamma_b$ with $\{\gamma_b,\gamma_e\}=2\eta_{be}I_4$. The anticommutator is $\{P,Q\}=PQ+QP$, and $I_4$ is the four-by-four identity. Write $\mathcal A_a$ for the spin connection with the derivative sign $d_a-\mathcal A_a$ on spinors. On matrices the spin derivative is $\mathcal D_a^{\rm spin}=d_a-[\mathcal A_a,\cdot]$ with $[P,Q]=PQ-QP$. Use Lord’s compatibility equation $\mathcal D_a^{\rm spin}\gamma_b=C_{ba}{}^f\gamma_f$ (L-D10, L-D11).

<!-- CLAIMS: C-003 -->
The matrix derivative kills the constant scalar multiple of $I_4$. Apply it to the anticommutator, keeping the order of both products. This gives
$$
0=\{C_{ba}{}^f\gamma_f,\gamma_e\}+
\{\gamma_b,C_{ea}{}^f\gamma_f\}=2(C_{bae}+C_{eab})I_4,
\qquad
C_{bae}=C_{ba}{}^f\eta_{fe}.
$$
The result $C_{bae}=-C_{eab}$ is the statement in (4-24). Its adjoining prose infers that $(d_a\gamma_b)\gamma_e=-\gamma_b(d_a\gamma_e)$. Constancy of the metric gives the differentiated anticommutator with all four products. The stronger two-product claim fails for a local spin similarity. In the checked witness $d_a\gamma_0=0$ and $d_a\gamma_1$ is a nonzero multiple of $\gamma_2$, so $d_a(\gamma_0\gamma_1)$ is nonzero (L-D42).

## Covector projection

<!-- CLAIMS: C-004 -->
Let $h_b{}^\mu$ be a nonsingular reference array, where $\mu$ is a coordinate component and $b$ a frame component. Its inverse is $e_\mu{}^b$. Lord’s (4-35) projects a coordinate covector as $u_b=h_b{}^\mu u_\mu$. The upper frame vector is $v^b=e_\mu{}^b v^\mu$, so $u_b v^b=u_\mu v^\mu$. The check uses nondiagonal reference arrays in both implementations and recovers the original covector by the inverse projection (L-D43).
