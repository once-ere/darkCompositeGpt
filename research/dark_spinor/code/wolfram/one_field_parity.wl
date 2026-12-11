(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/one_field_parity.wl
   Compare stdout with results/one_field_parity_wolfram.txt. *)
(* Build the adjoint generators and solve the linear commutator equations for
   an invariant internal pairing matrix. The resulting kernel is their common
   commutant. *)
generators = Table[-I Signature[{a,b,c}], {a,3}, {b,3}, {c,3}];
entries = Array[z,{3,3}];
system = Flatten[Table[generators[[a]].entries - entries.generators[[a]],{a,3}]];
linear = Normal[CoefficientArrays[system,Flatten[entries]][[2]]];
space = NullSpace[linear];
If[space =!= {Flatten[IdentityMatrix[3]]}, Print["Adjoint commutant mismatch: ",space]; Exit[1]];
Print["DS-G52 adjoint commutant dimension 1 with basis identity"];
(* Apply the angular momentum triangle rule to orbital angular momentum ell,
   total spin, and total angular momentum j. For identical intrinsic parity
   its product is one. *)
allowed = Reduce[ell >= 0 && spin == 0 && j == 0 &&
  Abs[ell-spin] <= j <= ell+spin, {ell,spin,j}, Integers];
If[!TrueQ[FullSimplify[allowed \[Equivalent] (ell==0 && spin==0 && j==0)]],
  Print["Angular momentum mismatch: ", allowed]; Exit[1]];
Print["DS-G53 J=0 and S=0 force L=0; identical eta^2=1 gives pair parity +1"];
