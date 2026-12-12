(* Independent Euclidean position-space heat-kernel replay. *)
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
density[u_?NumericQ, channel_] := Module[{ell, e, beta, re0, re, im},
  ell = (u/(1-u))^2; e = If[ell > 120, 0, Exp[-ell]];
  beta = Sqrt[1-e]; re0 = (-2 + beta (ell+2 Log[1+beta]))/(8 Pi^2);
  re = If[channel == 1, 1/50-e/20-beta^2 re0, 1/50-re0];
  im = If[channel == 1, beta^3, beta]/(8 Pi);
  2 u im/((1-u)^3 Pi (re^2+im^2))];
sa = NIntegrate[density[u, 1], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
(* Evaluate the Gaussian spatial integral before the two Schwinger
   integrals. Unit norm test autocorrelation is exp(-r²/4). *)
space = Integrate[2 Pi^2 r^3 Exp[-a r^2/4],{r,0,Infinity},Assumptions->a>0];
If[Simplify[space-16 Pi^2/a^2] =!= 0, Exit[1]];
Print["Four-dimensional spatial Gaussian integral = ", InputForm[space]];
Print["Short distance coefficient = ",N[sa/(12 Pi^2),14]];
Print["Log variance coefficient = ",N[sa^2/(36 Pi^2),14]];
spec = spectral[144];
masses = Rest[spec[[All,1]]]; amps = Rest[spec[[All,2]]];
lap[t_] := Total[amps Exp[-Clip[t masses,{0.,300.}]]];
(* y=eps/u maps each heat time to a unit interval. The resulting
   denominator is (eps+y+z)^2, independent of Jacobian powers. *)
variance[eps_,n_] := Module[{points,cached},
  points = Join@@(rule[n,#[[1]],#[[2]]]& /@ Partition[{0.,.02,.2,.8,.95,.99,.999,.9999,1.},2,1]);
  cached = ({#[[1]],#[[2]] lap[eps (1/#[[1]]-1)]}& /@ points);
  Total[Flatten[Outer[Times,cached[[All,2]],cached[[All,2]]]]/
    Flatten[(eps+Outer[Plus,cached[[All,1]],cached[[All,1]]])^2]]/(72 Pi^2)];
checks = {variance[.25,52],variance[1./64,52]};
Print["Gaussian test variances at epsilon=(.25,1/64): ",InputForm[checks]];
If[Max[Abs[checks-{.135742495,2.256408641}]] > 1*^-8, Exit[1]];
