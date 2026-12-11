(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_vacuum_response.wl
   Compare stdout with results/neutral_vacuum_response_wolfram.txt. *)
(* Construct four-component Dirac Hamiltonian matrices and the Hermitian
   pseudoscalar vertex. The sign in projector[sign] selects the positive or
   negative energy band. *)
id2=IdentityMatrix[2];
id4=IdentityMatrix[4];
zero=ConstantArray[0,{2,2}];
sigma={{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
beta=ArrayFlatten[{{id2,zero},{zero,-id2}}];
alpha=ArrayFlatten[{{zero,#},{#,zero}}]& /@ sigma;
vertex=-I ArrayFlatten[{{zero,id2},{-id2,zero}}];
p={px,py,pz};
ham=Sum[p[[j]] alpha[[j]],{j,3}]+m beta+s vertex;
energy2=p.p+m^2+s^2;
projector[sign_] := (id4+sign ham/e)/2;
trace=Expand[Tr[projector[-1].vertex.projector[1].vertex]];
If[Expand[e^2 (trace-2(1-s^2/e^2))] /. e^2->energy2 // Simplify // (# =!= 0&),Print["Trace failure"];Exit[1]];
(* Use the gap equation to combine the inverse contact coupling with the
   interband integral. The resulting common numerator supplies the collective
   pole at twice the order parameter. *)
factorized=FullSimplify[
  1/e-4(e^2-s^2)/(e (4e^2-w^2))-(4s^2-w^2)/(e (4e^2-w^2)),
  Assumptions->{e>0,w^2<4e^2}];
If[factorized =!= 0,Exit[1]];
Print["DS-G58 four-component interband trace: 2(1-s^2/E^2); stationary kernel factor 4s^2-w^2"];
radialInv[z_] := (Sqrt[1+z^2] - z^2 ArcSinh[1/z])/2;
bare=1/10;
dressed=z /. FindRoot[radialInv[z]==4 radialInv[bare]/5,{z,1/2},WorkingPrecision->35];
field=Sqrt[dressed^2-bare^2];
pole=2field;
threshold=2dressed;
pref=3/Pi^2;
(* Integrate the remaining radial kernel below the two-particle threshold.
   Its value determines the pole residue and the static response. *)
moment[w_?NumericQ] := NIntegrate[r^2/(Sqrt[r^2+dressed^2] (4(r^2+dressed^2)-w^2)),{r,0,1},
 WorkingPrecision->25,AccuracyGoal->16];
residue=1/(pref moment[pole]);
stat=pref pole^2 moment[0];
coefficient=pref/4 NIntegrate[r^2 (r^2+bare^2)/(r^2+dressed^2)^(5/2),
 {r,0,1},WorkingPrecision->25,AccuracyGoal->17];
Print["DS-G59 pole=",N[pole,16]," threshold=",N[threshold,16],
 " binding=",N[threshold-pole,16]," residue=",N[residue,16]," static_kernel=",N[stat,16]," time_coefficient=",N[coefficient,16]];
