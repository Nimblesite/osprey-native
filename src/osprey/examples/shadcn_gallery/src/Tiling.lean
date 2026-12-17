/-! # Cutting the gallery page into canvases [SHADCN-GALLERY-PAGE]

A long gallery page is a stack of canvases inside one scrolling frame: the host scrolls it by
wheel, touch and keyboard, and no canvas passes the size a browser allows. Upstream's page
scrolls the same way.

The Osprey module `gallery::Tiling` is generated directly from this Lean 4 source by the
compiler (`[MATH-CODE]`), so the shipped canvas boundaries, heights, control ownership, shape
overlap and viewport culling formulas are identical in Lean and Osprey.

`../proofs/TilingProofs.lean` proves facts about these shipped functions over exact IEEE-754
doubles and proves the exact whole-number tiling invariants (no gap, no overlap, every point
covered once, every control owned by one canvas, every crossed shape included, every visible
canvas kept near the screen).
-/
open Float (ceil)

namespace gallery.Tiling

/-- The tallest canvas, in points: a browser allows more, but only those near the screen are
drawn, so smaller ones send less. -/
def limit : Float := 1000.0

/-- Where the canvas numbered `tile`, from 0, starts down the page. -/
def top (tile : Float) : Float := tile * limit

/-- How many canvases a page `tall` points long needs: never fewer than one. -/
def count (pageTall : Float) : Float :=
  let raw := ceil (pageTall / limit)
  if raw >= 1.0 then raw else 1.0

/-- How tall the canvas numbered `tile` is on a page `pageTall` points long: at most `limit`. -/
def height (pageTall tile : Float) : Float :=
  let rest := pageTall - top tile
  if rest <= limit then rest else limit

/-- Whether a point `y` down the page lies on canvas `tile`: in `[top tile, top tile + limit)`. -/
def holds (y tile : Float) : Bool :=
  top tile <= y && y < top tile + limit

/-- Whether a vertical span `[reachTop, reachBottom]` crosses canvas `tile`. -/
def crosses (reachTop reachBottom tile : Float) : Bool :=
  reachBottom > top tile && reachTop < top tile + limit

/-- Whether a canvas spanning `[tileTop, tileTop + tileTall]` overlaps `[screenTop, screenBottom]`. -/
def near (screenTop screenBottom tileTop tileTall : Float) : Bool :=
  tileTop < screenBottom && tileTop + tileTall > screenTop

/-- How tall a page is whose last line ends at `bottom`: upstream's 64 pt margin below it,
at least 1200 pt overall, and never a trailing canvas shorter than 320 pt. -/
def tall (bottom : Float) : Float :=
  let page := bottom + 64.0
  let pages := count page
  let over := page - top (pages - 1.0)
  if over < 320.0 && pages > 1.0 then page + 320.0 - over
  else if page >= 1200.0 then page else 1200.0

end gallery.Tiling
