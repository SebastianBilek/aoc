
import Std

def bufsize : USize := 20 * 1024

-- set_option trace.Meta.synthInstance true

def pattern : String := "roygbv"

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

def main : IO UInt32 := do
  let handle ← IO.FS.Handle.mk "2026/2.in" IO.FS.Mode.read
  let program ← handle.getLine

  let fix := (program.dropEndWhile '\n').copy.toList

  IO.println (programDistance fix 0 0)
  pure 1

#eval main

#eval programDistance "vbgyor".toList 0 0

