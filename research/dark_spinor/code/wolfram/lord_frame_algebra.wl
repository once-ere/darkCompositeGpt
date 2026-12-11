(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/lord_frame_algebra.wl
   Compare stdout with results/lord_frame_algebra_wolfram.txt. *)
(* Exact variable frame with nonzero derivative and quadratic Jacobi terms. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
zero[z_] := And@@((Cancel[Together[#]]===0&) /@ Flatten[z]);
coords={t,x,y,z};
(* This variable frame is diagonal in the coordinate basis. Multiply the
   coordinate derivative by the frame coefficient before taking
   commutators. *)
frame=DiagonalMatrix[{1,1+t,2+x,3+y}];
partial[a_,v_] := D[v,coords[[a]]];
direction[a_,v_] := frame[[a,a]] partial[a,v];
m1={{1+t,x},{y+z,2-x}};
m2={{y,1-z},{x t,2+y}};
const={{2,3},{5,7}};
check["L-D39",zero[Table[direction[a,m1.m2]-direction[a,m1].m2-m1.direction[a,m2],
  {a,4}]] && zero[Table[direction[a,const],{a,4}]] && !zero[m1.m2-m2.m1],
  "frame derivations preserve the order in matrix Leibniz and kill constants"];
bracket[a_,b_] := Table[direction[a,frame[[b,i]]]-direction[b,frame[[a,i]]],{i,4}];
(* Convert the coordinate components of the bracket back to frame
   components. The Jacobi expression has both derivatives of these
   coefficients and products of two coefficients. *)
coeff = Table[bracket[a,b].Inverse[frame],{a,4},{b,4}];
der[a_,b_,c_] := direction[a,coeff[[b,c]]];
prod[a_,b_,c_] := coeff[[b,c]].coeff[[a]];
cyc[f_,a_,b_,c_] := f[a,b,c]+f[b,c,a]+f[c,a,b];
check["L-D40",zero[Table[cyc[der,a,b,c]+cyc[prod,a,b,c],{a,4},{b,4},{c,4}]] &&
  !zero[cyc[der,1,2,3]] && !zero[cyc[prod,1,2,3]],
  "derivative and product terms cancel in frame Jacobi (4-7a)"];
