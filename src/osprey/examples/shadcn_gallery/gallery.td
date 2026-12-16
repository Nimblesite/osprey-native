typeDiagram

# osprey namespace gallery
# osprey import gallery::PlacedInline shadcn_content::Location shadcn::Element shadcn::Drawing ui::Primitive ui::Accessible design::BoxStyle design::Edit design::Rgba

# The canvas action, from the canvas numbered `tile` down the page.
union Act {
    Touched { tile: Int }
}

# How far down a page something reaches.
type Span {
    top: Float
    bottom: Float
}

# Where something is drawn, in points.
type Area {
    left: Float
    top: Float
    wide: Float
    tall: Float
}

# A Button and its place on the canvas.
type Pressable {
    name: String
    element: Element
    words: String
    strokes: List<List<Float>>
    place: Area
}

# What the browser reported about its current page.
union Navigation {
    Local { location: Location }
    Opening
    Viewing { location: Location, address: String }
    AddressFailed { reason: String }
}

# The title and description and the position of the first preview below them.
type Introduction {
    shapes: List<Primitive>
    preview: Area
}

# One item of an Accordion example, from upstream's own file.
type Disclosure {
    id: String
    question: String
    answer: String
    disabled: Bool
}

# An Accordion example: whether several items open at once, and whether it has a border around it.
type DisclosureExample {
    name: String
    multiple: Bool
    boxed: Bool
    items: List<Disclosure>
}

# An item traced once at the page's corner: its question, its wrapped answer, and how tall the open panel is.
type Lettering {
    key: String
    item: Disclosure
    question: List<Primitive>
    answer: List<Primitive>
    full: Float
    last: Bool
}

# A trigger and its panel where they stand at this moment. The key is its example's name and its own.
type DisclosureRow {
    lettering: Lettering
    trigger: Area
    height: Float
}

# An example in its frame, as the page laid it out.
type LaidExample {
    example: DisclosureExample
    frame: Area
    items: List<Lettering>
}

# An example with its rows as they stand at this moment.
type PlacedExample {
    laid: LaidExample
    rows: List<DisclosureRow>
}

# What an Accordion is drawn with.
type AccordionInks {
    ground: Rgba
    divider: Rgba
    icon: BoxStyle
}

# What the examples on a page draw, and their controls.
type Drawn {
    shapes: List<Primitive>
    controls: List<Accessible>
}

# One word, or one piece of code, of a sentence.
type Word {
    text: String
    look: BoxStyle
    coded: Bool
    spaced: Bool
}

# The words of a sentence read so far, and whether a space came last.
type Read {
    words: List<Word>
    spaced: Bool
}

# A place that leads to an address.
type Anchor {
    label: String
    address: String
    place: Area
}

# A preview's frame and the name upstream gives the example in it.
type Frame {
    name: String
    place: Area
}

# A control of an example: its key, the key's group when one of several is chosen, and the name a person reads.
type Control {
    key: String
    group: Option<String>
    label: String
    invalid: Bool
    disabled: Bool
}

# How a part belongs to a control: not at all, as the control, as its label, or as a piece of it that only shows its state.
union Tie {
    Loose
    Itself { control: Control }
    Names { control: Control }
    Within { control: Control }
}

# Where a part's style comes from: the package, or the Tailwind classes upstream's example gives it, at rest and in two states.
union Dress {
    Packaged { element: Element }
    Classed { classes: String, hovered: String, selected: String }
}

# An example as a tree of parts, as upstream's own JSX writes it. `Only` is there while its control is on.
union Piece {
    Part { dress: Dress, tie: Tie, inside: List<Piece> }
    Words { text: String, balanced: Bool }
    Glyph { strokes: List<List<Float>> }
    Dot
    Only { control: Control, inside: List<Piece> }
}

# A dress whose classes are read, ready to be drawn in any state.
union Ready {
    Styled { drawing: Drawing }
    Edited { above: BoxStyle, rest: List<Edit>, hovered: List<Edit>, selected: List<Edit> }
}

# What a spot draws: its box, one line of text, an icon's strokes or a dot.
union Mark {
    Boxed
    Line { text: String }
    Strokes { strokes: List<List<Float>> }
    Dotted
}

# One thing to draw, where it stands before its style moves it.
type Spot {
    area: Area
    look: Ready
    tie: Tie
    mark: Mark
    depth: Int
}

# The room a part is given: its width, a height when its parent has one, whether it fills them, and how deep it stands.
type Slot {
    wide: Float
    tall: Option<Float>
    fills: Bool
    rises: Bool
    depth: Int
}

# A part laid out from its own corner.
type Settled {
    wide: Float
    tall: Float
    style: BoxStyle
    spots: List<Spot>
}

# A preview laid out in its frame for one set of controls that are on: what never changes, and what its controls change.
type Staged {
    name: String
    still: List<Primitive>
    live: List<Spot>
}

# What is laid out so far: where it ends, whether a heading came last, and the least space its last block wants after it.
type Flow {
    bottom: Float
    headed: Bool
    after: Float
    shapes: List<Primitive>
    anchors: List<Anchor>
    frames: List<Frame>
}

# The colours a page is written in.
type Inks {
    ink: Rgba
    quiet: Rgba
    rule: Rgba
    muted: Rgba
    code: Rgba
}

# One canvas of a page: its number down the page, its height and what never changes on it.
type Tile {
    number: Int
    tall: Float
    shapes: List<Primitive>
}

# A page laid out for one address, width and theme, which its key names, or the problem that stopped it.
type Laid {
    key: String
    problem: String
    ground: Rgba
    anchors: List<Anchor>
    examples: List<LaidExample>
    inlinePreviews: List<PlacedInline>
    tiles: List<Tile>
}

# A panel on its way: how much of it showed at the start, how much will, and when it began. The first display frame begins it.
type Move {
    key: String
    from: Float
    toward: Float
    began: Option<Float>
    duration: Float
    easing: List<Float>
}

# One display frame the browser told.
type Told {
    now: Float
    reduced: Bool
}

# Gallery state shared by the desktop and browser hosts.
type Store {
    dark: Bool
    wide: Float
    tall: Float
    x: Float
    y: Float
    down: Bool
    last: String
    navigation: Navigation
    expanded: List<String>
    armed: String
    page: Laid
    moving: List<Move>
    clock: Float
    ticking: Bool
}
