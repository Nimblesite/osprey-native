typeDiagram

# osprey namespace shadcn_ui
# osprey import design::Rgba shadcn::ColourToken shadcn_ui::Area
# [SHADCN-COMPONENTS] What upstream's `base/ui/chart.tsx` examples draw, as typed data: a grouped bar chart. Nothing here stands in for a Recharts default:
# the domain, its ticks, the margins and the axis' room are the caller's, measured and known. Text in fields is upstream's own vocabulary.

union ChartColour {
    ChartToken { token: ColourToken }
    ChartSolid { colour: Rgba }
    ChartAppearance { light: Rgba, dark: Rgba }
}

# One series of bars: what a legend and a tooltip call it, and their fill.
type ChartSeries {
    label: String
    colour: ChartColour
}

# One row of the data: its category's label, and one value per series in `series` order.
type ChartDatum {
    label: String
    title: Option<String>
    values: List<Float>
}

# The swatch standing beside a value in a chart tooltip.
union ChartIndicator { ChartDot ChartLine ChartDash }

# The values and labels shown in a chart tooltip.
type ChartTooltipView {
    heading: Option<String>
    indicator: ChartIndicator
    series: List<ChartSeries>
    values: List<Float>
}

# The category axis under the plot: whether it writes labels, its total height, and the offset of its labels.
type ChartAxis {
    labels: Bool
    tall: Float
    tickMargin: Float
    minimumGap: Float
}

# What the plot keeps free on each side of its frame, as upstream's `margin` gives it.
type ChartMargins {
    top: Float
    right: Float
    bottom: Float
    left: Float
}

# One bar chart to measure: its series and rows, the frame's margins, its axis, whether lines cross the plot at each of `ticks` (upstream's `CartesianGrid vertical={false}`),
# its bars' corner radius (`radius`, 0 for square), whether categories run right to left (`reversed`), and the values the plot spans from `least` to `most`, zero among them.
type ChartPlot {
    series: List<ChartSeries>
    data: List<ChartDatum>
    margins: ChartMargins
    axis: ChartAxis
    grid: Bool
    radius: Float
    mirrored: Bool
    least: Float
    most: Float
    ticks: List<Float>
}

# A chart card choice and the chart it shows.
type ChartCardPlot {
    label: String
    accessibleLabel: String
    plot: ChartPlot
}

# One category's slice of the plot: its row, its label and where it stands.
type ChartBand {
    row: Int
    label: String
    area: Area
}

# One bar: its row, series, value, rectangle and fill.
type ChartBar {
    row: Int
    series: Int
    value: Float
    area: Area
    colour: ChartColour
}

# One value the plot measures: its number, and where it crosses the plot.
type ChartTick {
    value: Float
    y: Float
}

# A plot measured in its frame: the frame, the room the bars have inside the margins and the axis, every band, every bar and every tick.
type ChartGeometry {
    frame: Area
    plot: Area
    bands: List<ChartBand>
    bars: List<ChartBar>
    ticks: List<ChartTick>
}
