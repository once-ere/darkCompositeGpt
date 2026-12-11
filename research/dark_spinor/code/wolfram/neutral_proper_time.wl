(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_proper_time.wl
   Compare stdout with results/neutral_proper_time_wolfram.txt. *)
(* Generalized exponential integrals and constant-metric volume variation. *)
m=1/10; a=3/(4 Pi^2);
(* Use the generalized exponential integral for the prescribed proper-time
   lower cutoff. The order-two integral supplies the stationary equation. *)
j[n_,z_] := ExpIntegralE[n,z];
gc=1/(a j[2,m^2]); g=5 gc/4;
zr=z/.FindRoot[j[2,z]==1/(a g),{z,8/100},WorkingPrecision->36];
s=Sqrt[zr-m^2];
curvature=2 a s^2 j[1,zr];
energy=s^2/(2g)+a/2(j[3,zr]-j[3,m^2]);
(* Vary the metric determinant at fixed constant field. This yields the
   homogeneous stress from the normal-subtracted potential. *)
lag=-Potential/Sqrt[-time space1 space2 space3];
stress=2 (D[lag,#]& /@ {time,space1,space2,space3})/.
  {time->1,space1->-1,space2->-1,space3->-1,Potential->energy};
If[!TrueQ[energy<0 && curvature>0] || Abs[energy+0.000227047622]>10^-12,Exit[1]];
If[Max[Abs[stress-{energy,-energy,-energy,-energy}]]>10^-25,Exit[1]];
Print["DS-G68 critical_g=",N[gc,25]," saddle=",N[s,25]," curvature=",N[curvature,25]];
Print["DS-G69 relative_energy=",N[stress[[1]],25]," relative_pressure=",N[stress[[2]],25]];
