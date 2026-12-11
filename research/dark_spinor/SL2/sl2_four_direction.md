# Temporal and spatial coframe terms from four-direction SL2 refinement

## Fine graph and angular covariance

<!-- CLAIMS: C-001 -->
Use the coordinate unit box $[0,1]^4$ with fine spacing $h=1/(4N)$ for integer $N\ge3$. Select links of direction $\mu\in\{0,1,2,3\}$ whose four integer anchor coordinates are $4j+\mu$, with $j$ ranging independently from $1$ to $N-2$ in each coordinate. Direction zero is time. No elementary plaquette contains two selected links. In the same class distinct anchors differ by at least four steps, and in different classes they differ in all four coordinates. Each direction has limiting selected anchor density $1/(4h)^4$. Keep every other transporter at the identity (DS-G97q, DS-G97r).

<!-- CLAIMS: C-002 -->
Use the conformal coframe $s(x)I_4$ with identity $I_4$, positive $s$, and $c(x)=s(x)^2$. A coframe is the linear map from coordinate to Lorentz-frame components. Restrict $c$ to a smooth family bounded away from zero with uniformly bounded first and second derivatives. Omit matter and set the cosmological term to zero. For a selected link in direction $\mu$ and its two faces in a complementary direction $\nu$, the coefficient difference in the phase has magnitude $h^2|c(x)-c(x-h\hat{\boldsymbol\nu})|/(2\kappa)$, where $\hat{\boldsymbol\nu}$ is the coordinate unit vector and $\kappa>0$ is the gravitational coupling. This coefficient multiplies a component of $L-L^{-1}$, with $L$ the Lorentz matrix of the complex determinant-one spin transporter. Its orientation sign drops out of the diagonal covariance (DS-G97f, DS-G97p, DS-G97r).

<!-- CLAIMS: C-003 -->
At fixed boost rapidity $r$, let $C=\cosh r$, $S=\sinh r$, and let $\boldsymbol n$ and $R$ be an independent uniform unit boost direction and spatial rotation. Write $B=I_3+(C-1)\boldsymbol n\boldsymbol n^{\mathsf T}$ for the spatial block of the boost. For spatial indices $i,j$ with $i<j$, let $X_{0i}=L^0{}_i+L^i{}_0$ and $X_{ij}=L^i{}_j-L^j{}_i$. They are
$$
 X_{0i}=S[n_i+(R^{\mathsf T}\boldsymbol n)_i],\qquad X_{ij}=(BR)_{ij}-(BR)_{ji}.
$$
Their means and distinct-component covariances are zero. Each boost component has variance $2S^2/3$ and each rotation component has variance $2/3+2S^2/9$. For the second result use $\langle R_{aj}R_{bi}\rangle=\delta_{ab}\delta_{ij}/3$, with $\delta$ the Kronecker delta and brackets denoting angular averaging. Then $B^2=I_3+S^2\boldsymbol n\boldsymbol n^{\mathsf T}$ and $\langle n_i^2\rangle=1/3$. Boost–rotation covariance vanishes by reversing $\boldsymbol n$. Signed coordinate axes and proper signed-permutation matrices reproduce the required second moments in both programs (DS-G97r).

## Conditional continuum action

<!-- CLAIMS: C-004 -->
For direction $\mu$ take damping $\epsilon_\mu=\lambda_\mu h$ with fixed $\lambda_\mu>0$ and divide each integral by its damped zero-phase Haar mass. Link inversion preserves the damping and negates the phase, so its mean exponential is real. It equals $1-O(h^4)$ and is positive for sufficiently small $h$. The phase coefficients are $O(h^3)$ and the angular components grow at most as $\cosh r$. The normalized Haar law has bounded $\epsilon_\mu^4\langle\cosh^4 r\rangle$ and satisfies $\epsilon_\mu^2\langle\sinh^2r\rangle\to6$. The local negative logarithm is therefore half the phase variance up to $O(h^8)$, uniformly on the stated smooth family. These remainders sum to zero in the limit. Each scaled variance tends to four for a time-space pair and $4/3$ for a spatial pair (DS-G97m, DS-G97q, DS-G97r).

<!-- CLAIMS: C-005 -->
Writing $\partial_\nu c$ for the coordinate derivative and $d^4x$ for coordinate volume, the Riemann sum yields the conditional induced action
$$
 \mathcal I[c]=\frac{1}{256\kappa^2}\int_{[0,1]^4}\sum_{\mu\ne\nu}
 \frac{b_{\mu\nu}}{\lambda_\mu^2}(\partial_\nu c)^2\,d^4x .
$$
The sum is over ordered direction pairs, with $b_{\mu\nu}=1/2$ when either direction is time and $b_{\mu\nu}=1/6$ otherwise. The factor $1/256$ comes from the anchor density in each class. All four derivative coefficients in this negative logarithm are nonnegative (DS-G97q, DS-G97r).

<!-- CLAIMS: C-006 -->
For equal damping ratios $\lambda_\mu=\lambda$ the coefficient of $(\partial_0 c)^2$ is $3/(512\kappa^2\lambda^2)$ and the coefficient of each $(\partial_j c)^2$ is $5/(1536\kappa^2\lambda^2)$. The time-to-space ratio is $9/5$. Setting the three spatial ratios to $\lambda_s$ and the time ratio to $\lambda_0=\sqrt{3/7}\lambda_s$ makes those four coefficients equal and positive. For $c(x)=1+0.2\sin(2\pi x_\nu)$ and $\kappa=\lambda_s=1$, the equal-damping time and space values are approximately $0.0046263771$ and $0.0025702095$. The figure compares the ratio of finite-spacing quadratic terms under the two damping choices. The result uses disjoint selected links and a conformal family. The joint nonfactorizing gauge measure with all fine links and general coframes integrated is NOT COMPUTED here (DS-G97r).
