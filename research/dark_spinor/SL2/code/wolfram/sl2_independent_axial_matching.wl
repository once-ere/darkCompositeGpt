(* DS-B99x. Independently vary the 24 independent contorsion entries
   in the Lorentz quadratic form and check the source-only counterterm. *)
eta={1,-1,-1,-1}; jc=Array[j,4];
pairs=Flatten[Table[{a,b,c},{a,4},{b,4},{c,b+1,4}],2];
vec=Array[x,Length[pairs]];
k=ConstantArray[0,{4,4,4}];
Do[
 {a,b,c}=pairs[[i]]; k[[a,b,c]]=vec[[i]]; k[[a,c,b]]=-vec[[i]],
 {i,Length[pairs]}
];
eps[a_,b_,c_,d_]:=Signature[{a,b,c,d}];
quad=-Sum[eta[[a]] eta[[b]] eta[[c]]
 (k[[a,a,c]] k[[b,c,b]]-k[[b,a,c]] k[[a,c,b]]),{a,4},{b,4},{c,4}]/(2 kg);
coupling=-Sum[eps[a,b,c,d] k[[a,b,c]] eta[[d]]jc[[d]],{a,4},{b,4},{c,4},{d,4}]/4;
j2=eta.(jc^2);
stationary=Thread[vec->Table[
 -kg/4 Sum[eps[p[[1]],p[[2]],p[[3]],d] jc[[d]],{d,4}],{p,pairs}]];
grad=Expand[Table[D[quad+coupling,xv],{xv,vec}]/.stationary];
If[grad=!=ConstantArray[0,24],Exit[1]];
matched=Expand[((quad+coupling)/.stationary)+3(ka-kg)j2/16];
If[Expand[matched-3ka j2/16]=!=0,Exit[2]];
Print["Stationary gradient: ",grad," matched action: ",matched];
Print["Timelike and spacelike values: ",
 {(matched/.Thread[jc->{1,1/4,0,0}])/.ka->2/5,
 (matched/.Thread[jc->{1/4,1,0,0}])/.ka->2/5}];

(* Holding the test mass at one half determines the axial coefficient
   independently of the chosen coframe and link tuning. *)
loop[y_]:=y Log[y]-2(y+1)Log[1+y]+(y+2)Log[y+2];
Do[
 grav=32 n^5; axial=32Pi^2/(3n^2 loop[1/(4 n^2)]);
 Print["n=",n," matched axial and relative residual: ",N[{axial,axial/grav},18]],
 {n,{4,16,64,256}}
];
