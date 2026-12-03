
def isSquare (input : List (List Char)) (x : Nat) (y : Nat) (size : Nat × Nat) : Bool :=
  if ( y + size.snd + size.fst >= input.length
    || x + size.fst - size.snd >= input.length
    || (x + size.fst - size.snd : Int) < 0
    || y + size.fst >= input.length
    || (x - size.snd : Int) < 0
  ) then
    false
  else
  ([
    input[y]![x]!,
    input[y + size.snd]![x + size.fst]!,
    input[y + size.snd + size.fst]![x + size.fst - size.snd]!,
    input[y + size.fst]![x - size.snd]!
  ].filter (· == '#')).length == 4

partial def countSquares (input : List (List Char)) (x : Nat) (y : Nat) (size : Nat × Nat) (count : Nat) : Nat :=
  if y + size.snd == input.length then
    count
  else
    let count := if isSquare input x y size then count + 1 else count
    let newSize := if x + size.fst == (input.length - 1) then
      (1, size.snd + 1)
    else
      (size.fst + 1, size.snd)
    countSquares input x y newSize count

partial def countGrid (input : List (List Char)) (x : Nat) (y : Nat) (count : Nat) : Nat :=
  if y == (input.length - 1) then
    count
  else
  let count := if (input[y]![x]! == '#') then
      (countSquares input x y (1, 0) 0) + count
    else count
  if x == (input.length - 2) then
    countGrid input 0 (y + 1) count
  else
    countGrid input (x + 1) y count


def main : IO UInt32 := do
  let handle ← IO.FS.Handle.mk "2026/3.in" IO.FS.Mode.read
  let program ← handle.readToEnd

  let fix := (program.dropEndWhile '\n').copy.toList.splitOn '\n'
  -- IO.println fix

  let count := countGrid fix 0 0 0
  IO.println count
  pure 1

def test :=
"#######
#######
#######
#######
#######
#######
#######".toList.splitOn '\n'

#eval main
-- #eval countGrid test 0 0 0
-- #eval isSquare test 0 0 (3, 3)

--- #eval countGrid test 0 0 0
