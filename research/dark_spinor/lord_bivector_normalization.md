# Lord Section 4: the bivector normalization

## Convention

<!-- CLAIMS: LB-001 -->
Lord's paper, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), defines the bivector on p. 435 immediately before Eq. (4-15). Use signature $\eta=\operatorname{diag}(1,-1,-1,-1)$, $\{\gamma^b,\gamma^c\}=2\eta^{bc}\mathbf 1_4$ and $\gamma_b=\eta_{bc}\gamma^c$. The symbol $\operatorname{tr}$ denotes the ordinary trace of a four-by-four matrix. The chosen directional derivative $d_a$ acts on matrix entries. Frame labels $a,b,c,d,e$ run from 0 through 3. Repeated labels are summed over the full range.

<!-- CLAIMS: LB-002 -->
For each $a$, the auxiliary coefficient $a_{acd}$ is antisymmetric in its last two labels. Its normalization and Lord's spin connection are
$$
\gamma^{cd}=\tfrac12[\gamma^c,\gamma^d],\qquad
\Gamma_a=\tfrac{g}{2}\,a_{acd}\gamma^{cd}.
$$
Here $g$ is Lord's nonzero coupling. Both $(c,d)$ and $(d,c)$ contribute equally. A sum restricted to $c<d$ uses $g$ in place of $g/2$ for the same coefficients.

## Derivation from Eqs. (4-15) and (4-19)

<!-- CLAIMS: LB-003 -->
Use $\gamma^{cd}=\gamma^c\gamma^d-\eta^{cd}\mathbf 1_4$. Move $\gamma_b$ through the two factors one at a time using the Clifford anticommutator. The scalar term commutes, and the terms with three gamma matrices cancel. The result is (L-D10)
$$
[\gamma^{cd},\gamma_b]=2(\delta^d{}_b\gamma^c-\delta^c{}_b\gamma^d).
$$
Contract with $g a_{acd}/2$. The first term gives $g a_{acb}\gamma^c$, and the second gives $-g a_{abd}\gamma^d$. Antisymmetry makes them equal. Therefore (L-D11)
$$
-[\Gamma_a,\gamma_b]=2g a_{abd}\gamma^d.
$$
In Eq. (4-19), Lord defines $C_{ba}{}^e$ by
$d_a\gamma_b-[\Gamma_a,\gamma_b]=C_{ba}{}^e\gamma_e$.
Since $\operatorname{tr}(\gamma_f\gamma^e)=4\delta_f{}^e$ (L-D02), tracing after multiplying by $\gamma^e$ gives the following formula in the stated normalization (L-D11, L-D12)
$$
C_{ba}{}^e=2g a_{ab}{}^e+\tfrac14\operatorname{tr}[(d_a\gamma_b)\gamma^e],
\qquad a_{ab}{}^e=a_{abd}\eta^{de}.
$$
The printed split in Eq. (4-20) uses $g a_{ab}{}^e$ and a derivative trace with prefactor one half. Dividing the full trace of Eq. (4-19) by four gives the coefficient independently of which name is used for the auxiliary field.

## A witness that preserves the Clifford relations

<!-- CLAIMS: LB-004 -->
Start with constant Dirac matrices and set $S(x)=\exp(x\gamma^{12}/2)$. Conjugation preserves the Clifford algebra. For $\gamma_b(x)=S(x)\gamma_b S(x)^{-1}$, differentiate at $x=0$. With $d_a=d/dx$ in this witness, $d_a\gamma_1=[\gamma^{12}/2,\gamma_1]=\gamma_2$. Its coefficient along $\gamma_2$ is exactly one. The standard trace $\operatorname{tr}[(d_a\gamma_1)\gamma^2]$ is four, so the one-quarter factor returns one and the printed one-half factor returns two (L-D12).

<!-- CLAIMS: LB-005 -->
For a second witness choose constant gamma matrices and a single auxiliary coefficient $a_{a12}=1$, $a_{a21}=-1$, at one fixed value of $a$ with $g=1$. With the full sum, $\Gamma_a=\gamma^{12}$. Eq. (4-19) therefore gives $C_{1a}{}^2=-2$, since $a_{a1}{}^2=-1$. Eq. (4-20)'s printed auxiliary term instead gives $-1$ (L-D11).

## Inverting the auxiliary field convention

<!-- CLAIMS: LB-006 -->
The inverse of Eq. (4-15) in the same full-sum convention is (L-D11)
$$
a_{abc}=-\frac{1}{4g}\operatorname{tr}(\gamma_{bc}\Gamma_a).
$$
For example, if $a_{a12}=1$ and $g=1$, its extraction uses $\gamma_{12}=\gamma^{12}$ and $(\gamma^{12})^2=-\mathbf 1_4$, whose trace is $-4$. The inverse trace directly extracts the coefficients from the spinor connection. 
