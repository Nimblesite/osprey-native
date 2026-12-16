typeDiagram

# [NATIVE-GOLDENS] The command that compares, where a suite's new screenshots and saved goldens are, the percentage of pixels that may differ, how
# far off a channel (0 to 255) may be before its pixel counts, and whether this run saves the goldens instead.
type Shelf {
    command: String
    shots: String
    goldens: String
    percent: Float
    shade: Int
    update: Bool
}
