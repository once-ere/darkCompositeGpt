(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/mixed_pair_charge_response.wl
   Compare stdout with results/mixed_pair_charge_response_wolfram.txt. *)
(* Independent projector and finite-central-cutoff response checks. *)
sigma1={{0,1},{1,0}}; sigma3={{1,0},{0,-1}}; id=IdentityMatrix[2];
(* Use the spectral projectors of the two-band Hamiltonian at dispersion x
   and unit gap. At equal dispersion, orthogonality cancels the interband
   identity vertex. *)
matrix[x_] := (x sigma3+sigma1)/Sqrt[x^2+1];
p[sign_,x_] := (id+sign matrix[x])/2;
If[FullSimplify[Tr[p[1,t].p[-1,t]],Element[t,Reals]]=!=0,Exit[1]];
c=Sinh[3 Pi/Log[5]];
(* Extract the direction-averaged quadratic transfer term at fixed central
   cutoff before comparing with the direct angular and radial quadrature. *)
coefficient=1/12 Integrate[(1+r^2)^(-5/2),{r,0,c}];
Print["DS-B40 quadratic_coefficient=",N[coefficient,22]," response_at_zero=0"];
ep=Sqrt[1+(r+x y/2)^2]; em=Sqrt[1+(r-x y/2)^2];
integrand=2 Tr[p[1,r+x y/2].p[-1,r-x y/2]]/(ep+em);
Do[
  {mom,target}=pair;
  observed=NIntegrate[Evaluate[integrand/.x->mom],{y,0,1},{r,0,c},
      WorkingPrecision->24,AccuracyGoal->12,PrecisionGoal->10];
  If[Abs[observed-target]>5 10^-8,Exit[1]];
  Print["DS-B41 x=",mom," finite_shell_response=",N[observed,16]],
{pair, {{1/10,.000554889907},{1,.049760394842},{5,.424740342205},{20,.793170247476}}}];
