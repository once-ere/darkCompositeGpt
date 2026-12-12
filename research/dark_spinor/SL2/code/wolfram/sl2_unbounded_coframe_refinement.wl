(* DS-G98t. Independent exact expectations of the time-gauge minors.
   Integrate even polynomials on the full normal matrix distribution;
   the determinant sign halves cancel for these degree-four moments. *)
vars=Array[x,13]; mat={
 Take[vars,4],
 Prepend[vars[[5;;7]],0],
 Prepend[vars[[8;;10]],0],
 Prepend[vars[[11;;13]],0]};
pairs=Subsets[Range[4],{2}]; boost=Take[pairs,3]; rotation=Drop[pairs,3];
minor[ab_,mn_]:=(-1)^(Total[ab]+Total[mn]) Det[
 mat[[Complement[Range[4],ab],Complement[Range[4],mn]]]];
chiMoment[k_]:=2^(k/2)Gamma[(4+k)/2];
normalMoment[k_]:=If[OddQ[k],0,If[k==0,1,(k-1)!!]];
moment[p_]:=Total[(Last[#] chiMoment[First[First[#]]]
 Product[normalMoment[First[#][[j]]],{j,2,13}])& /@ CoefficientRules[Expand[p],vars]];
aa=Table[minor[ab,mn],{mn,pairs},{ab,boost}];
bb=Table[minor[ab,mn],{mn,pairs},{ab,rotation}];
dd=Table[Sum[(Boole[pairs[[i,1]]==j]-Boole[pairs[[i,2]]==j]) aa[[i]],{i,6}],{j,4}];
vals=moment /@ (Total[Flatten[#]^2]& /@ {aa,bb,dd});
gv=vals.{1792,2048/3,128};
If[vals=!={18,54,36}||gv!=73728,Exit[1]];
Print["Coframe expectations and raw curvature variance: ",{vals,gv}];

(* The oriented volume is chi_4 times independent chi_1,chi_2,chi_3
   lengths. The small-ball probability is the gamma shape-eight CDF. *)
vmean=FullSimplify[Product[Sqrt[2]Gamma[(j+1)/2]/Gamma[j/2],{j,1,4}]];
vvar=Product[j,{j,1,4}]-vmean^2;
ball=GammaRegularized[8,0,1/20];
Print["Volume mean and variance: ",{vmean,vvar}," unit-ball probability: ",N[ball,16]];
Do[Print["zeta2=",z," log partition=",N[-(gv/4+vvar z^2)/(2 32^2),16]],{z,{0,16,32,64}}];
Print["Zero cosmological partition: ",N[Exp[-gv/(8 32^2)],16]];
