(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_formation_clock.wl
   Compare stdout with results/neutral_formation_clock_wolfram.txt. *)
(* DS-G95 and DS-G96. Independent exact formula and SUNDIALS IDA. *)
thc=.184442650174; a=thc*.176453581910; b=.122891512656;
cutoff=1000.;
h = Sqrt[4 Pi^3 106.75/45] (cutoff thc/.5)^2/1.2209*10^-19;
r=cutoff/h;
(* Rescale the amplitude and time for a linear passage through the thermal
   onset. The prescribed nonzero seed initializes the amplitude equation. *)
scale=(a/r)^(1/4)/Sqrt[b];
seed=10.^-8/scale;
dawson[u_?NumericQ]:=Exp[-u^2] Sqrt[Pi] Erfi[u]/2;
(* The analytic solution uses the inverse squared amplitude and the Dawson
   integral. Compare the crossing obtained from it with the IDA
   trajectory. *)
exact[u_?NumericQ]:=1/Sqrt[Exp[-u^2]/seed^2+2 dawson[u]];
uHalf=u/.FindRoot[exact[u]==Sqrt[u]/2,{u,4.,5.},Method->"Brent"];
method={"EquationSimplification"->"Residual","TimeIntegration"->"IDA"};
sol=NDSolveValue[{ell'[p]==p-Exp[2 ell[p]],ell[0]==Log[seed]},ell,{p,0,uHalf},
    Method->method,AccuracyGoal->11,PrecisionGoal->10,MaxSteps->100000];
Print["DS-G95 wolfram_Hc=",h," rate_over_Hc=",r];
Print["DS-G96 wolfram_half_u=",uHalf," half_n=",uHalf/Sqrt[a r],
      " ida_scaled_source=",Exp[sol[uHalf]]];
If[!NumberQ[uHalf] || Abs[uHalf-4.4187294992]>10^-7 || Abs[Exp[sol[uHalf]]-exact[uHalf]]>10^-7,Exit[1]];
