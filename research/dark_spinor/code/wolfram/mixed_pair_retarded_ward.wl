(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/mixed_pair_retarded_ward.wl
   Compare stdout with results/mixed_pair_retarded_ward_wolfram.txt. *)
(* DS-B50: prove the chord current identity from exact interband angles. *)
assume = Element[{ap, am, ep, em}, Reals];
(* Form the between-band current transition from amplitudes at the two
   endpoints. The angle identity rewrites it using the sum of
   quasiparticle energies and the density overlap. *)
transition = (ep Cos[2 ap]-em Cos[2 am]) (-Sin[ap+am]) +
             (ep Sin[2 ap]-em Sin[2 am]) Cos[ap+am];
If[FullSimplify[transition-(ep+em) Sin[ap-am], assume] =!= 0, Exit[1]];
Print["DS-B50 current_chord_identity=True"];
