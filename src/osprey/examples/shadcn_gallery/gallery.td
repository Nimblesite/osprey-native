typeDiagram

# osprey namespace gallery
# osprey import preview::Exhibit preview::Touch shadcn::Theme shadcn_content::Location ui::Primitive ui::Accessible design::BoxStyle design::Rgba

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

# An example on the page: where it is laid out, what the pointer does to it, and what that draws. `held` is its controls by name.
type Show {
    exhibit: Exhibit
    place: Area
    touch: Touch
    shapes: List<Primitive>
    above: List<Primitive>
    held: List<Accessible>
    lively: Bool
}

# A preview's frame and the name upstream gives the example in it, with the example once it is laid out.
type Frame {
    name: String
    place: Area
    shows: List<Show>
    code: Option<CodePanel>
}

# Source behind a preview and the canvas button that reveals or copies it.
type CodePanel {
    name: String
    source: List<String>
    button: Area
    open: Bool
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
    theme: Theme
    dark: Bool
    openCode: List<String>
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
    codes: List<CodePanel>
    examples: List<LaidExample>
    shows: List<Show>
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

# The part of a page a browser shows, once it has said: where it starts, and how tall it is.
type Window {
    top: Float
    tall: Float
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
    openCode: List<String>
    copiedPage: Bool
    armed: String
    page: Laid
    moving: List<Move>
    clock: Float
    ticking: Bool
    calm: Bool
    window: Option<Window>
}
