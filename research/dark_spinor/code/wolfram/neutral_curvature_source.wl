(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_curvature_source.wl
   Compare stdout with results/neutral_curvature_source_wolfram.txt. *)
(* Exact spin degeneracy and independent special-function response. *)
eps=1/1000;
(* Sum the round-sphere spinor heat trace with its exact multiplicities.
   Subtract the leading flat contribution to isolate the linear term. *)
trace=Sum[(8 Binomial[n+3,3]) Exp[-eps (n+2)^2],{n,0,2000}];
slope=(3 eps^2 N[trace,35]/2-1)/eps;
If[Abs[slope+1]>1/1000,Exit[1]];
a=3/(4 Pi^2); m2=1/100;
g=5/(4a ExpIntegralE[2,m2]);
x=ss/.FindRoot[a ExpIntegralE[2,m2+ss]==1/g,{ss,7/100},WorkingPrecision->35];
(* Evaluate the curvature coefficient relative to the symmetric vacuum
   using the same proper-time regulator and the ordered constant saddle. *)
c=a/24 (ExpIntegralE[2,m2]-ExpIntegralE[2,m2+x]);
v=x/(2g)+a/2 (ExpIntegralE[3,m2+x]-ExpIntegralE[3,m2]);
eq=a(ExpIntegralE[2,m2+ss]-rho ExpIntegralE[1,m2+ss]/12)-1/g;
dr=FullSimplify[-D[eq,rho]/(D[eq,ss]/.rho->0)];
If[dr=!=-1/12 || !TrueQ[v<0<c],Exit[1]];
Print["DS-G80 normalized_sphere_heat_slope=",N[slope,22]];
Print["DS-G81 source=",N[Sqrt[x],22]," vacuum_difference=",N[v,22]," curvature_coefficient=",N[c,22]," response_d_sigma2_d_r=",dr];
