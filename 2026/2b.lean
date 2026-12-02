
import Std

def bufsize : USize := 20 * 1024

-- set_option trace.Meta.synthInstance true

def pattern : String := "roygbv"

def freqs (program : List Char) (result : Std.HashMap Char Nat) : Std.HashMap Char Nat :=
  match program with
    | [] => result
    | ins :: program =>
      let freq := result.get? ins

      match freq with
        | some x =>
          freqs program (result.insert ins (x + 1))
        | none =>
          freqs program (result.insert ins 1)

def programDistance (program : List Char) (pos : Nat) (accum : Nat) : Int :=
  match program with
  | [] => accum
  | ins :: program =>
    let target := (pattern.find ins).offset.byteIdx
    let distance := if target > pos then
        target - pos
      else
        target + (pattern.length - pos)
  programDistance program target (accum + distance)

def reverse : List Char := "oygvr".toList.reverse

def main : IO UInt32 := do
  let handle ← IO.FS.Handle.mk "2026/2.in" IO.FS.Mode.read
  let program ← handle.getLine

  let fix := (program.dropEndWhile '\n').copy.toList

  let handle ← IO.FS.Handle.mk "2026/1.in" IO.FS.Mode.read
  let freq : Std.HashMap Char Nat := Std.HashMap.emptyWithCapacity 1000
  let result := freqs fix freq

  let solution := (reverse.map fun x => (
    List.replicate (result.get! x) x
  )).flatten

  IO.println (programDistance solution 0 0)
  pure 1

#eval main

#eval programDistance "vbgyor".toList 0 0

