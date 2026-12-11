(* DS-B77. From research/dark_spinor run the next two lines in Terminal.
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/transverse_ward_completion.wl
   Compare standard output with results/transverse_ward_completion_wolfram.txt. *)
(* DS-B77. Contract the transverse insertion and sum the two-pole ring. *)
(* The Euclidean momentum transfer lies in the time and third spatial
   slots. The added current vertex lies in the first spatial slot, so its
   longitudinal contraction is zero for every ell. *)
q4={nu,0,0,q};
extra={0,ell Exp[-(nu/scale)^2],0,0};
If[Expand[q4.extra]=!=0,Exit[1]];
nf[x_] := 1/(Exp[x/temp]+1);
(* Partial fractions split each propagator into poles at energies +e and
   -e. The Matsubara sum of a pair uses the difference of Fermi occupations
   divided by the shifted pole separation. *)
transfer[x_,y_] := (nf[x]-nf[y])/(x-y+I nu);
(* Equal-energy terms are zero for nonzero boson index. *)
spectral=FullSimplify[-(transfer[e,-e]+transfer[-e,e])/(4e^2),
 Assumptions->{e>0,temp>0,nu>0}];
expected=Tanh[e/(2temp)]/(e(nu^2+4e^2));
If[FullSimplify[spectral-expected,{e>0,temp>0,nu>0}]=!=0,Exit[2]];
(* Compare screening with unit transverse insertion and with the frequency-
   dependent insertion, keeping the same longitudinal Ward identity in both
   benchmarks. *)
bench=Table[
 Module[{n=2 Pi (3/500) m,k,scale=3/20},
   k=spectral/.{e->9/50,temp->3/500,nu->n};
   {m,N[k,12],N[1/(1+k),12],N[1/(1+k(1+Exp[-(n/scale)^2]/4)^2),12]}],
 {m,{1,4,16}}];
Print["DS-B77 longitudinal_residual=",q4.extra," benchmarks=",bench];
Exit[0];
