(* Independent amplitude Wick-square coefficient and zero-transfer benchmarks. *)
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
(* The total spectral mass includes logarithmic masses larger than
   machine-representable nu. Integrate it in the compact coordinate. *)
m = 1/2; components = 3;
coefficient = sa^2/(4 Pi^2 components^2);
Print["Amplitude total spectral weight = ", N[sa,14]];
Print["Wick-square variance log coefficient per unit L2 test norm = ", N[coefficient,14]];
If[Abs[coefficient - 13.555259611933] > 10^-9, Exit[1]];
(* For finite D(s) it is safe to use the spectral quadrature nodes and
   evaluate the outer radius adaptively in log(1+k/m). *)
nodes = spectral[192];
nu = nodes[[All,1]]; wa = nodes[[All,2]];
kernel[z_?NumericQ] := Module[{k = .5 (Exp[z]-1), d},
  d = Total[wa/(k^2+nu)];
  .5 Exp[z] k^3 d^2/(4 Pi^2 components^2)];
Do[With[{value = NIntegrate[kernel[z],{z,0,Log[1+2 L]},
    Method->{"GlobalAdaptive","SymbolicProcessing"->0},
    AccuracyGoal->9, PrecisionGoal->10]},
  Print["L=", L, ": zero-transfer variance density=", N[value,14]];
  If[!NumberQ[value], Exit[1]]],{L,{8,64,512,4096}}];
(* Exact one-coordinate moments for the centered quadratic chaos. *)
v = Expectation[(z^2-1)^2, z \[Distributed] NormalDistribution[]];
f = Expectation[(z^2-1)^4, z \[Distributed] NormalDistribution[]];
If[f/v^2 =!= 15, Exit[1]];
Print["Fourth moment bound factor = ", f/v^2];
