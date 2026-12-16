typeDiagram

# osprey namespace gallery
# osprey import gallery::Area shadcn::Element shadcn::Drawing

# The content and styling choices of a part in an upstream preview.
type InlinePart {
    element: Element
    name: String
    text: String
    icon: List<List<Float>>
    trailing: Bool
    iconSize: Float
    rounded: Bool
    disabled: Bool
}

# A laid-out part before its row places it.
type InlineFit {
    content: InlinePart
    drawing: Drawing
    inkWidth: Float
    wide: Float
    tall: Float
}

# One row in a wrapped preview.
type InlineRow {
    parts: List<InlineFit>
    wide: Float
    tall: Float
}

# A resolved part with its geometry inside the preview frame.
type PlacedInline {
    part: InlineFit
    area: Area
}
