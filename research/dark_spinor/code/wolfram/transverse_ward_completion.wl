(* DS-B77. Contract the transverse insertion and sum the two-pole ring. *)
q4={nu,0,0,q};
extra={0,ell Exp[-(nu/scale)^2],0,0};
If[Expand[q4.extra]=!=0,Exit[1]];
nf[x_] := 1/(Exp[x/temp]+1);
transfer[x_,y_] := (nf[x]-nf[y])/(x-y+I nu);
(* Equal-energy terms are zero for nonzero boson index. *)
spectral=FullSimplify[-(transfer[e,-e]+transfer[-e,e])/(4e^2),
 Assumptions->{e>0,temp>0,nu>0}];
expected=Tanh[e/(2temp)]/(e(nu^2+4e^2));
If[FullSimplify[spectral-expected,{e>0,temp>0,nu>0}]=!=0,Exit[2]];
bench=Table[
 Module[{n=2 Pi (3/500) m,k,scale=3/20},
   k=spectral/.{e->9/50,temp->3/500,nu->n};
   {m,N[k,12],N[1/(1+k),12],N[1/(1+k(1+Exp[-(n/scale)^2]/4)^2),12]}],
 {m,{1,4,16}}];
Print["DS-B77 longitudinal_residual=",q4.extra," benchmarks=",bench];
Exit[0];
