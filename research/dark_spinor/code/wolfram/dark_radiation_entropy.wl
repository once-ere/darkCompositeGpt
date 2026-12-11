gVisibleLate = 2 + 7/8 6 (4/11);
gVisibleEarly = 427/4;
gDarkLate = 2;
If[gVisibleLate =!= 43/11, Exit[1]];
ratioFromConservedEntropy = FullSimplify[
  Td2/Tv2 /. First[Solve[
    {gD2 Td2^3 a2^3 == gD1 Td1^3 a1^3, gV2 Tv2^3 a2^3 == gV1 Tv1^3 a1^3},
    {Td2,Tv2}, Reals]],
  Assumptions -> And @@ Thread[{gD2,gD1,gV2,gV1,Td1,Tv1,a2,a1}>0]];
expected = Td1/Tv1 (gD1 gV2/(gD2 gV1))^(1/3);
If[!TrueQ[FullSimplify[ratioFromConservedEntropy == expected,
  Assumptions -> And @@ Thread[{gD2,gD1,gV2,gV1,Td1,Tv1,a2,a1}>0]]], Exit[1]];
Print["DS-G54 ratio cubed scales as gD1 gV2/(gD2 gV1); g_visible_late=",gVisibleLate];
entropyPairs = {{1/2,2},{1,9+7/8 12},{1,9+7/8 24}};
Do[
 ratio = pair[[1]] (pair[[2]] gVisibleLate/(gDarkLate gVisibleEarly))^(1/3);
 extra = (8/7) (11/4)^(4/3) ratio^4;
 Print["DS-G55 ", pair," late ratio=",N[ratio,15]," Delta_N_eff=",N[extra,15]], {pair,entropyPairs}];
