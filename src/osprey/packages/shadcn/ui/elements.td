typeDiagram

# osprey namespace shadcn_ui
# osprey import shadcn::Theme shadcn_ui::TraitName shadcn_ui::TraitValue shadcn_ui::PieceKind shadcn_ui::Slot shadcn_ui::BaseProp shadcn_ui::PieceRole shadcn_ui::Facts shadcn_ui::Preset shadcn_ui::Art shadcn_ui::BaseComponent shadcn_ui::Cn shadcn_ui::Area shadcn_ui::Boxed shadcn_ui::Spot shadcn_ui::CalendarDate shadcn_ui::CalendarDateFormat shadcn_ui::CalendarMonth shadcn_ui::CalendarInterval shadcn_ui::QuestionnaireAction shadcn_ui::QuestionnaireSession shadcn_ui::QuestionnaireProjection
# [SHADCN-COMPONENTS] What a component is made of: typed parts with their props and state, and no look of their own. `Dressing` gives them
# upstream's classes in one style, theme and width.

union Tag {
    TagNothing
    TagDiv
    TagSpan
    TagButton
    TagLink
    TagParagraph
    TagHeading
    TagList
    TagOrdered
    TagRow
    TagKey
    TagInput
    TagArea
    TagSelect
    TagIcon
    TagPhoto
    TagTable
    TagTableHead
    TagTableBody
    TagTableFoot
    TagTableRow
    TagTableHeading
    TagTableCell
    TagCaption
    TagNav
    TagForm
    TagLabel
    TagFieldset
    TagLegend
    TagCode
    TagPre
    TagQuote
    TagDefinitionList
    TagTerm
    TagDefinition
    TagRule
}

# State or a setting that upstream's classes ask about, such as `data-state="open"`.
type Trait {
    name: TraitName
    value: TraitValue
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

# Who keeps a state: the nearest part of one component around a control, as a React provider is, or an example's own `useState`.
union Keeper {
    Nearest { part: BaseComponent }
    MenuKeeper { kind: MenuKind }
    ModalKeeper { kind: ModalKind }
    Own { index: Int }
    CardSpacingKeeper
    TableSortKeeper
    EntryTextKeeper
}

# The result of editing a text field: its updated text and byte offset of the caret.
type Edited {
    text: String
    caret: Int
}

# The font weights offered by the four-sample Toggle Group.
union ToggleFontWeight {
    ToggleFontLight
    ToggleFontNormal
    ToggleFontMedium
    ToggleFontBold
}

# One value a state can hold. `Named` is an app's own data, such as a tab's `value`.
union Value {
    On
    Named { name: String }
    Amount { amount: Float }
    Typed { text: String }
    EditedText { edited: Edited }
    SelectedDate { date: CalendarDate }
    CalendarPage { first: CalendarDate }
    CalendarRangeValue { interval: CalendarInterval }
    ChartPlotChoice { index: Int }
    ToggleFontWeightChoice { weight: ToggleFontWeight }
    CardSpacingChoice { step: Int }
    TableRowValue { row: Int }
    TableRowsValue { rows: List<Int> }
    QuestionnaireStateValue { session: QuestionnaireSession }
    QuestionnaireActionValue { action: QuestionnaireAction }
}

# A state that starts as `start` and is kept for as long as the page shows its element.
type Keeps {
    keeper: Keeper
    start: List<Value>
}

# The controls and panels built so far for a chart card.
type ChartCardParts {
    index: Int
    buttons: List<Element>
    plots: List<Element>
}

# A particular state on a numbered element. One element can keep several independent states.
type StateKey {
    number: Int
    keeper: Keeper
}

union Way {
    Press
    Over
    Menu
}

# What a control does to a state: adds or takes away a value, makes it the only one, makes it the only one or none, or empties it.
union Move {
    Alternate
    Choose
    Flip
    Clear
    ApplyQuestionnaire
    SelectRange
    ToggleRows
    StepPage { delta: Int }
}

type Deed {
    way: Way
    keeper: Keeper
    move: Move
    value: Value
}

union Meaning {
    Unspoken
    Selected
    Opened
}

# When an element is there: always, or only while a state holds a value, or only while it does not.
union Staying {
    Always
    WhileHeld
    UntilHeld
}

# How an element shows a state: the traits it has while the state holds `value` and while it does not, what that means to a person who
# cannot see it, the classes it wears only then, and when the element is there at all.
type Telling {
    keeper: Keeper
    value: Value
    meaning: Meaning
    on: List<Trait>
    off: List<Trait>
    wears: String
    stays: Staying
}

union Side {
    Above
    Below
    Before
    Beyond
}

union Lined {
    AtStart
    InMiddle
    AtEnd
}

# Where an element drawn over the page goes: beside its anchor, at the spot a person pressed, or over the whole window. A press outside closes it, except while it is `Insistent`.
union Floating {
    Beside { side: Side, lined: Lined, gap: Float, shift: Float }
    Aimed { gap: Float, shift: Float }
    Covering
    Insistent
}

# A popup: the state that opens it, and the number of the element that keeps that state once it is known.
type Floats {
    keeper: Keeper
    place: Floating
    home: Option<StateKey>
}

# Content rebuilt from typed state. A month reserves enough reading-order positions for a six-week grid.
union SceneContent {
    MonthContent { month: CalendarMonth, home: Keeper, classes: String, capacity: Int }
    DateContent { home: Keeper, format: CalendarDateFormat }
    RangeContent { home: Keeper, date: CalendarDate }
    QuestionnaireContent { home: Keeper, projection: QuestionnaireProjection }
    TableSelectAllContent { rows: List<Int>, showPartial: Bool }
    TableSelectedCountContent
    SliderContent { values: List<Float>, lo: Float, hi: Float, vertical: Bool, off: Bool }
    SliderReadoutContent { lo: Float, hi: Float }
    PaginationPageContent { page: String }
    ResizableContent { horizontal: Bool, sizes: List<Float> }
}

# One element of a component. `TagNothing` is no element of its own: what is in it stands in its place. It looks like every slot it fills and answers to the last, as upstream's `render` merges them. `styles` are upstream's own styles on a part that fills no slot. `classes` are the ones an app adds itself, after the component's own.
type Element {
    kind: PieceKind
    tag: Tag
    slots: List<Slot>
    props: List<BaseProp>
    traits: List<Trait>
    styles: List<Cn>
    classes: String
    role: PieceRole
    facts: Facts
    label: String
    text: String
    picture: Option<Art>
    href: String
    number: Int
    keeps: List<Keeps>
    deeds: List<Deed>
    marks: List<Telling>
    echoes: Option<Keeper>
    anchors: List<Keeper>
    homes: List<StateKey>
    floats: Option<Floats>
    content: Option<SceneContent>
    kids: List<Element>
}

# What a tree is dressed for.
type Setting {
    preset: Preset
    theme: Theme
    dark: Bool
    wide: Float
    tall: Float
    mirrored: Bool
}

# A point in scene coordinates, in points.
type ScenePoint {
    x: Float
    y: Float
}

# One display frame the host told.
type Told {
    now: Float
    reduced: Bool
}

# What the pointer is on: the pieces under it, by number, the control held down, or -1, the current frame clock, and the focused text field and caret offset.
type Touch {
    over: List<Int>
    held: Int
    frame: Told
    point: Option<ScenePoint>
    focused: Int
    caret: Int
}

# A state around an element: who keeps it, the keeping element's number, and what it holds now.
type Kept {
    key: StateKey
    values: List<Value>
    holder: Element
}

# A popup that is open now, and the number of the element it stands beside, or -1.
type Afloat {
    element: Element
    place: Floating
    anchor: Int
}

# A state a person has changed: the number of the element that keeps it, and what it holds now.
type Remembered {
    key: StateKey
    values: List<Value>
}

# A popup where it stands in the window.
type Risen {
    popup: Afloat
    spot: Spot
}

# A picture in a mounted scene, addressed by the number of its element.
type NumberedArt {
    number: Int
    art: Art
}

# A panel opening or closing: how much of it showed when it turned, how much it shows at the end, and the frame it began on.
type Unfold {
    number: Int
    from: Float
    toward: Float
    began: Option<Float>
}

# A tree of components on a page: how it is dressed, what a person has changed, where it stands, and what it has open over the page.
type Mounted {
    title: String
    setting: Setting
    root: Element
    memory: List<Remembered>
    place: Area
    box: Boxed
    over: List<Risen>
    arts: List<NumberedArt>
    touch: Touch
    aim: Option<ScenePoint>
    lively: Bool
    unfolded: List<Int>
    unfolds: List<Unfold>
}
