(* DS-G98v. Direct use of the 24-dimensional Gaussian precision
   rather than the reduced current formula. *)
eta={1,-1,-1,-1}; pairs=Flatten[Table[{a,b,c},{a,4},{b,4},{c,b+1,4}],2];
vec=Array[x,24]; k=ConstantArray[0,{4,4,4}];
Do[{a,b,c}=pairs[[i]]; k[[a,b,c]]=vec[[i]]; k[[a,c,b]]=-vec[[i]],{i,24}];
eps[a_,b_,c_,d_]:=Signature[{a,b,c,d}];
quad=-Sum[eta[[a]]eta[[b]]eta[[c]]
 (k[[a,a,c]]k[[b,c,b]]-k[[b,a,c]]k[[a,c,b]]),{a,4},{b,4},{c,4}]/2;
hes=Table[D[D[quad,x1],x2],{x1,vec},{x2,vec}];
curs=IdentityMatrix[4];
src=Table[With[{cc=Sum[-eps[a,b,c,d] k[[a,b,c]] eta[[d]]curs[[i,d]]/4,
 {a,4},{b,4},{c,4},{d,4}]},Table[D[cc,z],{z,vec}]],{i,4}];
If[hes.#& /@ src =!= MapThread[#1 #2&,{-2 eta,src}],Exit[1]];
Print["Exact source eigensystem and squared lengths: ",{-2eta,(#.#)& /@ src}];
source={1,1/2,0,0}.src;
shape[y_]:=y Log[y]-2(1+y)Log[1+y]+(2+y)Log[2+y];
res[g_,a_,d_]:=Module[{q,z},
 q=N[2 d IdentityMatrix[24]-I hes/g,85];
 z=-N[source,85].LinearSolve[q,N[source,85]]/2+3I N[a-g,85] (3/4)/16;
 {Re[z],Im[z]-N[3a(3/4)/16,85]}
];
Do[
 kg=32 n^5; ka=32Pi^2/(3n^2 shape[1/(4n^2)]);
 own= res[kg,ka,ka/kg^2];
 Print["n=",n," critical logs=",N[{res[kg,ka,1/kg^2][[1]],own[[1]]/ka,
 own[[2]]/ka,res[kg,ka,1/kg][[1]]},16]],
 {n,{4,16,64,256}}
];
