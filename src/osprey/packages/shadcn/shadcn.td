typeDiagram

# osprey namespace shadcn
# osprey import design::Rgba design::Edit design::State design::Component

# [SHADCN-COLOURS] A complete shadcn theme: every token by shadcn's own name, and the base radius.
type Theme {
    dark: Bool
    radius: Float
    swatches: List<Swatch>
}

type Swatch {
    name: String
    colour: Rgba
}

type Token {
    name: String
    light: String
    dark: String
}

# [SHADCN-COMPONENTS] A part as upstream publishes it: its classes, and the classes one prop value adds.
# `reach` is the part of a parent's selector that finds this one, such as `svg`; `browser` is what the browser's own stylesheet adds.
type Choice {
    prop: String
    value: String
    classes: String
}

type Source {
    part: String
    parent: String
    role: String
    browser: String
    reach: String
    classes: String
    choices: List<Choice>
}

type Sheet {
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

type PropValue {
    prop: String
    value: String
}

# A class's variants, read: its questions, its place in the cascade, the part it reaches, the class that part must lack.
type Reading {
    needs: List<Need>
    order: Int
    reach: String
    lacks: String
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
    role: String
    rules: List<Rule>
}

type Drawing {
    inert: Bool
    ink: Rgba
    line: Rgba
    glow: Rgba
    levels: List<Level>
}
