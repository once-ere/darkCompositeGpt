(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_regulator_match.wl
   Compare stdout with results/neutral_regulator_match_wolfram.txt. *)
(* Independently match the physical stationary source and Hessian curvature. *)
m2=1/100; c=3/Pi^2;
(* Integrate the order-parameter stationarity equation at unit spatial
   momentum cutoff using the closed radial primitive. *)
gap[a_] := (Sqrt[1+a]-a ArcSinh[1/Sqrt[a]])/2;
s3[a_] := (Sqrt[1+a](2+a)-a^2 ArcSinh[1/Sqrt[a]])/8;
g3=5/(4 c gap[m2]);
z=a/.FindRoot[c gap[a]==1/g3,{a,21/100},WorkingPrecision->36];
s2=z-m2;
curv=c s2 (ArcSinh[1/Sqrt[z]]-1/Sqrt[1+z]);
b=a/.FindRoot[c s2 ExpIntegralE[1,a]/2==curv,{a,1/5},WorkingPrecision->36];
(* Match the field curvature to determine the proper-time cutoff relative
   to the spatial cutoff. Compare vacuum energies after separately
   subtracting each symmetric reference. *)
scale=Sqrt[z/b];
gpt=4/(c scale^2 ExpIntegralE[2,b]);
v3=s2/(2g3)-c(s3[z]-s3[m2]);
vpt=s2/(2gpt)+c scale^4/8(ExpIntegralE[3,b]-ExpIntegralE[3,m2/scale^2]);
If[Abs[scale-1.027112314730]>10^-12 || Abs[vpt-v3+0.000018862816]>10^-12,Exit[1]];
Print["DS-G70 source=",N[Sqrt[s2],20]," common_curvature=",N[curv,20]," cutoff_ratio=",N[scale,20],
      " coupling_spatial=",N[g3,20]," coupling_proper_time_in_spatial_units=",N[gpt,20]];
Print["DS-G71 spatial_relative_energy=",N[v3,20]," proper_time_relative_energy=",N[vpt,20]," difference=",N[vpt-v3,20]];
