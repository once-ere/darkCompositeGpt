Block[{x, y, w, q, m, eq, integrand, enhancement, density, root, earlier, later,
       tail60, tail100, a, interpolant, thermal, samples},
  a[x_] := Pi Sqrt[x]/10;
  integrand[a0_?NumericQ, q0_?NumericQ, w0_?NumericQ] :=
    If[w0 == 0, 0, Module[{z = a0/w0},
      4 w0^2 Exp[-w0^2]/Sqrt[Pi] If[q0 == 0 || z/q0 > 45, z, z/(1 - Exp[-z/q0])]
    ]];
  thermal[x0_?NumericQ] := NIntegrate[integrand[a[x0], 1, w], {w, 0, 10},
     AccuracyGoal -> 10, PrecisionGoal -> 10, Method -> {"LocalAdaptive", "SymbolicProcessing" -> 0}];
  samples = Table[{x0, thermal[x0]}, {x0, 10., 112., .5}];
  interpolant = Interpolation[samples, InterpolationOrder -> 3];
  enhancement[x0_?NumericQ] := interpolant[x0];
  tail60 = 2 NIntegrate[integrand[a[60.], q, w], {q, 0, 1}, {w, 0, 10},
    AccuracyGoal -> 9, PrecisionGoal -> 9]/60;
  tail100 = 2 NIntegrate[integrand[a[100.], q, w], {q, 0, 1}, {w, 0, 10},
    AccuracyGoal -> 9, PrecisionGoal -> 9]/100;
  eq[x_] := 6 (x/(2 Pi))^(3/2) Exp[-x] (1/2)^3/(2 Pi^2 (427/4)/45);
  density[m0_?NumericQ, start_, end_, tail_, goal_] := Module[
    {lambda = Sqrt[Pi/45] Sqrt[427/4] (12209 10^15) 2 (19 Pi/900)/m0, solution},
    solution = NDSolveValue[
      {y'[x] == enhancement[x] (1 - (lambda eq[x] y[x])^2)/x^2,
       y[start] == 1/(lambda eq[start])},
      y, {x, start, end},
      Method -> {"EquationSimplification" -> "Residual", "TimeIntegration" -> "IDA"},
      AccuracyGoal -> goal, PrecisionGoal -> goal, MaxSteps -> 100000];
    If[Head[solution] =!= InterpolatingFunction, Return[$Failed]];
    ((14456/5)/(1053672/10^11)) m0/(lambda (solution[end] + tail))
  ];
  root = m /. FindRoot[density[m, 14, 100, tail100, 9] == 0.120, {m, 17000}, PrecisionGoal -> 7];
  earlier = density[root, 12, 60, tail60, 8];
  later = density[root, 14, 100, tail100, 9];
  If[!NumericQ[root] || !NumericQ[earlier] || Abs[earlier - 0.120] > 10^-6, Exit[1]];
  Print["DS-G50 IDA M/TeV=", root/1000., " Omega_h2=", later, " alternative=", earlier];
];
