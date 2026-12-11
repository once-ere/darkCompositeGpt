(* From dark_spinor/SL2 under research, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/sl2_transverse_projection.wl
   Compare stdout with results/sl2_transverse_projection_wolfram.txt. *)
(* DS-B80: check the thermal trace and solve a separate vectorized map. *)
(* Combine the two opposite-energy particle-hole terms. Equal-energy
   transitions contribute the derivative of the Fermi occupation at zero
   transfer. *)
nf[e_] := 1/(Exp[e/temp]+1);
shift[e1_,e2_] := (nf[e1]-nf[e2])/(e1-e2+I nu);
terms=FullSimplify[(1-chi)(shift[ee,-ee]+shift[-ee,ee])/2,
 {ee>0,temp>0,nu>0,Element[chi,Reals]}];
opposite=-(1-chi) 2 ee Tanh[ee/(2temp)]/(nu^2+4ee^2);
equal=FullSimplify[(1+chi)(D[nf[e],e]/.e->ee),{ee>0,temp>0}];
If[FullSimplify[terms-opposite,{ee>0,temp>0,nu>0,Element[chi,Reals]}]=!=0 ||
 FullSimplify[equal+(1+chi) Sech[ee/(2temp)]^2/(4temp),{ee>0,temp>0}]=!=0,Exit[1]];
(* Invert the two-field transverse kernel. Check the photon entry and the
   common-current exchange separately because they are different projections
   of the same inverse. *)
block={{mm+kk,kk},{kk,kk+1/ff}};
mat=Together[Inverse[block]];
identity=FullSimplify[{mat[[1,1]]-1/(mm+kk/(1+ff kk)),
 mat[[1,2]]+mat[[1,1]] kk/(kk+1/ff),
 {1,1}.mat.{1,1}-1/(1/(1/mm+ff)+kk)},{mm>0,kk>0,ff>0}];
If[identity=!= {0,0,0},Exit[2]];
tt=.006; target=.025; lam=.0015; q=.8; xi=.18;
coupling=2target/Tanh[target/(2tt)];
(* Build vector entries at integer bosonic Matsubara transfer indices,
   including the zero-index occupation derivative in the polarization. *)
pol[n_,phi_,z_] := Module[{v,w,ring,energy,cos,kk,pm,ff},
 v=2 Pi tt Range[0,n]//N;
 energy=Sqrt[phi^2+xi^2]/z;
 cos=(phi^2-xi^2)/(phi^2+xi^2);
 ring=-(1-cos) 2energy Tanh[energy/(2tt)]/(v^2+4energy^2);
 ring[[1]]-= (1+cos) Sech[energy/(2tt)]^2/(4tt);
 kk=.25+.01 ring/z^2;
 pm=(q^2+(v/4)^2)/(4 Pi .15);
 ff=.7/(1+(v/.15)^2);
 {1/(1/(1/pm+ff)+kk),1/(pm+kk/(1+ff kk)),1/(1+ff kk)}
];
(* Pair opposite fermion frequencies analytically. Sums and differences of
   adjacent bosonic exchanges give the anomalous and normal updates. *)
update[n_,freeze_,{phi_,z_}] := Module[{p,w,den,ret,frequency},
 frequency=Pi tt (2Range[0,n-1]+1)//N;
 p=If[freeze,pol[n,target,1.],pol[n,phi,z]];
 w=p[[1]];
 den=(frequency z)^2+phi^2;
 ret={(Most[w]+Rest[w]).(phi/den),(Most[w]-Rest[w]).(frequency z/den)};
 {coupling Tanh[phi/(2tt z)]/(2z)-lam tt ret[[1]],1+lam ret[[2]]/Pi}
];
(* Compare a self-consistent update with one that holds polarization fixed at
   the instantaneous reference state. *)
n=32768;
sol=FixedPoint[update[n,False,#]&,{target,1.},80,
 SameTest->(Max[Abs[#1-#2]]<2 10^-14&)];
frozen=FixedPoint[update[n,True,#]&,{target,1.},80,
 SameTest->(Max[Abs[#1-#2]]<2 10^-14&)];
transfer=pol[16,Sequence@@sol];
res=Max[Abs[update[n,False,sol]-sol]];
If[res>5 10^-14 || Abs[sol[[1]]/sol[[2]]-0.02316376437817]>10^-12,Exit[3]];
Print["DS-B80 thermal_and_matrix_residuals=",identity,
 " phi_Z=",sol," gap=",sol[[1]]/sol[[2]]," frozen_gap=",frozen[[1]]/frozen[[2]],
 " D_0=",transfer[[2,1]]," vertex_0=",transfer[[3,1]]," map_residual=",res];
Exit[0];
