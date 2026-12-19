typeDiagram

# osprey namespace shadcn_examples
# osprey import shadcn_ui::Element shadcn_ui::Preset

# An example in the frame upstream shows it in, with the preset it wears and whether it reads from the right.
type Exhibited {
    view: Element
    preset: Preset
    mirrored: Bool
}

# The preview layout shared by examples with the same preset, direction and classes.
type PreviewFrame {
    preset: Preset
    mirrored: Bool
    classes: String
}

# What keeps an example the gallery shows from looking as upstream's does [SHADCN-GALLERY-GOLDENS].
union Shortfall {
    PicturesDiffer
    PhotosMissing
}

# How far one upstream component's previews have come in the gallery: shown live, and of those matching upstream's
# picture, out of all it has [SHADCN-PORT-PROGRESS].
type Ported {
    live: Int
    matching: Int
    total: Int
}

# Where a component stands in the port, as the Components index chips it [SHADCN-PORT-PROGRESS]: every preview live and
# matching upstream's picture, every preview live, some live, or none.
union Stage {
    Finished
    Working
    PartlyWorking
    NotStarted
}
