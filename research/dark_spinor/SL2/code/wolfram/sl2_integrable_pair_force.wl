(* Independent symbolic and numerical replay of the finite pair force. *)
m = 1/2; a = m^2; xm = 21/100; p = {3/10,-1/10,-1/5};
(* Here X has one constant zero mode and eigenvalue xm on mean-zero
   vectors. Compute the kinetic cubic correction before expansion. *)
B[phi_] := Table[Sum[(xm/6) ((phi[[i,1]]-phi[[j,1]])^2 +
    (phi[[i,2]]-phi[[j,2]])^2), {j, 3}], {i, 3}];
fields = Transpose[{ConstantArray[r,3], t p}];
chi = (Total[#^2]& /@ fields) - m^2;
sx = Dot[chi, B[fields]]/(4m);
d = D[sx,{t,2},r] /. {r->m,t->0};
If[d =!= xm p.p, Exit[1]];
Print["Kinetic cubic Hessian derivative = ", N[d,13]];
f0 = m a0/3; f1 = m (a1/2-a0/6);
check = Simplify[{a0-3 f0/m,a1-(2 f1+f0)/m}];
If[check =!= {0,0}, Exit[1]];
Print["Amplitude slope cancellation at both stencil eigenvalues: passed"];
(* Diagonalize the orthonormal Legendre recurrence matrix. The first
   components of its normalized eigenvectors give Gauss weights. *)
rule[n_, a_, b_] := Module[{off, matrix, eig, vec},
  off = N[Table[j/Sqrt[4 j^2 - 1], {j, n - 1}]];
  matrix = DiagonalMatrix[off, 1] + DiagonalMatrix[off, -1];
  {eig, vec} = Eigensystem[matrix];
  Transpose[{(a + b + (b - a) eig)/2, (b - a) vec[[All, 1]]^2}]];
(* Positive measures in the reference logarithmic mass coordinate.
   Each entry gives squared spectral mass followed by amplitude,
   phase and transverse-vector weights in this order. *)
spectral[n_] := Prepend[Cases[rule[n, 0., 1.], {u_, w_} :>
  Module[{ell, beta, ln, v, re0, a, p, t, im, jac},
    ell = (u/(1-u))^2;
    If[ell > 700., Nothing,
      beta = Sqrt[1 - Exp[-ell]]; ln = ell + 2 Log[1 + beta]; v = beta - beta^3/3;
      re0 = (-2 + beta ln)/(8 Pi^2);
      a = .02 - .05 Exp[-ell] - beta^2 re0; p = .02 - re0;
      t = .01 - (-16/9 + 2 beta^2/3 + v ln)/(8 Pi^2);
      im = {beta^3, beta, v}/(8 Pi); jac = 2 u/(1-u)^3;
      Prepend[w jac im/(Pi ({a, p, t}^2 + im^2)), Exp[ell]]]]],
  {0., 0., 50., 100.}];
(* Compute the curvature and phase covariance directly from quadrature
   weights. Integrate in the compact radial variable s=a u/(1-u). *)
nodes = spectral[192];
amps = nodes[[All,2]]; phases = nodes[[All,3]]; masses = nodes[[All,1]];
delta0 = 1/Total[Rest[amps]/Rest[masses]];
radial[u_?NumericQ] := Module[{s = a u/(1-u)}, s Total[phases/(s+masses)]/a];
answer = delta0 a^2 NIntegrate[radial[u],{u,0,.5,.9,.99,.999,1},
    Method->{"GlobalAdaptive","SymbolicProcessing"->0},
    AccuracyGoal->10, PrecisionGoal->9]/(32 Pi^2 m);
Print["Amplitude curvature at zero transfer = ", N[delta0,14]];
Print["Finite phase force = ", N[answer,14]];
If[!NumberQ[answer] || Abs[answer-.006860414515] > 10^-10, Exit[1]];
