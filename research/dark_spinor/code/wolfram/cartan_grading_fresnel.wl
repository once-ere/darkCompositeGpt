(* Finite-site Abel regulator on the grading form in a chosen frame. *)
ClearAll["Global`*"];
pos=Integrate[Exp[-(d-I aa) x^2],{x,-Infinity,Infinity},Assumptions->d>0&&aa>0];
neg=Integrate[Exp[-(d+I aa) x^2],{x,-Infinity,Infinity},Assumptions->d>0&&aa>0];
value=FullSimplify[v pos neg^3,d>0&&aa>0&&v>0];
limit=FullSimplify[Limit[value,d->0,Direction->"FromAbove",Assumptions->aa>0&&v>0],aa>0&&v>0];
absolutely=FullSimplify[Abs[Exp[I ss]],Element[ss,Reals]];
oneCoordinate=Integrate[absolutely,{z,-bb,bb},Assumptions->bb>0];
Print["DS-G99s Abel_factor=",value," limit=",limit," absolute_box_integral=",oneCoordinate];
Print["DS-G99s sample_at_d_0p01=",N[value/.{v->5/4,aa->2,d->1/100},13]];
If[FullSimplify[limit+I Pi^2 v/aa^2,aa>0&&v>0]=!=0 || oneCoordinate=!=2bb,Exit[1]];
Exit[0];
