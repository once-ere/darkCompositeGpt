(* DS-G97r. Exact signed-permutation second moments for the spatial
   rotations and signed-axis moments for boost directions. *)
axes=Join[IdentityMatrix[3],-IdentityMatrix[3]];
rotations=Select[Flatten[Table[
 DiagonalMatrix[sgn].IdentityMatrix[3][[perm]],{sgn,Tuples[{-1,1},3]},
 {perm,Permutations[Range[3]]}],1],Det[#]==1&];
n=Length[rotations] Length[axes];
face[c_,s_,axis_,r_] := Module[{rn=Transpose[r].axis,spatial},
 spatial=(IdentityMatrix[3]+(c-1) Outer[Times,axis,axis]).r;
 Join[s(axis+rn),{spatial[[1,2]]-spatial[[2,1]],
   spatial[[1,3]]-spatial[[3,1]],spatial[[2,3]]-spatial[[3,2]]}]];
samples=Flatten[Table[face[c,s,axis,r],{axis,axes},{r,rotations}],1];
mean=Expand[Total[samples]/n];
variance=Expand[Total[Outer[Times,#,#]&/@samples]/n];
expected=DiagonalMatrix[Join[ConstantArray[2 s^2/3,3],
 ConstantArray[2/3+2(c^2-1)/9,3]]];
If[mean=!=ConstantArray[0,6] || Expand[variance-expected]=!=ConstantArray[0,{6,6}],Exit[1]];
Print["DS-G97r six orientation covariance matrix identities exact"];
(* Evaluate the finite-spacing quadratic form with Bessel radial moments,
   independently of the Rust midpoint radial rule. *)
moment[e_] := 3 BesselK[2,e]/(e BesselK[1,e]);
quadratic[cells_,timeRatio_,profile_] := Module[{h=1/(4 cells),e,var},
 Sum[If[link==profile,0,
   e=h If[link==0,timeRatio,1];
   var=If[link==0||profile==0,2 moment[e]/3,2/3+2 moment[e]/9];
   (cells-2)^3 var/2 Sum[(h^2/10)^2
     (Sin[2 Pi h (4 i+link)]-Sin[2 Pi h (4 i+link-1)])^2,
      {i,1,cells-2}]],{link,0,3}]];
integrated=2 Pi^2/25;
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["cells,mode,time_quadratic,space_quadratic,time_limit,space_limit"];
Do[
 tr=If[mode==0,1,Sqrt[3/7]];
 csv[{ncell,mode,quadratic[ncell,tr,0],quadratic[ncell,tr,1],
   3 integrated/512,(1/(2 tr^2)+1/3) integrated/256}],
 {ncell,{4,16,64}},{mode,{0,1}}];
Exit[0];
