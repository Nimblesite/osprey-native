typeDiagram

# osprey namespace shadcn_examples
# osprey import shadcn_ui::Element shadcn_ui::Preset

# An example in the frame upstream shows it in, with the preset it wears and whether it reads from the right.
type Exhibited {
    view: Element
    preset: Preset
    mirrored: Bool
}

# What keeps an example the gallery shows from looking as upstream's does [SHADCN-GALLERY-GOLDENS].
union Shortfall {
    PicturesDiffer
    PhotosMissing
}
