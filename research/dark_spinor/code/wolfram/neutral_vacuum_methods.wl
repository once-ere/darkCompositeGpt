(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_vacuum_methods.wl
   Compare stdout with results/neutral_vacuum_methods_wolfram.txt. *)
assert[test_, label_] := If[!TrueQ[test], Print["FAIL ", label]; Exit[1]];
(* Compare the auxiliary-field energy and the source Legendre transform as
   functions of an independent density. Their difference is a positive square
   for positive coupling. *)
hs = w+j^2/(2gc);
density = w+j pn-gc pn^2/2;
assert[FullSimplify[hs-density == (j-gc pn)^2/(2gc), gc>0],"Legendre identity"];
(* For a general two-by-two propagator, differentiate the reduced two-
   particle-irreducible action entry by entry. The transpose accounts for the
   matrix derivative of Log[Det[G]]. *)
gg={{a,b},{c,d}};
bareInverse={{a0,b0},{c0,d0}};
vertex={{1,0},{0,-1}};
pG=-Tr[vertex.gg];
reduced2pi=Log[Det[gg]]-Tr[bareInverse.gg-IdentityMatrix[2]]-gc pG^2/2;
expected=Transpose[Inverse[gg]-bareInverse+gc pG vertex];
assert[And @@ Flatten[Table[
 FullSimplify[D[reduced2pi,gg[[i,k]]] == expected[[i,k]], Det[gg]>0],
 {i,2},{k,2}]],"Matrix 2PI stationarity"];
chiSeries=Series[1/(chi0+zt u) - gc,{u,0,1}];
assert[Coefficient[Normal[chiSeries],u] === -zt/chi0^2,"Density response series"];
(* Evaluate the same saddle in both functionals. The response comparison uses
   the source derivative and the inverse derivative for the density
   formulation. *)
pref=3/Pi^2; m=1/10;
invEnergy[x_] := (Sqrt[1+x^2]-x^2 ArcSinh[1/x])/2;
g=5/(4 pref invEnergy[m]);
mass=z/.FindRoot[pref invEnergy[z]==1/g,{z,1/2},WorkingPrecision->35];
s=Sqrt[mass^2-m^2];
f[j0_] := pref j0 invEnergy[Sqrt[m^2+j0^2]];
determinantW=-pref NIntegrate[r^2 (Sqrt[r^2+mass^2]-Sqrt[r^2+m^2]),{r,0,1},WorkingPrecision->25,AccuracyGoal->18];
p=f[s];
sample=3/10;
chi=pref NIntegrate[r^2 (r^2+m^2)/(r^2+mass^2)^(3/2),{r,0,1},WorkingPrecision->25,AccuracyGoal->18];
zTime=pref/4 NIntegrate[r^2 (r^2+m^2)/(r^2+mass^2)^(5/2),{r,0,1},WorkingPrecision->25,AccuracyGoal->18];
Print["DS-G62 expectation=",N[p,16]," common_energy=",N[determinantW+s^2/(2g),16],
 " off_shell_difference=",N[(sample-g f[sample])^2/(2g),16]];
Print["DS-G63 susceptibility=",N[chi,16]," hs_static=",N[1/g-chi,16]," ks_static=",N[1/chi-g,16],
 " hs_time=",N[zTime,16]," ks_time=",N[zTime/chi^2,16]];
