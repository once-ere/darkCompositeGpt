(* Independent continuum Pauli traces, azimuthal selection and quadrature. *)
ClearAll["Global`*"];
proj[{a_,b_}, s_] := (IdentityMatrix[2]+s (a PauliMatrix[1]+b PauliMatrix[3]))/2;
overlap = FullSimplify[Tr[proj[{a,b},1].proj[{c,d},-1]]];
azimuth = Integrate[{Cos[phi], Sin[phi], Cos[phi] Sin[phi], Cos[phi]^2}/(2 Pi),{phi,0,2Pi}];
uniform = Together[overlap /. {c->a,d->b} /. b^2->1-a^2];
Print["DS-B69 Pauli_overlap=",overlap," azimuth=",azimuth," uniform_interband=",uniform];
If[azimuth =!= {0,0,0,1/2} || uniform =!= 0,Exit[1]];
mu=1/2;
gapIntegrand[k_?NumericQ,g_?NumericQ] := With[{x=k^2/2},
   With[{e=Sqrt[(x-mu)^2+g^2]},(2 x mu-mu^2-g^2)/(2 Pi^2 e (x+e))]];
gapEq[g_?NumericQ] := NIntegrate[gapIntegrand[k,g],{k,0,Infinity},WorkingPrecision->41,
    AccuracyGoal->30,PrecisionGoal->30];
gap = g /. FindRoot[gapEq[g],{g,3/5},WorkingPrecision->35,AccuracyGoal->27];
filling[k_?NumericQ] := Module[{xi=k^2/2-mu, e},
  e=Sqrt[xi^2+gap^2];
  k^2 If[xi>=0,gap^2/(e(e+xi)),1-xi/e]/(2Pi^2)];
num=NIntegrate[filling[k],{k,0,1,Infinity},WorkingPrecision->28,
    AccuracyGoal->16,PrecisionGoal->16];
q=4/5; omega=3/5; eSq=3/20; speed=4; fT=6;
current[k_?NumericQ,u_?NumericQ] := Module[{x1,x2,e1,e2,total,matrixTrace},
    {x1,x2} = k^2/2+q^2/8-mu+{-1,1} k q u/2;
    {e1,e2} = Sqrt[{x1^2,x2^2}+gap^2];
    total=e1+e2;
    matrixTrace=Tr[proj[{gap/e1,x1/e1},-1].proj[{gap/e2,x2/e2},1]];
    (k^4(1-u^2)/(8 Pi^2)) 2 matrixTrace total/(total^2+omega^2)];
para = NIntegrate[current[k,u],{k,0,Infinity},{u,-1,1},WorkingPrecision->24,
    AccuracyGoal->11,PrecisionGoal->11];
kernel = num-para;
maxwell=(q^2+omega^2/speed^2)/(4Pi eSq);
(* Direct two-field solve with a specified external current. *)
sol = LinearSolve[{{maxwell+kernel,kernel},{kernel,1/fT+kernel}},{1,0}];
Print["DS-B69 gap=",N[gap,14]," density=",N[num,14]," para=",N[para,12]," K_T=",N[kernel,12],
       " D_T=",N[1/(maxwell+kernel),12]," m_M_squared=",N[4Pi eSq num,12]];
Print["DS-B70 auxiliary_vertex=",N[Total[sol]/sol[[1]],12],
       " screened=", N[sol[[1]],12]," external_vertex=", N[maxwell Total[sol],12]];
If[Abs[num-.07441024965]>10^-9 || Abs[para-.00325818227]>10^-9 ||
   Abs[sol[[1]]-2.49170560114]>10^-8,Exit[2]];
Exit[0];
