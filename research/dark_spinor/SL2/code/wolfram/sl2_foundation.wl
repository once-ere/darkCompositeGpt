(* From dark_spinor/SL2 under research, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/sl2_foundation.wl
   Compare stdout with results/sl2_foundation_wolfram.txt. *)
(* DS-G97b: SL(2,C) acting on real Lorentz vectors and on Dirac fields. *)
(* Use I and the Pauli matrices as the Hermitian vector basis. The two off-
   diagonal Weyl blocks have opposite spatial signs, giving the Dirac
   Clifford algebra in signature (+---). *)
i2=IdentityMatrix[2]; z2=ConstantArray[0,{2,2}];
p={i2,PauliMatrix[1],PauliMatrix[2],PauliMatrix[3]};
eta=DiagonalMatrix[{1,-1,-1,-1}];
block[a_,b_,c_,d_] := ArrayFlatten[{{a,b},{c,d}}];
adj2[x_] := Tr[x] i2-x;
gamma=Table[block[z2,p[[i]],adj2[p[[i]]],z2],{i,4}];
clifford=Table[gamma[[i]].gamma[[j]]+gamma[[j]].gamma[[i]]
   -2 eta[[i,j]] IdentityMatrix[4],{i,4},{j,4}];
If[Total[Abs[Flatten[clifford]]]=!=0,Exit[1]];
(* Extract columns of the vector transformation with the Pauli trace inner
   product. The Dirac transformation uses A on one Weyl block and the inverse
   conjugate transpose on the other. *)
x={t,x1,x2,x3}; herm=Sum[x[[i]]p[[i]],{i,4}];
raise[a_,h_] := a.h.ConjugateTranspose[a];
a={{1+I,2},{I,(1+2I)/(1+I)}};
a=FullSimplify[a];
d=block[a,z2,z2,Inverse[ConjugateTranspose[a]]];
slash[h_] := block[z2,h,adj2[h],z2];
lorentz=Transpose[Table[Table[Tr[p[[j]].raise[a,p[[i]]]]/2,{j,4}],{i,4}]];
checks=FullSimplify[{Det[herm]-x.eta.x,Det[a]-1,
     Det[lorentz]-1,Transpose[lorentz].eta.lorentz-eta,
     ConjugateTranspose[d].gamma[[1]].d-gamma[[1]],
     d.slash[herm].Inverse[d]-slash[raise[a,herm]],
     raise[-a,herm]-raise[a,herm]}];
If[!AllTrue[Flatten[checks],#===0&] || !Positive[lorentz[[1,1]]],Exit[2]];
Print["DS-G97b finite_spin_checks=",Total[Abs[Flatten[checks]]],
 " Clifford=",Total[Abs[Flatten[clifford]]]," time=",lorentz[[1,1]]];

(* DS-G97c: compact adjoint Higgs and the free parity checks. *)
vec={x1,x2,x3}; hig={0,0,v};
(* The gauge mass matrix is the Hessian of the scalar kinetic energy
   evaluated in a vacuum aligned with the third internal axis. *)
energy=g0^2 Cross[vec,hig].Cross[vec,hig]/2;
mass=Table[D[energy,vec[[i]],vec[[j]]],{i,3},{j,3}];
tz=Table[-I Signature[{3,i,j}],{i,3},{j,3}];
(* Test exchange antisymmetry and the action of parity gamma^0 on the charge-
   conjugation bilinear, its gamma^5 counterpart, and the particle-
   antiparticle pseudoscalar. *)
cg=I gamma[[3]].gamma[[1]];
g5=I (Dot@@gamma);
pcheck=FullSimplify[{Transpose[cg]+cg,Transpose[gamma[[1]]].cg.gamma[[1]]+cg,
  gamma[[1]].g5.gamma[[1]]+g5,Transpose[gamma[[1]]].cg.g5.gamma[[1]]-cg.g5}];
If[mass=!=DiagonalMatrix[{g0^2 v^2,g0^2 v^2,0}]
 || Sort[Eigenvalues[tz]]=!= {-1,0,1}
 || !AllTrue[Flatten[pcheck],#===0&],Exit[3]];
Print["DS-G97c masses=",mass/.{g0->2/5,v->2},
 " adjoint_weights=",Sort[Eigenvalues[tz]]," parity_checks=",Total[Abs[Flatten[pcheck]]]];

(* DS-G97d: independent Haar radial normalization. *)
(* Set xx=cosh(r) in the rapidity integral. This gives the weight
   Sqrt[xx^2-1] on xx>=1, so the damped Haar integral is K_1(ep)/ep. *)
radial=Integrate[Exp[-ep xx] Sqrt[xx^2-1],{xx,1,Infinity},Assumptions->ep>0];
If[FullSimplify[radial-BesselK[1,ep]/ep,ep>0]=!=0,Exit[4]];
ball=Integrate[Sinh[r]^2,{r,0,cap},Assumptions->cap>0];
If[FullSimplify[ball-(Sinh[2cap]-2cap)/4,cap>0]=!=0,Exit[5]];
Print["DS-G97d Haar_heat=",radial," ball=",ball,
 " scaled_samples=",Table[N[ep^2 radial/.ep->e,13],{e,{1/10,3/100,1/100,3/1000,1/1000}}]];
Exit[0];
