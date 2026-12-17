typeDiagram

# osprey namespace shadcn

# The caller's identity for one disclosure in a group.
type DisclosureKey {
    group: String
    item: String
}

# One Accordion item and the text it reveals.
type Disclosure {
    id: String
    question: String
    answer: String
    disabled: Bool
}

# One Accordion, including its expansion policy and its optional border.
type DisclosureGroup {
    name: String
    multiple: Bool
    boxed: Bool
    items: List<Disclosure>
}

# One panel's unfinished transition. The first display frame starts it.
type DisclosureMove {
    key: DisclosureKey
    from: Float
    toward: Float
    began: Option<Float>
    duration: Float
    easing: List<Float>
}
