(* DS-B99e. Independently evaluate a full matrix integrand at the Rust
   check point, without using the reduced real Pauli-trace formula. *)
id=IdentityMatrix[2]; tau1={{0,1},{1,0}}; tau3=DiagonalMatrix[{1,-1}];
base=3/100; amp=1/25; mass=3; kf=2;
p={11/100,3/10,11/20,3/5}; q={3/10,9/20,0,0};
d[x_] := amp Exp[-x.x];
xi[x_] := (Rest[x].Rest[x]-kf^2)/(2 mass);
G[x_,delta_] := Inverse[I x[[1]] id-xi[x] tau3-(base+delta)tau1];
bare[j_] := If[j==1,I id,-p[[j]] tau3/mass];
kineticContact[j_,k_] := If[j==k&&j>1,-tau3/mass,0 id];
integral[expr_,limits_] := NIntegrate[Evaluate[expr],Evaluate[limits],WorkingPrecision->25];
vertex[j_] := bare[j]+tau1 integral[2 (p+t q)[[j]] d[p+t q],{t,-1/2,1/2}];
contact[j_,k_] := kineticContact[j,k]+tau1 integral[(1-t) (
  (2 KroneckerDelta[j,k]-4 (p+t q)[[j]](p+t q)[[k]])d[p+t q]+
  (2 KroneckerDelta[j,k]-4 (p-t q)[[j]](p-t q)[[k]])d[p-t q]),{t,0,1}];
pv=p+q/2; mv=p-q/2;
block[j_,k_,full_] := Module[{datum=If[full,vertex,bare],second=If[full,contact,kineticContact]},
  Tr[G[pv,d[pv]].datum[j].G[mv,d[mv]].datum[k]-G[p,d[p]].second[j,k]
      -G[pv,0].bare[j].G[mv,0].bare[k]+G[p,0].kineticContact[j,k]]];
indices={{1,1},{1,2},{2,2},{3,3}};
full=N[Chop[(block[#[[1]],#[[2]],True]&)/@indices],13];
bareCheck=N[Chop[(block[#[[1]],#[[2]],False]&)/@indices],13];
If[Max[Abs[full-{0.032238451470,-0.001140102750,0.004002430668,0.001431499048}]]>10^-11,Exit[1]];
If[Integrate[Cos[a]^2,{a,0,2 Pi}]/(2 Pi)=!=1/2,Exit[2]];
Print["Full matrix trace differences: ",full];
Print["Kinetic-only trace differences: ",bareCheck];
Print["Azimuthal mean of cos squared: ",1/2];
