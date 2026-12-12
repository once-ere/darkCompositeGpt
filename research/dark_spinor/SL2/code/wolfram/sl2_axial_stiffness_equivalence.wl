(* DS-G98w. Construct both actions exactly as polynomials in the
   24 lowered contorsion entries and four source components. *)
eta={1,-1,-1,-1}; ei=DiagonalMatrix[eta];
pairs=Flatten[Table[{a,b,c},{a,4},{b,4},{c,b+1,4}],2];
vec=Array[x,24]; k=ConstantArray[0,{4,4,4}];
Do[{a,b,c}=pairs[[i]]; k[[a,b,c]]=vec[[i]]; k[[a,c,b]]=-vec[[i]],{i,24}];
eps[a_,b_,c_,d_]:=Signature[{a,b,c,d}];
ax=Table[Sum[eps[a,b,c,d] k[[a,b,c]],{a,4},{b,4},{c,4}]/6,{d,4}];
j=Array[y,4];
quad=-Sum[eta[[a]]eta[[b]]eta[[c]]
 (k[[a,a,c]]k[[b,c,b]]-k[[b,a,c]]k[[a,c,b]]),{a,4},{b,4},{c,4}]/2;
source=-3 ax.ei.j/2;
new=quad/4+source-3(1-1/4) ax.ei.ax;
shift=2(ax+j/4)-j-ax;
map=Table[vec[[i]]+Sum[eps[pairs[[i,1]],pairs[[i,2]],pairs[[i,3]],d] shift[[d]],{d,4}],{i,24}];
old=((quad/4+source)/.Thread[vec->map])+3(1-4) j.ei.j/16;
If[Expand[old-new]=!=0,Exit[1]];
hes=Table[D[D[new,p],q],{p,vec},{q,vec}];
jac=Table[D[p,q],{p,map},{q,vec}];
Print["Affine action residual: ",Expand[old-new]," determinant and Jacobian: ",{Det[hes],Det[jac]}];
If[{Det[hes],Det[jac]}=!={256/4^20,16},Exit[2]];

(* The precision for the source at finite centered damping is checked
   directly from all matrix entries for a representative pair of couplings. *)
ell=Table[D[source,v],{v,vec}]/.Thread[j->{1,1/2,0,0}];
q=2 IdentityMatrix[24]/4-I hes;
z=FullSimplify[-ell.LinearSolve[q,ell]/2];
Print["Full Gaussian log at rho=1/4: ",z];
If[z=!=-15/272+9I/68,Exit[3]];
shape[y_]:=y Log[y]-2(y+1)Log[y+1]+(y+2)Log[y+2];
Do[
 g=32 n^5; a=32Pi^2/(3n^2 shape[1/(4n^2)]); r=a/g;
 Print["n=",n," stiffness log loss: ",N[15 a r/(64(1+r^2)),16]],
 {n,{4,16,64,256}}
];
