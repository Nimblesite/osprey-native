typeDiagram

# [SHADCN-GALLERY-WHOLE] One run of words in a sentence.
union Span {
    Plain { plain: String }
    Code { code: String }
    Key { key: String }
    Strong { strong: List<Span> }
    Link { link: List<Span>, address: String }
}

# The elements shadcn's pages are built from. A page that uses another is refused, never shortened.
union Tag {
    Preview
    Source
    CodeTabs
    TabsList
    TabsTrigger
    TabsContent
    Steps
    Step
    Callout
    Figure
    Caption
    Picture
    ButtonLink
    Anchor
}

# Upstream's name for an element.
type Naming {
    name: String
    tag: Tag
}

# An element's attribute as written: `name="accordion-demo"`, or a bare `hideCode` with an empty value.
type Attribute {
    name: String
    value: String
}

# A list entry: its mark, `-` or `1.`, and its words.
type Entry {
    mark: String
    words: List<Span>
}

# One block of a page, in upstream's order. An aside is a line for shadcn's own build, which no reader sees.
union Block {
    Heading { level: Int, heading: List<Span> }
    Paragraph { paragraph: List<Span> }
    Entries { entries: List<Entry> }
    Fence { info: String, source: String }
    Table { rows: List<List<List<Span>>> }
    Element { tag: Tag, attributes: List<Attribute>, inside: List<Block> }
    Aside { aside: String }
}

# One component's page: the facts above it and everything on it.
type Page {
    title: String
    description: String
    docs: String
    reference: String
    blocks: List<Block>
}

# An element's opening tag: its attributes, whether it closed itself, and the text after it.
type Opening {
    attributes: List<Attribute>
    shut: Bool
    rest: String
}

# A block and the text after it.
type Taken {
    block: Block
    rest: String
}

# Text either side of a mark.
type Cut {
    before: String
    after: String
}

# Where something of upstream's is kept here, and where upstream has it.
type Copy {
    ours: String
    theirs: String
}

# One tab of the gallery, and how many pages and previews upstream has on it.
type Tab {
    tab: String
    pages: Int
    previews: Int
}

# The upstream component families whose pages the app draws.
union Family {
    BaseUI
    ReactAria
    RadixUI
}

# The component index or a page in one upstream family.
union Route {
    Index
    ComponentPage { family: Family, slug: String }
}

# A route and the path prefix used to host the website.
type Location {
    prefix: String
    route: Route
}
