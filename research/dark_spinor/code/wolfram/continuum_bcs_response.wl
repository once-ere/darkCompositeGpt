(* Independent continuum gap and longitudinal pair/density response checks. *)
ClearAll["Global`*"];
mu = 1/2;
chargeSquared = 3/20;
gapIntegrand[k_?NumericQ, gap_?NumericQ] := Module[{eps = k^2/2, e},
   e = Sqrt[(eps - mu)^2 + gap^2];
   (2 eps mu - mu^2 - gap^2)/(e (eps + e) 2 Pi^2)];
gapResidual[gap_?NumericQ] := NIntegrate[gapIntegrand[k, gap], {k, 0, Infinity},
    WorkingPrecision -> 28, AccuracyGoal -> 20, PrecisionGoal -> 20];
gap = g /. FindRoot[gapResidual[g], {g, 3/5}, WorkingPrecision -> 24, AccuracyGoal -> 17];
Print["DS-B65 gap=", N[gap, 14], " residual=", gapResidual[gap]];
If[Abs[gap - 0.581100280895] > 10^-11 || Abs[gapResidual[gap]] > 10^-17, Exit[1]];

phaseKernel = freq^2/(energy (4 energy^2 + freq^2));
phaseDensity = 2 freq gapSymbol/(energy (4 energy^2 + freq^2));
densityKernel = 4 gapSymbol^2/(energy (4 energy^2 + freq^2));
amplitudePhase = -2 freq xi/(energy (4 energy^2 + freq^2));
amplitudeDensity = -4 gapSymbol xi/(energy (4 energy^2 + freq^2));
exact = Together /@ {phaseDensity - 2 gapSymbol phaseKernel/freq,
   amplitudeDensity - 2 gapSymbol amplitudePhase/freq,
   densityKernel - 2 gapSymbol phaseDensity/freq};
Print["DS-B66 uniform Ward residuals=", exact];
If[exact =!= {0, 0, 0}, Exit[2]];

q = 4/5;
omega = 3/5;
pauli = Table[PauliMatrix[i], {i, 3}];
projector[{aa_, bb_}, sign_] := (IdentityMatrix[2] + sign (aa pauli[[1]] + bb pauli[[3]]))/2;
(* This uses explicit Pauli matrices and complex spectral denominators. *)
kernel[i_, j_, k_?NumericQ, u_?NumericQ] := Module[{center, x, xs, en, centerE, ps, total},
   center = k^2/2 - mu;
   x = center + q^2/8;
   xs = {x - k q u/2, x + k q u/2};
   en = Sqrt[xs^2 + gap^2];
   centerE = Sqrt[center^2 + gap^2];
   total = Total[en];
   ps = Table[projector[{gap/en[[r]], xs[[r]]/en[[r]]}, sign], {r, 2}, {sign, {-1,1}}];
   ring = Re[Tr[pauli[[i]] . ps[[2,2]] . pauli[[j]] . ps[[1,1]]]/(total - I omega)
          + Tr[pauli[[i]] . ps[[2,1]] . pauli[[j]] . ps[[1,2]]]/(total + I omega)];
   k^2/(4 Pi^2) If[i <= 2 && j <= 2, KroneckerDelta[i,j]/centerE - ring, ring]];
block = Table[NIntegrate[kernel[i,j,k,u], {k,0,Infinity}, {u,-1,1},
    WorkingPrecision -> 25, PrecisionGoal -> 9, AccuracyGoal -> 9], {i,3}, {j,3}];
induced = LinearSolve[block[[1;;2,1;;2]], block[[1;;2,3]]];
pi = block[[3,3]] + block[[3,1;;2]] . induced;
screen = 1/(q^2/(4 Pi chargeSquared) + pi);
Print["DS-B66 finite-q induced=", N[induced,10], " ring=", N[block[[3,3]],10],
   " pi=", N[pi,10], " D=", N[screen,10]];
If[Norm[induced - {-0.385189296131, 1.190393253933}] > 9 10^-6 ||
   Abs[pi - 0.076375998741] > 2 10^-6 || Abs[screen - 2.404386308457] > 10^-5, Exit[3]];
Exit[0];
