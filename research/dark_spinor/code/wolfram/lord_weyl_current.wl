(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/lord_weyl_current.wl
   Compare stdout with results/lord_weyl_current_wolfram.txt. *)
(* Independent component checks of the Weyl double-divergence identity. *)
sgn = {1,-1,-1,-1};
g[a_, b_] := KroneckerDelta[a,b] sgn[[a]];
source[a_, b_, c_, d_, h_] := g[a,c] h[[b,d]] - g[b,c] h[[a,d]] +
  g[b,d] h[[a,c]] - g[a,d] h[[b,c]];
second[a_, b_, c_, d_, seed_] := (a+b)^3 (c+d+seed)^2 + (a b + seed)^2 (c d + 1);
(* Build local curvature from explicitly symmetric second derivatives of
   the metric and test two choices of the jet coefficients. *)
curvature[seed_] := Table[(second[a,d,b,c,seed] + second[b,c,a,d,seed] -
    second[b,d,a,c,seed] - second[a,c,b,d,seed])/2,{a,4},{b,4},{c,4},{d,4}];
ricci[r_] := Table[Sum[sgn[[k]] r[[k,a,b,k]],{k,4}],{a,4},{b,4}];
trace[h_] := Sum[sgn[[k]] h[[k,k]],{k,4}];
weyl[r_] := Module[{h=ricci[r], s}, s=trace[h];
  Table[r[[a,b,c,d]] + source[a,b,c,d,h]/2 -
  s (g[a,c]g[b,d]-g[a,d]g[b,c])/6,{a,4},{b,4},{c,4},{d,4}]];
(* Apply the curvature commutator to all four Weyl indices and contract
   the repeated derivative slots using the Lorentz signs. *)
contract[r_, w_] := Table[Sum[sgn[[a]] sgn[[b]] sgn[[k]] (
  r[[a,b,a,k]] w[[k,b,c,d]] + r[[a,b,b,k]] w[[a,k,c,d]] +
  r[[a,b,c,k]] w[[a,b,k,d]] + r[[a,b,d,k]] w[[a,b,c,k]]),
  {a,4},{b,4},{k,4}],{c,4},{d,4}];
zero[x_] := AllTrue[Flatten[x], # === 0&];
r1=curvature[2]; r2=curvature[5];
w1=weyl[r1]; w2=weyl[r2];
ok= !zero[w1] && !zero[w2] && w1 =!= r1 && w2 =!= r2 &&
  zero[ricci[w1]] && zero[ricci[w2]] &&
  zero[contract[r1,w1]] && zero[contract[r2,w2]] && !zero[contract[r1,w2]];
If[TrueQ[ok],
  Print["L-D56 contracted covector commutator vanishes for the Weyl part of the same curvature: PASS"],
  Print["L-D56 FAIL"]; Exit[1]];
