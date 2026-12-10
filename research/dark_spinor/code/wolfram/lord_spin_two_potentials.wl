(* Torsion-free curvature rescaling and its weak potential. *)
test[id_, ok_, desc_] := If[TrueQ[ok], Print[id <> " " <> desc <> ": PASS"],
  Print[id <> " " <> desc <> ": FAIL"]; Exit[1]];
allZero[x_] := AllTrue[Flatten[x], Expand[#] === 0&];
q=3/11;
gd={3,-5,-7,-11};
gi=1/gd;
b1[i_,a_,b_] := i (a+b)^2 + i^2 a^3 b + a b^2;
s1[i_,a_,b_] := -b1[i,a,b] - b1[i,b,a];
s2[i_,j_,a_,b_] := (i+j)^3 (a+b) + i j (a b)^2;
low[a_,b_,c_] := (s1[b,a,c] + s1[a,b,c] - s1[c,a,b])/2;
high[a_,b_,c_] := gi[[c]] low[a,b,c];
conn[a_,b_,c_] := q high[a,b,c];
dconn[i_,a_,b_,c_] := q gi[[c]] ((s2[i,b,a,c] + s2[i,a,b,c] - s2[i,c,a,b])/2 -
  q Sum[gi[[k]] s1[i,c,k] low[a,b,k],{k,4}]);
second[a_,b_,c_,o_] := -dconn[c,a,b,o] + Sum[
  conn[a,c,k] conn[k,b,o] + conn[b,c,k] conn[a,k,o],{k,4}];
quad[a_,b_,c_,o_] := Sum[high[c,a,k] high[k,b,o] - high[c,b,k] high[k,a,o],{k,4}];
curv[a_,b_,c_,o_] := 2 (dconn[b,c,a,o]-dconn[a,c,b,o])/q + 2 q quad[a,b,c,o];
test["L-D57", !allZero[Table[quad[a,b,c,o],{a,4},{b,4},{c,4},{o,4}]] &&
  allZero[Table[2 (second[c,b,a,o]-second[c,a,b,o])/q - curv[a,b,c,o],
    {a,4},{b,4},{c,4},{o,4}]] &&
  allZero[Table[q s1[a,b,c]-gd[[c]] conn[b,a,c]-gd[[b]] conn[c,a,b],
    {a,4},{b,4},{c,4}]],
  "metric compatibility and the covector commutator give the finite formulas (5-11)–(5-14)"];

(* Generic symbolic first jet of b: keep all 64 components independent. *)
slope[i_,a_,b_] := -db[i,a,b] - db[i,b,a];
weakB[a_,b_,c_] := (slope[b,a,c] + slope[a,b,c] - slope[c,a,b])/2;
aux[a_,b_,c_] := (weakB[b,a,c] + db[a,b,c])/2;
curl[a_,b_,c_] := slope[c,b,a] - slope[b,c,a];
gauge[a_,b_,c_] := (db[a,c,b] - db[a,b,c])/2;
test["L-D58",
  allZero[Table[aux[a,b,c]+aux[a,c,b],{a,4},{b,4},{c,4}]] &&
  allZero[Table[curl[a,b,c]+4 aux[a,b,c]+2 gauge[a,b,c],{a,4},{b,4},{c,4}]] &&
  !allZero[Table[curl[a,b,c]-2 aux[a,b,c]-gauge[a,b,c],{a,4},{b,4},{c,4}]],
  "torsion-free weak spin-two potential agrees with -4a - 2dC and differs from printed (5-16)"];
