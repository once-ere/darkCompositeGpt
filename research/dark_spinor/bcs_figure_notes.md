# Dimensionless BCS benchmark figures

## Physical assumptions

<!-- CLAIMS: C-001 -->
Take a zero-temperature constant-gap shell as an illustrative model. Here $N_0$ is the constant density of states in the shell, $\omega_c$ is its half-width in energy, and $G_{\rm eff}>0$ is a projected constant attraction. The dimensionless coupling is $\lambda=N_0G_{\rm eff}$. Set $x=|\Delta|/\omega_c$, where $|\Delta|$ is the magnitude of the constant pairing gap.

## Gap curve

<!-- CLAIMS: C-002 -->
For the stationary branch, $1/\lambda=\operatorname{arsinh}(1/x)$ gives $x=1/\sinh(1/\lambda)$. The solid curve samples $0.05\leq\lambda\leq1$ at 191 points. The black dot at $\lambda=0.5$ has $x=0.275720564772$. Check DS-F01 compares the exported curve samples with the same formula as evaluated independently in Python.

## Grand potential curve

<!-- CLAIMS: C-003 -->
Let $\Omega(\Delta)$ be the reduced mean-field grand potential at the chosen gap and $\Omega(0)$ the unpaired reference. Its plotted vertical coordinate and the analytic integral used for sampling are (DS-F02)
$$
f(x)=\frac{\Omega(\Delta)-\Omega(0)}{N_0\omega_c^2}
=\frac{x^2}{\lambda}-2\int_0^1(\sqrt{t^2+x^2}-t)\,dt,
$$
$$
2\int_0^1(\sqrt{t^2+x^2}-t)\,dt
=\sqrt{1+x^2}-1+x^2\operatorname{arsinh}(1/x)
\qquad(x>0).
$$
The integral is zero at $x=0$. The dashed line marks $f=0$. The solid curve covers $0\leq x\leq 0.8$ at $\lambda=0.5$. The black dot marks the paired stationary solution, with $f=-0.037314720728$. Check DS-F02 compares the exported potential values with the independently evaluated analytic expression and checks the location of the lowest sampled value.

## Scope

<!-- CLAIMS: C-004 -->
These figures describe an assumed finite-density shell. The microscopic zeugon interaction, constituent-spin-singlet condensation, and a physical dark-sector parameter fit remain **NOT COMPUTED**.
