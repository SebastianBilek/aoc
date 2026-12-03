
def isSquare (input : List (List Char)) (x : Nat) (y : Nat) (size : Nat) : Bool :=
  ([
    input[x]![y]!,
    input[x + size]![y]!,
    input[x]![y + size]!,
    input[x + size]![y + size]!
  ].filter (· == '#')).length == 4

partial def countSquares (input : List (List Char)) (x : Nat) (y : Nat) (size : Nat) (count : Nat) : Nat :=
  let maxSize := input.length - (max x y)
  if maxSize == size then
    count
  else
    let count := if isSquare input x y size then count + 1 else count
    countSquares input x y (size + 1) count

partial def countGrid (input : List (List Char)) (x : Nat) (y : Nat) (count : Nat) : Nat :=
  if y == (input.length - 1) then
    count
  else
  let count := (countSquares input x y 1 0) + count
  if x == (input.length - 1) then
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
".#.#..#
.......
.#.#...
.......
.......
.......
.......".toList.splitOn '\n'

-- #eval main
#eval countSquares test 0 1 1 0
-- #eval countGrid test 0 0 0

