(* Replay of the vector contribution to the uniform gap force.
   Compute the weight in the compactified log spectral variable. *)
m = 1/2; lambda = 2;
density[u_?NumericQ] := Module[{ell, beta, t, re, im},
  ell = (u/(1 - u))^2;
  beta = Sqrt[1 - Exp[-ell]];
  t = beta - beta^3/3;
  re = 1/100 - (-16/9 + 2 beta^2/3 + t (ell + 2 Log[1 + beta]))/(8 Pi^2);
  im = t/(8 Pi);
  2 u im/((1 - u)^3 Pi (re^2 + im^2))];
weight = 100 + NIntegrate[density[u], {u, 0, .5, .9, 1},
  WorkingPrecision -> 34, AccuracyGoal -> 18, PrecisionGoal -> 17];
Print["Total vector spectral weight = ", N[weight, 14]];

(* Integrate the endpoint kernel directly, in a coordinate v for
   the squared momentum fraction times k squared. *)
a = {m^2, m^2 + lambda^2, m^2 + 2 lambda^2};
integral = Integrate[v Total[{1, -2, 1}/(a + v)], {v, 0, Infinity}];
hard = -2 m integral/Pi^2;
Print["Fixed Lambda = ", lambda, ": J = ", N[integral, 14],
  ", hard k^2 T = ", N[hard, 14],
  ", gap log coefficient = ", N[3 weight hard/(16 Pi^2), 14]];
(* Direct evaluation of the original triangle at a finite hard momentum
   with x=(1-cos(t))/2 on one half of the symmetric interval. *)
k = 10000;
direct = -m/Pi^2 k^2 NIntegrate[
    With[{v = k^2 Sin[t]^2/4}, v Total[{1, -2, 1}/(a + v)] Sin[t]],
    {t, 0, 1/k, 10/k, 100/k, Pi/2},
    WorkingPrecision -> 36, AccuracyGoal -> 23, PrecisionGoal -> 20];
Print["k=", k, ": k^2 T = ", N[direct, 14]];
If[Abs[direct - hard] > 3 10^-6, Exit[1]];

(* Integrate the scaled radial and Feynman parameters together.
   Rust integrates the radial factor in closed form first. *)
prefactor = -3 m weight/(16 Pi^4);
Do[With[{ratio = NIntegrate[
    2 eta^4 u/((eta^2 + x (1 - x) u^2) (2 eta^2 + x (1 - x) u^2)),
    {x, 0, 1}, {u, 0, 1}, WorkingPrecision -> 24]},
  Print["Lambda/L = ", eta, ": gap L^2 coefficient = ", N[prefactor ratio, 14]]],
  {eta, {1/2, 1, 2}}];
Print["Unregulated triangle first: gap L^2 coefficient = ", N[prefactor/2, 14]];
