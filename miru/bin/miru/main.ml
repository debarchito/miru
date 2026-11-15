open Machine_stubs.Machine

let () =
  let hello = 5L in
  let result = square hello in
  Printf.printf "square(%Ld) = %Ld\n" hello result
