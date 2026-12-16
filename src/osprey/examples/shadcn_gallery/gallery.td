typeDiagram

# osprey namespace gallery
# osprey import shadcn_content::Location shadcn::Element ui::Primitive ui::Accessible design::BoxStyle design::Rgba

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

# A trigger and its wrapped panel on the page. The key is its example's name and its own.
type DisclosureRow {
    key: String
    item: Disclosure
    trigger: Area
    panel: List<String>
    height: Float
    last: Bool
}

# An example in its frame.
type PlacedExample {
    example: DisclosureExample
    frame: Area
    rows: List<DisclosureRow>
}

# What an Accordion is drawn with.
type AccordionInks {
    divider: Rgba
    body: BoxStyle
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
    frames: List<Frame>
    framedFor: String
}
