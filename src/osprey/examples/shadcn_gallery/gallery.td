typeDiagram

# osprey namespace gallery
# osprey import shadcn_ui::Mounted shadcn_ui::Setting shadcn_ui::Area shadcn::Theme shadcn_content::Location ui::Primitive ui::Accessible design::BoxStyle design::Rgba

# The canvas action, from the canvas numbered `tile` down the page.
union Act {
    Touched { tile: Int }
}

# How far down a page something reaches.
type Span {
    top: Float
    bottom: Float
}

# What the browser reported about its current page.
union Navigation {
    Local { location: Location }
    Opening
    Viewing { location: Location, address: String }
    AddressFailed { reason: String }
    Alone { name: String }
}

# The title and description and the position of the first preview below them.
type Introduction {
    shapes: List<Primitive>
    preview: Area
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

# An example on the page, and what it draws there and over everything else. `held` is its controls by name.
type Show {
    mounted: Mounted
    shapes: List<Primitive>
    above: List<Primitive>
    held: List<Accessible>
}

# A preview's frame and the name upstream gives the example in it, with the example once it is laid out.
type Frame {
    name: String
    place: Area
    shows: List<Show>
    code: Option<CodePanel>
}

# What a run of Osprey source is, as upstream's highlighter colours it [SHADCN-GALLERY-CODE].
union Token {
    CodePlain
    CodeKeyword
    CodeString
    CodeComment
    CodeType
    CodeCall
    CodeNumber
}

# A run of source in one colour.
type Lexeme {
    kind: Token
    text: String
}

# A line of source in runs, and whether a comment is still open at its end.
type Highlighted {
    runs: List<Lexeme>
    open: Bool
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
    setting: Setting
    openCode: List<String>
}

# One canvas of a page: its number down the page, its height and what never changes on it.
type Tile {
    number: Int
    tall: Float
    shapes: List<Primitive>
}

# A page laid out for one address, width and theme, which its key names, or the problem that stopped it. `waiting` names the frames that say Coming Soon.
type Laid {
    key: String
    problem: String
    ground: Rgba
    anchors: List<Anchor>
    codes: List<CodePanel>
    shows: List<Show>
    waiting: List<String>
    tiles: List<Tile>
}

# The part of a page a browser shows, once it has said: where it starts, and how tall it is.
type Window {
    top: Float
    tall: Float
}

# A typed article control held down by the pointer.
union PressTarget {
    LinkPress { address: String }
    CodePress { name: String }
    CopyPagePress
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
    openCode: List<String>
    copiedPage: Bool
    armed: Option<PressTarget>
    page: Laid
    clock: Float
    ticking: Bool
    calm: Bool
    window: Option<Window>
}
