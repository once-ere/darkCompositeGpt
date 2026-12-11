(* Independent exact Ward checks for a single transfer of the neutral ring. *)
ClearAll["Global`*"];
charge = DiagonalMatrix[{1,-1}];
{a, ap, b, bp, c, cp, v, vp} = Table[Array[Unique["matrix"] &, {2,2}], {8}];
variation[left_, right_] := I (charge . left - right . charge);
ring = Tr[variation[b,bp] . a + bp . variation[a,ap]];
endpoint = I Tr[charge . b . a - charge . bp . ap];
ringResidual = Expand[ring-endpoint];
(* At the next frequency, the endpoints shift to the next pair. *)
shifted = I Tr[charge . bp . ap - charge . cp . c];
telescopingResidual = Expand[ring + shifted - I Tr[charge . b . a - charge . cp . c]];
fockResidual = Expand[variation[a+u b,ap+u bp]-variation[a,ap]-u variation[b,bp]];
dysonResidual = FullSimplify[-bp . (variation[v,vp] - variation[v-Inverse[b],vp-Inverse[bp]]) . b - variation[b,bp]];
Print["DS-B64 ring_local_residual=",ringResidual," shifted_sum_residual=",telescopingResidual];
Print["DS-B64 exchange_linearity_residual=",fockResidual," Dyson_insertion_residual=",dysonResidual];
If[{ringResidual,telescopingResidual,fockResidual,dysonResidual} =!=
       {0,0,ConstantArray[0,{2,2}],ConstantArray[0,{2,2}]}, Exit[1]];
Exit[0];
