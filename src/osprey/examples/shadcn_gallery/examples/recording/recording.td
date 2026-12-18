typeDiagram

# osprey namespace preview
# osprey import shadcn_ui::Area shadcn_ui::Piece shadcn_ui::Boxed shadcn_ui::Spot

# What using a control does to a preview.
union Way {
    Press
    Over
    Menu
}

type Swap {
    at: Int
    size: Int
    piece: Piece
}

# Something drawn over the page: where upstream had it, and its control then.
type Layer {
    place: Area
    beside: Area
    piece: Piece
}

type Change {
    control: Int
    way: Way
    swaps: List<Swap>
    layers: List<Layer>
}

# A preview as upstream draws it, and what each of its controls changes.
type Source {
    name: String
    piece: Piece
    changes: List<Change>
    layers: List<Layer>
}

# A preview on the page, with the controls used so far.
type Exhibit {
    source: Source
    used: List<Int>
    left: Float
    top: Float
    box: Boxed
    over: List<Spot>
}

# One line of a preview's text, split into its fields.
type Row {
    deep: Int
    fields: List<String>
}
