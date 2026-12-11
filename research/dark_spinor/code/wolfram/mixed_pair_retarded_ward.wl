(* DS-B50: prove the chord current identity from exact interband angles. *)
assume = Element[{ap, am, ep, em}, Reals];
transition = (ep Cos[2 ap]-em Cos[2 am]) (-Sin[ap+am]) +
             (ep Sin[2 ap]-em Sin[2 am]) Cos[ap+am];
If[FullSimplify[transition-(ep+em) Sin[ap-am], assume] =!= 0, Exit[1]];
Print["DS-B50 current_chord_identity=True"];
