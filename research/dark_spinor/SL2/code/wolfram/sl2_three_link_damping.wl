(* DS-G97o. The uniform [0,2] direction times a shape-two gamma
   variable gives an exponential variable of mean two. Check this and
   independently evaluate the one-dimensional limiting density. *)
density=Integrate[Exp[-y]/2,{y,x/2,Infinity},Assumptions->x>0];
If[FullSimplify[density-Exp[-x/2]/2,x>0]=!=0,Exit[1]];
angular[y_,b_,r_] := If[r==0,1/(1+2 b y),
 (Log[1+2 b y Exp[r]]-Log[1+2 b y Exp[-r]])/(4 b y Sinh[r])];
limit[b_,r_] := NIntegrate[y Exp[-y] angular[y,b,r],{y,0,Infinity},
 WorkingPrecision->30,AccuracyGoal->20,PrecisionGoal->19];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-G97o rapidity,critical_limit"];
Do[csv[{r,limit[1/2,r]}],{r,0,4}];
(* At zero coarse rapidity the last direction average is absent.
   Integrate the exact two finite-regulator radii with the first
   angular average, and normalize with epsilon K_1(epsilon). *)
angularFinite[a_,z_] := If[z==0,Exp[-a],Exp[-a+z] (1-Exp[-2 z])/(2 z)];
actual[e_] := Module[{norm=e BesselK[1,e],y1,y2,v1,v2,factor},
 (* t_i^2=y_i-e removes the square-root endpoints; at t_i=8 the
    remaining exponential tail is below the printed precision. *)
 y1=e+t1^2; y2=e+t2^2;
 v1=t1 Sqrt[2 e+t1^2]; v2=t2 Sqrt[2 e+t2^2];
 factor=angularFinite[y1 y2/2,v1 v2/2];
 NIntegrate[Evaluate[4 t1 t2 v1 v2 Exp[-y1-y2] factor],
 {t1,0,8},{t2,0,8},WorkingPrecision->26,
 AccuracyGoal->11,PrecisionGoal->11,MaxRecursion->18]/norm^2];
Print["DS-G97o finite_regulator_at_zero_rapidity"];
Do[csv[{e,actual[e]}],{e,{1/10,1/1000}}];
Exit[0];
