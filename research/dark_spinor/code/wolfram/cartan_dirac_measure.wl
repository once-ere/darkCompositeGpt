(* DS-G99g. Exact 20-component Hessian and 40 constraint brackets. *)
hh = Table[
  If[i<=16 && j<=16,
    With[{a=Quotient[i-1,4],b=Mod[i-1,4],c=Quotient[j-1,4],d=Mod[j-1,4]},
      4 (Boole[a==b && c==d]-Boole[a==d && b==c])],
    If[i==j,If[i==17,2,-2],0]],{i,20},{j,20}];
zero=ConstantArray[0,{20,20}];
skew=Table[Boole[j==i+1]-Boole[i==j+1],{i,20},{j,20}];
poisson=ArrayFlatten[{{zero,-Transpose[hh]},{hh,skew}}];
If[MatrixRank[poisson]!=40 || Sqrt[Det[poisson]]!=Abs[Det[hh]],Exit[1]];
Print["DS-G99g phase_space_measure_factor=",Abs[Det[hh]]," independent_determinant_cancel=True"];
(* DS-G99h. Conserved null-source saturation with symbolic entries. *)
eta=DiagonalMatrix[{1,-1,-1,-1}];
source={{a,b,c,-a},{b,d,e,-b},{c,e,f,-c},{-a,-b,-c,a}};
If[{1,0,0,1}.source=!={0,0,0,0},Exit[1]];
residue=Simplify[Tr[source.eta.source.eta]-Tr[eta.source]^2/2];
If[!TrueQ[Simplify[residue-((d-f)^2/2+2 e^2)]==0],Exit[1]];
Print["DS-G99h symbolic_residue=",residue," pure_transverse_trace_zero=",(residue/.{f->d,e->0})];
