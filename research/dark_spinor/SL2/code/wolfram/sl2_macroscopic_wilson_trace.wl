(* Independent radial integration and symbolic log-exponential moments. *)
(* Integrate a uniform squared projection over the allowed eigenvalue interval. *)
primitive[x_, p_] := x If[p == 1, Log[x] - 1, (Log[x] - 1)^2 + 1];
conditional[y_?NumericQ, eps_, p_] := Module[{split, high, low},
  split = Sqrt[(y - eps) (y + eps)];
  high = y + split;
  low = eps^2/high;
  If[split == 0, Log[y]^p, (primitive[high, p] - primitive[low, p])/(2 split)]
];
(* Keep the native y variable, in contrast to the Rust square-root map. *)
radial[eps_, p_] := NIntegrate[
   conditional[y, eps, p] Exp[-y] Sqrt[(y - eps) (y + eps)],
   {y, eps, eps + 1/10, eps + 1, Infinity}, WorkingPrecision -> 28, AccuracyGoal -> 17
  ]/NIntegrate[Exp[-y] Sqrt[(y - eps) (y + eps)],
   {y, eps, eps + 1/10, eps + 1, Infinity}, WorkingPrecision -> 28, AccuracyGoal -> 17];
Do[
  mu = radial[eps, 1];
  var = radial[eps, 2] - mu^2;
  Print["eps=", eps, ": mean=", N[mu, 15], ", variance=", N[var, 15]];
 , {eps, {1/10, 1/100, 1/1000}}];
(* At zero damping the projection norm squared is twice a unit exponential.
   Taking derivatives of its log moment generating function gives cumulants. *)
lim = FullSimplify[Table[D[p Log[2] + LogGamma[1 + p], {p, k}] /. p -> 0, {k, 1, 2}]];
If[lim =!= {Log[2] - EulerGamma, Pi^2/6}, Exit[1]];
Print["eps=0: ", lim, " = ", N[lim, 15]];
