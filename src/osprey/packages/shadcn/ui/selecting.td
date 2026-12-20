typeDiagram

# osprey namespace shadcn_ui
# osprey import shadcn_ui::Piece shadcn_ui::Lay
# [SHADCN-TAILWIND] Upstream restyles one component from another with CSS selectors (`has-[…]`, `group-data-…`, `*:data-slot`). This is
# what they say, read once, and the tree they are asked of. Text here is upstream's own CSS; components use typed slots and traits.

# An attribute as CSS sees it: `data-slot="item"` or `aria-expanded="true"`.
type Attribute {
    key: String
    value: String
}

# A component's element as CSS sees it.
type Seen {
    number: Int
    tag: String
    classes: List<String>
    attributes: List<Attribute>
    kids: List<Seen>
}

# An element where it stands: its parent, or none at the root, and the elements beside it, the nearest first.
type Place {
    seen: Seen
    up: List<Place>
    before: List<Seen>
    after: List<Seen>
}

union Likeness {
    Present
    Equals { wanted: String }
    Starts { start: String }
    Ends { end: String }
    Holds { piece: String }
}

# What a person is doing to an element: the host knows, and it changes without a new layout.
union Play {
    Hovered
    Pressed
    Focused
    FocusShown
    FocusWithin
}

union Test {
    Anything
    Owner
    Scope
    TagIs { tag: String }
    Attributed { key: String, likeness: Likeness }
    Classed { class: String }
    Playing { play: Play }
    FirstOne
    LastOne
    EvenOne
    Childless
    LastOfTag
    Nth { at: Int }
    NthLast { at: Int }
    Neither { chains: List<Chain> }
    Either { chains: List<Chain> }
    Quietly { chains: List<Chain> }
    Holding { chains: List<Chain> }
    Never
}

# How an element stands to the one on its left in a selector: anywhere inside, a child, just after, or somewhere after.
union Join {
    Inside
    ChildOf
    JustAfter
    After
}

type Step {
    tests: List<Test>
    join: Join
}

# A selector without commas, its last element first.
type Chain {
    steps: List<Step>
}

# The part of an element a class draws.
union Layer {
    Whole
    BeforeIt
    AfterIt
    Hint
    Other
}

# What a class asks of the screen rather than of the tree.
union Screen {
    WiderThan { points: Float }
    InDark
    Mirrored
    Roomier { container: String, points: Float }
    Nowhere
}

# One class, read: what it is asked of, the part it draws, and its place in the cascade.
type Ruling {
    class: String
    chain: Chain
    layer: Layer
    screens: List<Screen>
    weight: Int
    rank: Int
}

# Something a person must be doing to the element `number` before a rule holds.
type Want {
    play: Play
    number: Int
}

# Where the next element of a selector starts, and how it joins the one before.
type Gap {
    at: Int
    join: Join
}

# A piece, and the element CSS sees for it.
type Cast {
    piece: Piece
    seen: Seen
}

# A class that may reach further than the element it is written on, and that element's number.
type Reacher {
    ruling: Ruling
    owner: Int
}

# A class that holds of an element, and what a person must be doing for it to.
type Held {
    ruling: Ruling
    wants: List<Want>
}

# What an element hands down to those inside it.
type Passed {
    reachers: List<Reacher>
    variables: List<Attribute>
    lay: Lay
    size: Float
}
