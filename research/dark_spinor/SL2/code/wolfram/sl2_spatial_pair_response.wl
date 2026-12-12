(* Independent symbolic Gaussian contraction and inverse-response replay. *)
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
(* Z is the observed normalized Fourier coordinate; W is an
   independent coordinate completing the Gaussian at a site. *)
ev[poly_] := Expectation[Expectation[Expand[poly], z \[Distributed] NormalDistribution[]],
  w \[Distributed] NormalDistribution[]];
site = a z+b w; v = a^2+b^2;
covariance = Expand[ev[(z^2-1) (site^4+2 vOther site^2)]];
If[Simplify[covariance-a^2(12 v+4 vOther)] =!= 0,Exit[1]];
Print["Exact Gaussian contraction: ",InputForm[covariance]];
(* Smoothed site variances replayed in DS-B98t at spatial time .25,
   with amplitude and phase independent in the fixed orientation. *)
{vs,vp} = {.15949127698917784,.42308492237813516};
slopes = {12 vs+4 vp,12 vp+4 vs};
spec = spectral[144]; {masses,amps,phases,vectors} = Transpose[spec];
Do[With[{k0 = mode[[1]], s = mode[[2]]},
  With[{step = Exp[-s/2] slopes,
     cov = {Total[amps/(k0^2+s+masses)],Total[phases/(k0^2+s+masses)]}/3},
    Print["k0=",k0,", spatial²=",s,": d inverse=",InputForm[step],
      ", d covariance=",InputForm[-cov^2 step]]]], {mode,{{0,1},{2,1},{1,4},{3,9}}}];
