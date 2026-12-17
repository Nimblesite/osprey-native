typeDiagram

# osprey namespace preview
# osprey import design::BoxStyle design::Edit design::Edges design::Corners gallery::Area

# What one piece of an upstream preview is.
union PieceKind {
    Holder
    Said
    Picture
    Entry
}

# What a piece is to someone who uses it.
union PieceRole {
    NoRole
    ButtonRole
    LinkRole
    CheckRole
    SwitchRole
    RadioRole
    TabRole
    OptionRole
    MenuRole
    MenuCheckRole
    MenuRadioRole
    ComboRole
    SliderRole
    EntryRole
    OtherRole
}

# What holds about a piece as upstream first draws it.
type Facts {
    disabled: Bool
    selected: Bool
    open: Bool
    popup: Bool
    hint: Bool
}

# One element or run of words of a preview, numbered by its line.
type Piece {
    number: Int
    kind: PieceKind
    style: Int
    role: PieceRole
    facts: Facts
    label: String
    text: String
    art: Int
    href: String
    kids: List<Piece>
}

# A length as CSS computes it: none given, a share of the room and points, or the content's own.
union Reach {
    Unset
    Exact { share: Float, points: Float }
    Least
    Most
    Fitted
}

type Sides {
    top: Reach
    right: Reach
    bottom: Reach
    left: Reach
}

# How a box places what is in it.
union Shape {
    Stacked
    Inline
    RowWise
    ColumnWise
    Gridded
    Tabled
    Rows
    TableRow
    TableCell
}

# Where things go along a line or across it.
union Hold {
    Normal
    Front
    Middle
    Back
    Fill
    Apart
    Around
    Evenly
    OnBaseline
}

# One column or row of a grid.
union Track {
    Points { points: Float }
    Portion { portion: Float }
    Fraction { fraction: Float }
    Content
}

# A grid line to start at, from 1, or 0 for the next free one, and how many tracks to cover; -1 covers the rest.
type Cover {
    start: Int
    span: Int
}

union Standing {
    InFlow
    Nudged
    Lifted
}

# What upstream keeps moving: a spinner's turn and a skeleton's fading.
union Motion {
    Resting
    Spinning
    Pulsing
}

# How a box is laid out: CSS's computed values, read once.
type Lay {
    shape: Shape
    atom: Bool
    reverse: Bool
    wraps: Bool
    wide: Reach
    tall: Reach
    leastWide: Reach
    leastTall: Reach
    mostWide: Reach
    mostTall: Reach
    pad: Edges
    margin: Sides
    edge: Edges
    dashed: Bool
    rowGap: Float
    columnGap: Float
    items: Hold
    self: Hold
    along: Hold
    selfAlong: Hold
    itemsAlong: Hold
    grow: Float
    shrink: Float
    basis: Reach
    columns: List<Track>
    rows: List<Track>
    downward: Bool
    columnAt: Cover
    rowAt: Cover
    order: Int
    standing: Standing
    pins: Sides
    shiftX: Reach
    shiftY: Reach
    moveX: Float
    moveY: Float
    zoom: Float
    turn: Float
    level: Int
    ratio: Float
    scrollLeft: Float
    scrollTop: Float
    legend: Bool
    clips: Bool
    ellipsis: Bool
    clamp: Int
    kept: Bool
    single: Bool
    breaks: Bool
    hidden: Bool
    mirrored: Bool
    motion: Motion
}

# One class list of the previews, read for one theme.
type Dress {
    lay: Lay
    rest: List<Edit>
    hovered: List<Edit>
    pressed: List<Edit>
}

# A piece with its style, and the least and most its content can be wide.
type Grown {
    piece: Piece
    dress: Dress
    look: BoxStyle
    least: Float
    most: Float
    kids: List<Grown>
}

# Words on one line, from where they start. `owner` is the piece whose style they wear.
type Run {
    owner: Int
    text: String
    look: BoxStyle
    x: Float
    y: Float
    wide: Float
}

# A laid-out box: its size, and what is in it from its own corner.
type Boxed {
    node: Grown
    wide: Float
    tall: Float
    spots: List<Spot>
    runs: List<Run>
}

type Spot {
    x: Float
    y: Float
    box: Boxed
}

# What fills a box's content: how tall it is, its boxes and its words.
type Filling {
    tall: Float
    spots: List<Spot>
    runs: List<Run>
}

# A word, a box or a line break among words.
union Token {
    Word { owner: Int, text: String, look: BoxStyle, spaced: Bool }
    Atom { node: Grown, spaced: Bool }
    Break
}

# The tokens read so far, and whether a space came last.
type Reading {
    tokens: List<Token>
    spaced: Bool
}

# A token where it stands on its line.
type Stood {
    token: Token
    x: Float
    wide: Float
    boxes: List<Boxed>
}

type TextLine {
    stood: List<Stood>
    wide: Float
}

# One item of a row or column that shares out its free room.
type Member {
    node: Grown
    base: Float
    floor: Float
    cap: Float
    size: Float
    frozen: Bool
    margins: Float
}

# An item of a column, and its box at its own height.
type ColumnMember {
    member: Member
    box: Boxed
}

# A box out of the flow, and where it would have stood.
type Hung {
    node: Grown
    x: Float
    y: Float
}

# The columns of a table as far as its rows read: the least and most each can be, and the width one is given.
type Column {
    least: Float
    most: Float
    given: Float
}

# An item of a grid and the cells it covers.
type Tenant {
    node: Grown
    column: Int
    row: Int
    columns: Int
    rows: Int
}

# An item of a grid in its box, and how wide its cell is.
type Seat {
    tenant: Tenant
    cell: Float
    box: Boxed
}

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

# One mark of a picture: a line or filled outline through its points, or a word.
union Mark {
    Outline { fill: String, stroke: String, width: Float, points: List<Float> }
    Lettered { fill: String, size: Float, weight: Int, x: Float, y: Float, text: String }
}

# A picture: the part of the plane it shows, and its marks from the back.
type Art {
    view: Area
    marks: List<Mark>
}

# What the pointer is on: the pieces under it, by number, and the control held down, or -1.
type Touch {
    over: List<Int>
    held: Int
    clock: Float
}

# A control where it stands on the page.
type Reached {
    piece: Piece
    area: Area
}

# What a box that hides its overflow shows: its own area, and how its corners cut.
type Clip {
    area: Area
    corners: Corners
}
