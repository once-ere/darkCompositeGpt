(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/cartan_eh_frg.wl
   Compare stdout with results/cartan_eh_frg_wolfram.txt. *)
(* Installed Wolfram kernel. t is Log[k/k0]. The ODE uses IDA. *)
ClearAll["Global`*"];
(* For the regulator amplitude one, the threshold integrals are rational
   functions of the dimensionless cosmological coupling v. The other
   coupling u is dimensionless Newton coupling. *)
b1[v_] := (-16 - 24/2 + 20/(1 - 2 v) - 36/(1 - 2 v)^2)/(12 Pi);
b2[v_] := -(10/(1 - 2 v) - 12/(1 - 2 v)^2)/(24 Pi);
l1[v_] := (10/(1 - 2 v) - 8)/(4 Pi);
l2[v_] := -(20/6)/(8 Pi (1 - 2 v));
eta[u_, v_] := u b1[v]/(1 - u b2[v]);
flow[u_, v_] := {(2 + eta[u, v]) u, u (l1[v] + eta[u, v] l2[v]) - (2 - eta[u, v]) v};
(* At a nonzero Newton fixed point the anomalous dimension equals minus
   two. Eliminate u, then differentiate the original two-component flow to
   obtain its stability exponents. *)
uOf[v_] := -2/(b1[v] - 2 b2[v]);
vStar = v /. FindRoot[uOf[v] (l1[v] - 2 l2[v]) - 4 v == 0,
   {v, 19/100}, WorkingPrecision -> 65];
uStar = uOf[vStar];
jacobian = Transpose[{D[flow[u, v], u], D[flow[u, v], v]}] /. {u -> uStar, v -> vStar};
theta = -Eigenvalues[jacobian];
Print["g_star=", N[uStar, 14], " lambda_star=", N[vStar, 14],
   " theta=", N[theta, 12], " beta_max=", N[Max[Abs[flow[uStar, vStar]]], 4]];
If[Abs[uStar - 0.707320880987] > 10^-11 || Abs[vStar - 0.193200507151] > 10^-11 ||
   Max[Abs[flow[uStar, vStar]]] > 10^-58, Exit[1]];
final = 10;
(* Integrate a displaced trajectory with SUNDIALS IDA in log scale and
   compare its final distance with the fixed point. *)
solution = NDSolveValue[
   Thread[{u'[t], v'[t]} == flow[u[t], v[t]]] ~Join~
     {u[0] == N[uStar + 1/50], v[0] == N[vStar - 1/100]},
   {u, v}, {t, 0, final}, AccuracyGoal -> 10, PrecisionGoal -> 10,
   Method -> {"EquationSimplification" -> "Residual", "TimeIntegration" -> "IDA"}];
If[!MatchQ[solution, {_InterpolatingFunction, _InterpolatingFunction}], Exit[2]];
Print["t,g,lambda,distance_from_fixed_point"];
Do[vals = Through[solution[t]];
   Print[StringRiffle[ToString[InputForm[N[#, 12]]] & /@
       Join[{t}, vals, {Norm[vals - {uStar, vStar}]}], ","]], {t, {0, 2, 4, 6, 8, 10}}];
If[Norm[Through[solution[final]] - {uStar, vStar}] >= 2 10^-8, Exit[3]];
Exit[0];
