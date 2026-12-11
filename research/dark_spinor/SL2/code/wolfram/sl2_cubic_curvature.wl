(* DS-G97i. Symbolically check a two-parameter algebraic curvature with
   signature (+---). From the SL2 directory run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/sl2_cubic_curvature.wl
   Compare stdout with results/sl2_cubic_curvature_wolfram.txt. *)
eta={1,-1,-1,-1};
electric={x,y,-x-y};

(* Label the time slot by 1 in Wolfram. The value assigned to a spatial
   pair is the sum of the corresponding electric entries. *)
canonical[{a_,b_}] := If[a==1,electric[[b-1]],electric[[a-1]]+electric[[b-1]]];
tensor[a_,b_,c_,d_] := If[a==b || c==d || Sort[{a,b}]=!=Sort[{c,d}],0,
   Sign[b-a] Sign[d-c] canonical[Sort[{a,b}]]];
r=Array[tensor,{4,4,4,4}];

(* Form exact algebraic Bianchi and Ricci contractions before raising the
   last pair for the invariant from three ordered matrix factors. *)
cyclic=Table[r[[a,b,c,d]]+r[[a,c,d,b]]+r[[a,d,b,c]],{a,4},{b,4},{c,4},{d,4}];
ricci=Table[Sum[eta[[a]] r[[a,b,a,d]],{a,4}],{b,4},{d,4}];
If[!AllTrue[Expand[Flatten[cyclic]],#===0&] ||
   !AllTrue[Expand[Flatten[ricci]],#===0&],Exit[1]];
raised=Table[eta[[c]] eta[[d]] r[[a,b,c,d]],{a,4},{b,4},{c,4},{d,4}];
operator=ArrayReshape[raised,{16,16}];
invariant=Factor[Tr[operator.operator.operator]];
If[Expand[invariant-48 x y (x+y)]=!=0,Exit[2]];
Print["DS-G97i Ricci_residual=0 Bianchi_residual=0 cubic=",invariant,
 " scaled_family=",Factor[invariant/.{x->-2s,y->s}]];
Exit[0];
