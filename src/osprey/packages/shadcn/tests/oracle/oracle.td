typeDiagram

# [DESIGN-CORE-VERIFY] One run of the golden pictures: the bundle's folder, where the goldens of this system live, and
# whether this run writes them.
type Run {
    work: String
    goldens: String
    update: Bool
}

# What the `parts` page lists for one component in one appearance.
type Listing {
    height: Int
    views: String
    requests: List<String>
}
