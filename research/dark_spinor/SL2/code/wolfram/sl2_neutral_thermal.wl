(* DS-B82. Exact interband vertex plus independent thermal quadrature. *)
(* Construct Weyl-basis gamma matrices explicitly. The Hermitian neutral
   pseudoscalar vertex is i gamma^0 gamma^5, and project[s] selects the
   Hamiltonian band with energy s times the positive energy. *)
i2=IdentityMatrix[2]; z2=ConstantArray[0,{2,2}]; i4=IdentityMatrix[4];
block[a_,b_,c_,d_] := ArrayFlatten[{{a,b},{c,d}}];
g0=block[z2,i2,i2,z2];
g=Table[block[z2,PauliMatrix[j],-PauliMatrix[j],z2],{j,3}];
g5=I g0.g[[1]].g[[2]].g[[3]];
vertex=I g0.g5;
mom={px,py,pz};
ham=m g0+gap vertex+Sum[mom[[j]]g0.g[[j]],{j,3}];
energy=Sqrt[m^2+gap^2+mom.mom];
project[s_] := (i4+s ham/energy)/2;
(* Verify the interband vertex matrix element and the gap-equation
   factorization of the inverse response before locating the real-frequency
   pole. *)
traceResidual=FullSimplify[Tr[project[-1].vertex.project[1].vertex]-
  2(1-gap^2/energy^2),{m>0,Element[Join[mom,{gap}],Reals]}];
poleResidual=Together[1/en-4(en^2-gap^2)/(en(4en^2-omega^2))-
  (4gap^2-omega^2)/(en(4en^2-omega^2))];
If[traceResidual=!=0 || poleResidual=!=0,Exit[1]];

mf=1; cutoff=4; copies=3;
analyticI=(cutoff Sqrt[cutoff^2+mf^2]-mf^2 ArcSinh[cutoff/mf])/(4Pi^2);
inverseG=2copies analyticI/(6/5);
(* Include the three-dimensional momentum measure and the difference of
   thermal occupations. The return value enters the inverse quadratic
   coupling equation. *)
therm[mass_?NumericQ,temp_?NumericQ] := NIntegrate[
 p^2/(2Pi^2 Sqrt[p^2+mass^2]) If[temp==0,1,Tanh[Sqrt[p^2+mass^2]/(2temp)]],
 {p,0,cutoff},WorkingPrecision->30,AccuracyGoal->20,PrecisionGoal->20];
eq[p_?NumericQ,temp_?NumericQ] := inverseG-2copies therm[Sqrt[mf^2+p^2],temp];
tc=t/.FindRoot[eq[0,t],{t,11/10},WorkingPrecision->35,
  AccuracyGoal->16,PrecisionGoal->16];
levels=Table[Module[{p0,t0=f tc},
   p0=pp/.FindRoot[eq[pp,t0],{pp,(9/5) Sqrt[1-f]},WorkingPrecision->35,
      AccuracyGoal->16,PrecisionGoal->16];
   {f,p0,2p0,2Sqrt[mf^2+p0^2]}],{f,{0,1/2,4/5,19/20,99/100,999/1000}}];
(* Use the prescribed radiation law a T=2 and a dot=0.01/a for an equilibrium
   crossing time. *)
cross=2/tc;
Print["DS-B82 trace_residual=",traceResidual," inverse_kernel_factorization=",poleResidual,
 " critical_temperature=",N[tc,14]," fraction_amplitude_pole_threshold=",N[levels,13],
 " crossing_scale=",N[cross,14]," elapsed_time=",N[50(cross^2-1),14]];
If[Abs[tc-1.136904781120]>10^-7 || Min[levels[[All,4]]-levels[[All,3]]]<=0,Exit[2]];
Exit[0];
