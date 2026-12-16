typeDiagram

# osprey namespace shadcn
# osprey import design::Appearance design::Rgba design::Edit design::State design::Component design::Role shadcn::ColourToken shadcn::ComponentId shadcn::PartId shadcn::PropValue

# [SHADCN-COLOURS] A complete shadcn theme: every token by typed ColourToken, and the base radius.
# `legible` keeps every focus mark at 3:1 and every word at 4.5:1, which shadcn's own colours miss in places.
type Theme {
    appearance: Appearance
    legible: Bool
    radius: Float
    swatches: List<Swatch>
}

type Swatch {
    token: ColourToken
    colour: Rgba
}

type Token {
    token: ColourToken
    light: String
    dark: String
}

# What child selector a parent's class targets (Tailwind `[&_svg]`, `placeholder:`, `after:`, etc.).
union Reach {
    ReachSelf
    ReachAny
    ReachSvg
    ReachTr
    ReachSpan
    ReachParagraph
    ReachCheckbox
    ReachAfter
    ReachPlaceholder
    ReachSelection
    ReachFile
    ReachSelectValue
    ReachAlertDescription
}

# What class prefix a child must lack for a parent's `:not([class*='...'])` selector.
union Lacks {
    LacksNone
    LacksSize
    LacksText
}

# [SHADCN-COMPONENTS] A part as upstream publishes it: its classes, and the classes one typed prop value adds.
# `reach` is the part of a parent's selector that finds this one, such as `ReachSvg`; `browser` is what the browser's own stylesheet adds.
type Choice {
    when: PropValue
    classes: String
}

type Source {
    part: PartId
    parent: Option<PartId>
    role: Role
    browser: String
    reach: Reach
    classes: String
    choices: List<Choice>
}

type Sheet {
    component: ComponentId
    anatomy: Component
    sources: List<Source>
}

# A Tailwind variant such as `hover:` or `sm:`, as the question it asks.
union Need {
    Hovered
    Focused
    FocusShown
    Selected
    Unselected
    Opened
    Closed
    Invalid
    Disabled
    Wider(Int)
    Holds(PropValue)
}

# A class's variants, read: its questions, its place in the cascade, the part it reaches, the class prefix that part must lack.
type Reading {
    needs: List<Need>
    order: Int
    reach: Reach
    lacks: Lacks
    skipped: Bool
}

# One class, read: when it applies, what it changes, and its place in the cascade.
type Rule {
    order: Int
    needs: List<Need>
    edits: List<Edit>
}

# One part ready to draw in one theme, width and set of props: only the app's and host's states are still to come.
# `inert` parts ignore the pointer while disabled.
type Level {
    role: Role
    rules: List<Rule>
}

# What is behind a part's words once its parents have painted, and how much of them shows through.
type Ground {
    paper: Rgba
    shown: Float
}

type Drawing {
    inert: Bool
    legible: Bool
    page: Rgba
    ink: Rgba
    line: Rgba
    glow: Rgba
    levels: List<Level>
}

type MenuSlots {
    content: PartId
    item: PartId
    itemIcon: PartId
    shortcut: PartId
    checkboxItem: PartId
    checkboxInd: PartId
    checkboxIcon: PartId
    radioItem: PartId
    radioInd: PartId
    radioIcon: PartId
    label: PartId
    separator: PartId
    subTrigger: PartId
    subTriggerIcon: PartId
    subContent: PartId
}

type PvRow {
    prop: String
    text: String
    value: PropValue
}
