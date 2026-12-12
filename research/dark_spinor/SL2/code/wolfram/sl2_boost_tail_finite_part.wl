(* Independent replay of the one-boost subtraction in t = 1/cosh(r).
   Use exact input constants and evaluate the analytically subtracted
   integral directly. The same integrand works for all three cutoffs. *)
leading = Pi^3/(2 Sqrt[2]);
difference[t_] := (-t/(1 + Sqrt[(1-t) (1+t)]) - 2 - 2 t)/(1 + 2 t + 2 t^2);
limit = leading NIntegrate[difference[t], {t, 0, 1}, WorkingPrecision -> 35, AccuracyGoal -> 19, PrecisionGoal -> 19, MaxRecursion -> 25];
Print["log_coefficient=", N[leading, 17]];
Print["finite_part=", N[limit, 17]];

(* The angular shell density is weighted by the remaining Gaussian
   constraint g_1. Its variance is tau; use z=g_1/Sqrt[tau]. *)
Do[
  expectation = 2 NIntegrate[
    Exp[-z^2/2] (1 - tau z^2/2)^2/Sqrt[2 Pi],
    {z, 0, Sqrt[2/tau]}, WorkingPrecision -> 32
  ];
  Print["tau=", N[tau], " coefficient_ratio=", N[expectation, 17],
    " slope=", N[(expectation-1)/tau, 12]],
  {tau, {1/20, 1/100, 1/1000}}
];

(* Print a regulator comparison at the smallest displayed damping.
   Split the interval at epsilon to resolve the transition. *)
epsilon = 1/10^6;
expValue = leading NIntegrate[Exp[-epsilon/t] difference[t],
  {t,0,epsilon,1}, WorkingPrecision -> 35, AccuracyGoal -> 19, PrecisionGoal -> 19, MaxRecursion -> 25];
gaussValue = leading NIntegrate[Exp[-(epsilon/t)^2] difference[t],
  {t,0,epsilon,1}, WorkingPrecision -> 35, AccuracyGoal -> 19, PrecisionGoal -> 19, MaxRecursion -> 25];
hardValue = leading NIntegrate[difference[t], {t,epsilon,1},
  WorkingPrecision -> 35, AccuracyGoal -> 19, PrecisionGoal -> 19, MaxRecursion -> 25];
Print["at epsilon=10^-6: ", N[{expValue, gaussValue, hardValue}, 16]];
