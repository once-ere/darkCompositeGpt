(* Independent thermal force using the Bessel expansion of the
   Fermi-Dirac distribution and analytic proper-time recurrence. *)
m = .1;
a = 3/(4 Pi^2);
j2[z_] := Exp[-z] - z ExpIntegralE[1,z];
invG = a j2[m^2]/1.25;
thermal[s2_?NumericQ, t_?NumericQ] := Module[{mass=Sqrt[m^2+s2]},
    (6/Pi^2) mass t Total[Table[(-1)^(k+1) BesselK[1,k mass/t]/k,{k,1,56}]]
];
force[s2_?NumericQ,t_?NumericQ] := invG - a j2[m^2+s2] + thermal[s2,t];
tc = t /. FindRoot[force[0.,t]==0,{t,.184,.185}];
quartic = (force[.000001,tc] - force[0.,tc])/.000001;
slope = (force[0.,tc+.000001] - force[0.,tc-.000001])/.000002;
If[Abs[tc-.184442650174]>10^-8 || Abs[quartic-.122891512656]>10^-5, Exit[1]];
Print["DS-G92 wolfram_theta_c=",tc," quartic=",quartic," thermal_slope=",slope];
(* Use the required IDA method for the nonlinear cooling trajectory. *)
method = {"EquationSimplification"->"Residual","TimeIntegration"->"IDA"};
rate[n_?NumericQ,l_?NumericQ] := -300 Exp[2 n] force[Exp[2 l],tc Exp[-n]];
sol = NDSolveValue[{ell'[n]==rate[n,ell[n]], ell[0]==Log[10.^-6]},ell,{n,0.,1.1},
      Method->method,AccuracyGoal->10,PrecisionGoal->9,MaxSteps->100000];
result = Exp[sol[1.]];
If[!NumberQ[result] || Abs[result-.02975775826508]>2 10^-7, Exit[1]];
Print["DS-G93 ida_rate_over_hc=300 seed=1e-6 source_n1=",result];
