Block[{u, x, a, eq, density, root, earlier, later},
  a = Sqrt[Pi/45] Sqrt[427/4] (12209 10^15) 2 (19 Pi/900);
  eq[x_] := 6 (x/(2 Pi))^(3/2) Exp[-x] (1/2)^3/(2 Pi^2 (427/4)/45);
  density[m_?NumericQ, start_, end_, goal_] := Module[{lambda = a/m, solution},
    solution = NDSolveValue[
      {u'[x] == (1 - (lambda eq[x] u[x])^2)/x^2, u[start] == 1/(lambda eq[start])},
      u, {x, start, end},
      Method -> {"EquationSimplification" -> "Residual", "TimeIntegration" -> "IDA"},
      AccuracyGoal -> goal, PrecisionGoal -> goal, MaxSteps -> 100000];
    If[Head[solution] =!= InterpolatingFunction, Return[$Failed]];
    ((14456/5)/(1053672/10^11)) m/(lambda (solution[end] + 1/end))
  ];
  root = m /. FindRoot[density[m, 14, 100, 9] == 0.120, {m, 9000}, PrecisionGoal -> 7];
  earlier = density[root, 12, 60, 8];
  later = density[root, 14, 100, 9];
  If[!NumericQ[root] || !NumericQ[earlier] || Abs[earlier - 0.120] > 10^-6, Exit[1]];
  Print["DS-G41 IDA M/TeV=", root/1000., " Omega_h2=", later, " earlier=", earlier];
];
