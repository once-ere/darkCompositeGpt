(* DS-B86. Symbolic Euclidean Ward and parity checks followed by independent
   integration on the real frequency line. Replay with the installed kernel. *)
id2=IdentityMatrix[2]; id4=IdentityMatrix[4]; z2=ConstantArray[0,{2,2}];
(* Use a Wick rotation of the standard Dirac representation, with a
   diagonal time matrix. All gamma matrices square to the identity. *)
gamma=Prepend[Table[ArrayFlatten[{{z2,I PauliMatrix[j]},
 {-I PauliMatrix[j],z2}}],{j,3}],ArrayFlatten[{{id2,z2},{z2,-id2}}]];
zero4=0 id4;
slash[p_] := p.gamma;
comm[a_,b_] := a.b-b.a;
vertex[j_,q_,c_] := I gamma[[j]]+(c/2) comm[gamma[[j]],slash[q]];
If[!And@@Flatten[Table[
 gamma[[i]].gamma[[j]]+gamma[[j]].gamma[[i]]==2 KroneckerDelta[i,j] id4,
 {i,4},{j,4}]],Exit[1]];
(* Spatial parity conjugates a gamma matrix with the time gamma matrix.
   Reflect both the external momentum and the vector index of the vertex. *)
q={q0,q1,q2,q3}; sign={1,-1,-1,-1};
ward=Simplify[Sum[q[[j]] vertex[j,q,c],{j,4}]-I slash[q]];
parity=Simplify[Table[gamma[[1]].vertex[j,q,c].gamma[[1]]-
 sign[[j]] vertex[j,sign q,c],{j,4}]];
If[ward=!=zero4 || parity=!=ConstantArray[0,{4,4,4}],Exit[2]];
propagator[p_,mass_] := (mass id4-I slash[p])/(mass^2+p.p);
(* Isolate the difference in the pair of transverse current insertions.
   The Wick-rotated trace has a rational integrand at fixed spatial loop
   momentum, allowing a degree check for absolute frequency convergence. *)
transfer={nu,0,0,qz}; p={s,0,0,0};
bubble[d_] := Tr[propagator[p+transfer,m].vertex[2,transfer,d].
 propagator[p,m].vertex[2,-transfer,d]];
difference=Together[bubble[c]-bubble[0]];
zeroEnergy=FullSimplify[difference/.s->0];
analytic=4 (m c^2-2 c) (nu^2+qz^2)/(m (m^2+nu^2+qz^2));
If[FullSimplify[zeroEnergy-analytic]=!=0 ||
 Exponent[Denominator[difference],s]-Exponent[Numerator[difference],s]<2,Exit[3]];
Print["DS-B86 symbolic Clifford, Ward, parity, and inverse-frequency-square decay checks passed"];
Print["nu,c,pointwise_difference,frequency_integrated_difference"];
Do[
 expr=difference/.{nu->freq,qz->4/5,m->3,c->coupling};
 integrated=NIntegrate[Evaluate[expr/(2 Pi)],{s,-Infinity,0,Infinity},
   WorkingPrecision->30,AccuracyGoal->19,PrecisionGoal->19];
 row={freq,coupling,expr/.s->0,integrated};
 Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]],
 {freq,{0,1/4,1/2,1,2}},{coupling,{1/8,1/4}}];
Exit[0];
