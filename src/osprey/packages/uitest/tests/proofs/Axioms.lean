/- Checks what proofs rest on and what they are about: `lean --run Axioms.lean <Module>… [--shipped <Module>…]`, with
the modules' .olean files on LEAN_PATH. Every theorem a module holds, private ones too, may rest only on Lean's own three axioms. An `axiom`, a `sorry`
or a `native_decide` anywhere beneath one is refused by name, and so is a module that proves nothing. Every definition of a shipped module, the code users run, must be named in a
theorem's statement: proofs about a look-alike copy do not count [DESIGN-CORE-VERIFY]. Only a definition built on one
of Lean's opaque functions, such as `Float.floor`, may go unproved, and the check names it on every run. The other way round
holds too: every theorem must name a shipped definition in its statement, or be a lemma that the proof of such a theorem
uses. A theorem about anything else, such as a hand-written model of the code, is refused by name, and so is a run that
names no shipped module. -/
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

/-- The opaque `Float` functions that the definitions in `next` are built on, which no proof can look inside. -/
partial def opaques (env : Environment) (own : Name → Bool) (seen : NameSet) : List Name → List Name
  | [] => []
  | name :: next =>
    if seen.contains name || !(own name || (`Float).isPrefixOf name) then opaques env own seen next
    else match env.find? name with
      | some (.opaqueInfo _) => name :: opaques env own (seen.insert name) next
      | some (.defnInfo held) => opaques env own (seen.insert name) (held.value.getUsedConstants.toList ++ next)
      | _ => opaques env own (seen.insert name) next

def covered (proofs : List String) (shipped : String) : IO Bool := do
  let env ← importModules ((shipped :: proofs).map fun module => { module := module.toName }).toArray {}
  let some index := env.getModuleIdx? shipped.toName | throw <| IO.userError s!"{shipped} was not loaded"
  let about := proofs.filterMap (env.getModuleIdx? ·.toName) |>.filterMap (env.header.moduleData[·.toNat]?)
    |>.flatMap (·.constants.toList) |>.filter (· matches .thmInfo _) |>.flatMap (·.type.getUsedConstants.toList)
  let some held := env.header.moduleData[index.toNat]? | throw <| IO.userError s!"{shipped} holds no data"
  let mine := held.constants.toList.filter fun c => c matches .defnInfo _ && !c.name.isInternalDetail
  let bare := mine.map (·.name) |>.filter (!about.contains ·)
  let mut sound := !mine.isEmpty
  for name in bare do
    let why := opaques env (env.getModuleIdxFor? · == some index) {} [name]
    if why.isEmpty then
      sound := false
      IO.eprintln s!"{shipped}: no theorem is about {name}"
    else IO.println s!"{shipped}: {name} is NOT PROVED: Lean cannot look inside {why}"
  IO.println s!"{shipped}: {mine.length - bare.length} of {mine.length} shipped definitions proved"
  return sound

/-- What `names` and everything their types and proofs use hold, among the constants `own` picks. -/
partial def reach (env : Environment) (own : Name → Bool) (seen : NameSet) : List Name → NameSet
  | [] => seen
  | name :: next =>
    if seen.contains name || !own name then reach env own seen next
    else match env.find? name with
      | some held => reach env own (seen.insert name) (held.getUsedConstantsAsSet.toList ++ next)
      | none => reach env own (seen.insert name) next

/-- The theorems of the proof modules that are about no shipped definition and that no proof of a shipped fact uses:
proofs about a look-alike copy, which do not count [DESIGN-CORE-VERIFY]. -/
def strays (proofs shipped : List String) : IO (List Name) := do
  let env ← importModules ((shipped ++ proofs).map fun module => { module := module.toName }).toArray {}
  let within := fun (modules : List String) (name : Name) =>
    (env.getModuleIdxFor? name).any (modules.filterMap (env.getModuleIdx? ·.toName)).contains
  let theorems := proofs.filterMap (env.getModuleIdx? ·.toName) |>.filterMap (env.header.moduleData[·.toNat]?)
    |>.flatMap (·.constants.toList) |>.filter (· matches .thmInfo _)
  let direct := theorems.filter (·.type.getUsedConstants.any (within shipped))
  let used := reach env (within proofs) {} (direct.map (·.name))
  return theorems.map (·.name) |>.filter fun name => !name.isInternalDetail && !isReservedName env name && !used.contains name

def main (arguments : List String) : IO UInt32 := do
  initSearchPath (← findSysroot)
  let (modules, rest) := arguments.span (· != "--shipped")
  let shipped := rest.drop 1
  if shipped.isEmpty then IO.eprintln "no shipped module is named, so nothing here is about the code users run"
  let sound ← modules.mapM (audit ·.toName)
  let about ← shipped.mapM (covered modules)
  let stray ← if shipped.isEmpty then pure [] else strays modules shipped
  for name in stray do
    IO.eprintln s!"{privateToUserName name} is about no shipped definition, and no proof of one uses it"
  return if !sound.isEmpty && !shipped.isEmpty && stray.isEmpty && (sound ++ about).all id then 0 else 1
