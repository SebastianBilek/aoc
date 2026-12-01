import Std

def bufsize : USize := 20 * 1024

-- set_option trace.Meta.synthInstance true

partial def parseLines (stream : IO.FS.Handle) (result : Std.HashMap Int Int) : IO (Std.HashMap Int Int) := do
  let line ← stream.getLine

  if line.isEmpty then
    pure result
  else
    let parsed := (line.dropEndWhile '\n').toInt!
    let freq := result.get? parsed

    match freq with
      | some x =>
        parseLines stream (result.insert parsed (x + 1))
      | none =>
        parseLines stream (result.insert parsed 1)

partial def topThree (input : Std.HashMap Int Int) : Array (Int × Int) :=
  let inputList := input.toList
  let rec helper : List (Int × Int) -> Array (Int × Int) -> Array (Int × Int)
    | [], soFar => soFar
    | y :: ys, soFar =>
      if soFar[0]!.snd > y.snd || soFar[0]!.snd == 0 then
        helper ys (Array.qsort (soFar.set! 0 y)
          fun x y =>
            x.snd > y.snd
          )
      else
        helper ys soFar
  (helper inputList #[inputList[0]!, inputList[1]!, inputList[2]!])

def main : IO UInt32 := do
  let handle ← IO.FS.Handle.mk "1.in" IO.FS.Mode.read

  let freq : Std.HashMap Int Int := Std.HashMap.emptyWithCapacity 1000

  let result ← parseLines handle freq

  let topThree := (topThree result)

  let topThreeProd := topThree.foldl (· * ·.fst) 1;

  IO.println topThree
  IO.println topThreeProd
  pure 0

#eval main

