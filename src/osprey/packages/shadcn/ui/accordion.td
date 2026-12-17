typeDiagram

# osprey namespace shadcn_ui
# osprey import shadcn_ui::Area shadcn::Disclosure shadcn::DisclosureGroup shadcn::DisclosureKey ui::Primitive design::BoxStyle design::Rgba

# An accordion row measured and shaped at the origin.
type AccordionLettering {
    key: DisclosureKey
    item: Disclosure
    question: List<Primitive>
    answer: List<Primitive>
    full: Float
    last: Bool
}

# An accordion row positioned in the current frame, including the visible part of its panel.
type AccordionRow {
    lettering: AccordionLettering
    trigger: Area
    height: Float
}

# The measured accordion and its frame.
type LaidAccordion {
    group: DisclosureGroup
    frame: Area
    items: List<AccordionLettering>
}

type PlacedAccordion {
    laid: LaidAccordion
    rows: List<AccordionRow>
}

# The colours and trigger icon style used for the current frame.
type AccordionInks {
    ground: Rgba
    divider: Rgba
    icon: BoxStyle
}

# The current pointer, panel state and background.
type AccordionView {
    x: Float
    y: Float
    expanded: List<DisclosureKey>
    ground: Rgba
}
