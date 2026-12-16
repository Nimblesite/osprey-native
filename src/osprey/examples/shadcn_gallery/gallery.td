typeDiagram

# osprey namespace gallery
# osprey import shadcn_content::Location shadcn::Element

# The canvas action.
union Act {
    Touched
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
}
