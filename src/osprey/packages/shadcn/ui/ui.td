typeDiagram

# osprey namespace shadcn_ui
# osprey import design::BoxStyle design::Edit design::Edges design::Corners shadcn_ui::Want shadcn_ui::ChartPlot shadcn_ui::ChartTooltipView ui::Axis

# Where something is drawn, in points.
type Area {
    left: Float
    top: Float
    wide: Float
    tall: Float
}

type ScenePoint {
    x: Float
    y: Float
}

# One display frame the browser told.
type Told {
    now: Float
    reduced: Bool
}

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
    GridCellRole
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

# What upstream keeps moving: a spinner's turn, a skeleton's fading and a panel's opening.
union Motion {
    Resting
    Spinning
    Pulsing
    Unfolding
}

# How a box is laid out: CSS's computed values, read once.
type Lay {
    shape: Shape
    flexAxis: Axis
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
    inheritCorners: Bool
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
    clipEmpty: Bool
    ellipsis: Bool
    clamp: Int
    kept: Bool
    single: Bool
    breaks: Bool
    hidden: Bool
    mirrored: Bool
    motion: Motion
}

# What changes while a person is doing every one of `wants`; with none, it always holds.
type Lively {
    wants: List<Want>
    edits: List<Edit>
}

# What an element wears at rest. `lively` is its whole cascade, in order, when some of it waits for a person, and empty otherwise.
type Dress {
    lay: Lay
    rest: List<Edit>
    lively: List<Lively>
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
    Word { owner: Int, text: String, look: BoxStyle, before: Float }
    Atom { node: Grown, before: Float }
    Break
}

# The tokens read so far, and whether a space came last.
type Reading {
    tokens: List<Token>
    before: Float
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

# One mark of a picture: a line or filled outline through its points, or a word.
union Mark {
    Outline { fill: String, stroke: String, width: Float, points: List<Float> }
    Lettered { fill: String, size: Float, weight: Int, x: Float, y: Float, text: String }
    ChartDrawing { plot: ChartPlot, legend: Bool, tooltip: Bool }
    ChartTooltipDrawing { tooltip: ChartTooltipView }
}

# A picture: the part of the plane it shows, and its marks from the back.
type Art {
    view: Area
    marks: List<Mark>
}

# What the pointer is on: the pieces under it, by number, the control held down, or -1, and the focused text field and caret offset.
type Touch {
    over: List<Int>
    held: Int
    clock: Float
    point: Option<ScenePoint>
    focused: Int
    caret: Int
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

# Which of upstream's menus a shared menu part is drawn for: a menu bar's menu is a dropdown menu that also wears the bar's slots.
union MenuKind {
    MenuDropdown
    MenuContext
    MenuBar
}

# Which of upstream's modal windows a shared modal part is drawn for.
union ModalKind {
    ModalDialog
    ModalSheet
    ModalAlert
    ModalDrawer
}
