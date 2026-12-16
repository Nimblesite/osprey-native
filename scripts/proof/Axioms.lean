/- Checks what proofs rest on: `lean --run Axioms.lean <Module>…`, with the modules' .olean files on LEAN_PATH.
Every theorem a module holds, private ones too, may rest only on Lean's own three axioms. An `axiom`, a `sorry`
or a `native_decide` anywhere beneath one is refused by name, and so is a module that proves nothing. -/
import Lean
open Lean

def trusted : List Name := [``propext, ``Quot.sound, ``Classical.choice]

def audit (module : Name) : IO Bool := do
  let env ← importModules #[{ module }] {}
  let some index := env.getModuleIdx? module | throw <| IO.userError s!"{module} was not loaded"
  let some held := env.header.moduleData[index.toNat]? | throw <| IO.userError s!"{module} holds no data"
  let mut theorems := 0
  let mut sound := true
  for constant in held.constants do
    if constant matches .thmInfo _ then theorems := theorems + 1
    let (found, _) ← (collectAxioms constant.name : CoreM (Array Name)).toIO { fileName := "", fileMap := default } { env }
    let own := found.toList.filter (!trusted.contains ·)
    unless own.isEmpty do
      sound := false
      IO.eprintln s!"{module}: {privateToUserName constant.name} rests on {own}"
  if theorems == 0 then IO.eprintln s!"{module} proves nothing"
  IO.println s!"{module}: {theorems} theorems checked"
  return sound && theorems > 0

def main (modules : List String) : IO UInt32 := do
  initSearchPath (← findSysroot)
  let results ← modules.mapM (audit ·.toName)
  return if !results.isEmpty && results.all id then 0 else 1
