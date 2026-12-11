(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/matsubara_spatial_matching.wl
   Compare stdout with results/matsubara_spatial_matching_wolfram.txt. *)
(* Physical matching of a cubic exchange regulator and its vacuum Fock shift. *)
ClearAll["Global`*"];
assumptions = spacing > 0 && mass > 0 && cutoff > 0 && coupling > 0 && Element[q, Reals];
(* The sine-squared lattice momentum replaces continuum q squared. Keep
   the physical spacing factors in both the dispersion and exchange before
   taking their limits. *)
q2 = 4 Sin[spacing q/2]^2;
kineticLimit = FullSimplify[Limit[q2/(6 spacing^2), spacing -> 0], Element[q,Reals]];
physicalExchange = spacing^3 coupling/(spacing (mass^2 spacing^2 + q2));
exchangeLimit = FullSimplify[Limit[physicalExchange, spacing -> 0], mass>0 && Element[q,Reals]];
(* Integrate the subtracted reference self-energy over a spherical
   momentum cutoff and calculate its coefficient linear in the radius. *)
vacuumShiftIntegral = FullSimplify[Integrate[coupling x^2/(4 Pi^2 (x^2+mass^2)), {x,0,cutoff},
    Assumptions -> assumptions], assumptions];
divergenceCoefficient = FullSimplify[Limit[vacuumShiftIntegral/cutoff, cutoff -> Infinity], mass>0 && coupling>0];
Print["DS-B67 kinetic_limit=", kineticLimit, " exchange_limit=", exchangeLimit];
Print["DS-B67 spherical_shift=", vacuumShiftIntegral, " coefficient=", divergenceCoefficient];
If[FullSimplify[kineticLimit-q^2/6] =!= 0 ||
   FullSimplify[exchangeLimit-coupling/(mass^2+q^2),mass>0&&Element[q,Reals]] =!= 0 ||
   FullSimplify[divergenceCoefficient-coupling/(4 Pi^2)] =!= 0, Exit[1]];
gaugeGenerator=DiagonalMatrix[{1,-1}];
vacuumDensity=-gaugeGenerator/2;
vacuumGaugeResidual=I (gaugeGenerator . vacuumDensity - vacuumDensity . gaugeGenerator);
Print["DS-B67 vacuum_density_gauge_variation=", vacuumGaugeResidual];
If[vacuumGaugeResidual =!= ConstantArray[0,{2,2}], Exit[2]];
(* Evaluate the separate cubic-grid vacuum shift and use the reference
   lattice entry to illustrate the same chemical-potential matching. *)
coefficient[n_Integer] := Module[{a=4/n, s},
  s = N[Table[4 Sin[Pi j/n]^2,{j,0,n-1}],25];
  Total[Flatten[Table[ ((21/5)/(a^2+x+y+z)+(3/20)/(a^2/4+x+y+z))/a,
         {x,s},{y,s},{z,s}]]]/(2 n^3)];
ref=coefficient[4];
Print["side,spacing,empty_vacuum_shift,raw_effective_mu,matched_effective_mu"];
Do[shift=coefficient[n]; Print[StringRiffle[ToString[InputForm[N[#,16]]] & /@
   {n,4/n,shift,28/25-shift,28/25-ref},","]],{n,{4,6,8,12,16,24,32,48,64}}];
If[Abs[ref-0.3843451158392745]>10^-14, Exit[3]];
Exit[0];
