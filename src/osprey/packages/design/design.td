typeDiagram

# [DESIGN-CORE-STYLE] The style model every design system resolves to. Lengths are points; angles are CSS degrees.

# Channels are 0 to 255; alpha is 0 to 1, so scaling it twice loses nothing.
type Rgba {
    red: Int
    green: Int
    blue: Int
    alpha: Float
}

type Stop {
    at: Float
    colour: Rgba
}

type Gradient {
    angle: Float
    stops: List<Stop>
}

union Paint {
    NoPaint
    Solid(Rgba)
    Linear(Gradient)
}

type Shadow {
    x: Float
    y: Float
    blur: Float
    spread: Float
    colour: Rgba
    inset: Bool
}

type Edges {
    top: Float
    right: Float
    bottom: Float
    left: Float
}

type Border {
    widths: Edges
    colour: Rgba
}

type Corners {
    topLeft: Float
    topRight: Float
    bottomRight: Float
    bottomLeft: Float
}

# `platform` is an outline the platform draws as its own focus ring (CSS `outline-style: auto`), not a plain stroke.
type Ring {
    width: Float
    offset: Float
    colour: Rgba
    offsetColour: Rgba
    platform: Bool
}

type TypeStyle {
    family: String
    size: Float
    weight: Int
    lineHeight: Float
    tracking: Float
    underline: Bool
    underlineOffset: Float
    strikeThrough: Bool
    align: Align
    wrap: Bool
}

# Durations are milliseconds; easing is a cubic Bezier's four numbers.
type Transition {
    duration: Int
    easing: List<Float>
    properties: List<String>
}

union Movement { Still Pulse EnterExit Expand Spin }

# An EnterExit part comes in from this opacity and scale, and leaves the same way.
# EnterExit starts from `opacity` and `scale` and leaves to them; it also enters `slide` points from its anchor's side.
type Animation {
    movement: Movement
    duration: Int
    easing: List<Float>
    opacity: Float
    scale: Float
    slide: Float
}

type Motion {
    transition: Transition
    animation: Animation
}

# `share` of the parent's length plus `points`.
type Length {
    share: Float
    points: Float
}

union Extent {
    Natural
    Sized(Length)
}

type Size {
    width: Extent
    height: Extent
    minWidth: Extent
    minHeight: Extent
    maxWidth: Extent
    maxHeight: Extent
}

# A move from where layout puts the box: shares are of its own size.
type Shift {
    x: Length
    y: Length
}

# Distances from the parent's edges; a Natural edge is free.
type Pins {
    top: Extent
    right: Extent
    bottom: Extent
    left: Extent
}

union Placement {
    Flowing
    Pinned(Pins)
}

type Gap {
    row: Float
    column: Float
}

union Flow { Block Row Column RowReverse ColumnReverse Grid }

union Align { Start Center End Stretch Between }

# `hug` always keeps to the content's width, `hugHeight` to its height, whatever the parent would stretch it to. `inline` keeps to it in a Block parent, and a Row, Column or Grid parent lays it out as any other child.
# `grow` takes the free space, `trailing` sits at the parent's end.
# In a Grid, `align` and `justify` place each child in its cell; a child that stretches fills it.
# A track's share is its part of the free length; with no rows every row is as tall as its children; column 0 and row 0 are automatic.
type Layout {
    flow: Flow
    align: Align
    justify: Align
    hug: Bool
    hugHeight: Bool
    inline: Bool
    grow: Bool
    trailing: Bool
    columns: List<Extent>
    rows: List<Extent>
    column: Int
    row: Int
    rowSpan: Int
}

type BoxStyle {
    paint: Paint
    overlay: Paint
    ink: Rgba
    border: Border
    corners: Corners
    outline: Ring
    ring: Ring
    shadows: List<Shadow>
    text: TypeStyle
    padding: Edges
    margin: Edges
    gap: Gap
    size: Size
    layout: Layout
    placement: Placement
    shift: Shift
    turn: Float
    clip: Bool
    opacity: Float
    motion: Motion
}

type Shadows {
    layers: List<Shadow>
}

type Tracks {
    tracks: List<Extent>
}

union Edge { Top Right Bottom Left }

union Corner { TopLeft TopRight BottomRight BottomLeft }

type CornerRadius {
    corner: Corner
    radius: Float
}

type Side {
    edge: Edge
    distance: Float
}

type Pin {
    edge: Edge
    at: Extent
}

type Curve {
    points: List<Float>
}

# One change to a style. A design system is a list of these per state, and a later one wins.
# SetSpread justifies a row or column and leaves a grid's children as they are. SetDirection turns a row or column and leaves a grid alone, as CSS does.
# SetLeading is a share of the text size, SetTracking too. SetDuration times the transition and the animation.
union Edit {
    SetPaint(Paint)
    SetOverlay(Paint)
    SetInk(Rgba)
    SetBorder(Side)
    SetBorderInk(Rgba)
    SetCorners(Corners)
    SetCorner(CornerRadius)
    SetOutlineWidth(Float)
    SetOutlineOffset(Float)
    SetOutlineInk(Rgba)
    SetOutlinePlatform(Bool)
    SetRingWidth(Float)
    SetRingOffset(Float)
    SetRingInk(Rgba)
    SetRingOffsetInk(Rgba)
    SetShadows(Shadows)
    SetFamily(String)
    SetTextSize(Float)
    SetWeight(Int)
    SetLineHeight(Float)
    SetLeading(Float)
    SetTracking(Float)
    SetLetterSpacing(Float)
    SetUnderline(Bool)
    SetUnderlineOffset(Float)
    SetStrikeThrough(Bool)
    SetTextAlign(Align)
    SetWrap(Bool)
    SetPadding(Side)
    SetMargin(Side)
    SetRowGap(Float)
    SetColumnGap(Float)
    SetWidth(Extent)
    SetHeight(Extent)
    SetMinWidth(Extent)
    SetMinHeight(Extent)
    SetMaxWidth(Extent)
    SetMaxHeight(Extent)
    SetFlow(Flow)
    SetDirection(Flow)
    SetAlign(Align)
    SetJustify(Align)
    SetSpread(Align)
    SetHug(Bool)
    SetHugHeight(Bool)
    SetInline(Bool)
    SetGrow(Bool)
    SetTrailing(Bool)
    SetColumns(Tracks)
    SetRows(Tracks)
    SetColumn(Int)
    SetRow(Int)
    SetRowSpan(Int)
    SetPin(Pin)
    SetShiftX(Length)
    SetShiftY(Length)
    SetTurn(Float)
    SetClip(Bool)
    SetOpacity(Float)
    SetTransition(Transition)
    SetAnimation(Animation)
    SetEnterOpacity(Float)
    SetEnterScale(Float)
    SetEnterSlide(Float)
    SetDuration(Int)
    SetEasing(Curve)
}

# [DESIGN-CORE-STATES] Light or dark theme appearance.
union Appearance {
    Light
    Dark
}

# [DESIGN-CORE-STATES] Each interaction state a component can enter, as a closed union.
union StateFlag {
    Hover
    Pressed
    FocusVisible
    Selected
    Open
    Invalid
    Disabled
}

# [DESIGN-CORE-STATES] The app knows the last four; the host tracks the first three.
type State {
    hover: Bool
    pressed: Bool
    focusVisible: Bool
    selected: Bool
    open: Bool
    invalid: Bool
    disabled: Bool
}

type StateStyles {
    rest: BoxStyle
    hovered: BoxStyle
    pressed: BoxStyle
    focused: BoxStyle
    hoveredFocused: BoxStyle
    pressedFocused: BoxStyle
}

# [DESIGN-CORE-COMPONENTS] What a component is made of, so a host can build it without knowing the design system.

# The native control that carries the behaviour.
union Base { Box Words Press Entry Flag Choose Pages Expander Overlay Meter Lines }

# [DESIGN-CORE-ROLES] What a part is to assistive technology, an agent or a voice, in ARIA's words. `Roles::name` writes it.
# A link with nowhere to go is plain words. Presentation is for drawing only.
union Role {
    Button Link Checkbox Switch Radio Textbox Combobox Tab ListOption MenuItem MenuItemCheckbox MenuItemRadio
    RadioGroup TabList TabPanel Listbox Menu Dialog AlertDialog Tooltip Alert Status Progressbar Table RowGroup TableRow ColumnHeader TableCell
    Separator Group Region Heading Caption PlainText Presentation
}

# What using the component tells the app.
union Delivers { Nothing Tapped TextChanged FlagChanged KeyChosen Dismissed }

type Prop {
    name: String
    values: List<String>
    initial: String
}

# A `labelled` part must be given an accessible name: its own words, or one the app writes.
type Part {
    name: String
    parent: String
    role: Role
    labelled: Bool
}

# An `explained` component says in words what is wrong when it is invalid, never by colour alone.
type Component {
    name: String
    base: Base
    delivers: Delivers
    explained: Bool
    props: List<Prop>
    parts: List<Part>
    states: List<StateFlag>
}

# [DESIGN-SYSTEM-TEMPLATE-CONFORMANCE] A part as drawn in one case: the colour behind it once every parent has painted, its own, and how much shows through.
type Drawn {
    part: Part
    box: BoxStyle
    behind: Rgba
    paper: Rgba
    shown: Float
}

# One case of a component: every part that resolved, and why any other did not.
type Scene {
    drawn: List<Drawn>
    faults: List<String>
}

type ConformanceReport {
    system: String
    checked: Int
    failures: List<String>
}
