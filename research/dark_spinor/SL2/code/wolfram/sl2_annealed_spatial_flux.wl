(* Independent exact chi and truncated half-normal moments. *)
area = Mean[ChiDistribution[3]] Mean[ChiDistribution[2]];
If[FullSimplify[area] =!= 2,Exit[1]];
Print["First two-column area mean = ",area];
coefficient=2 Sqrt[2/Pi];
Print["Flux coefficient of log(1/epsilon) = ",N[coefficient,14]];
Do[With[{value=Sqrt[2/Pi] ExpIntegralE[1,e^2/2]},
 Print["epsilon=",e,": truncated alpha=",N[value,14],
 ", ratio=",N[value/Log[1/e],14]]],{e,{1/10,1/100,1/1000,1/100000}}];
