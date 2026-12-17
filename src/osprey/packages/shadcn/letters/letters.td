typeDiagram

# osprey namespace shadcn_letters

# A font outline and its advance in font units.
type Glyph {
    advance: Float
    outline: String
}

# A visual glyph and its offsets from the current pen.
type PositionedGlyph {
    glyph: Glyph
    x: Float
    y: Float
    fontGlyph: Int
    hebrew: Bool
}

# A directional run whose characters are still in logical order.
type DirectionRun {
    right: Bool
    points: List<Int>
}
