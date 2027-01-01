typeDiagram

# osprey namespace microgrid
# osprey import markup::ScreenPack markup::TokenSet

# Generation or storage technology class in Helios Microgrid Dispatch.
union UnitKind {
    Solar
    Wind
    Hydro
    Battery
    Peaker
    Intertie
}

# One dispatchable or renewable generation/storage asset on the bus.
type GridAsset {
    assetId: String
    assetName: String
    assetKind: UnitKind
    capacityMw: Float
    outputMw: Float
    targetMw: Float
    costPerMwh: Float
    carbonGPerKwh: Float
    assetOnline: Bool
    controllable: Bool
}

# One distribution feeder drawing load from the microgrid busbar.
type Feeder {
    feederId: String
    feederName: String
    loadMw: Float
    critical: Bool
    shed: Bool
}

# Operating stress scenarios an operator can inject into the microgrid.
union Scenario {
    MorningRamp
    CloudFront
    EveningPeak
    IntertieFault
    CalmNight
}

# One telemetry point on the rolling 24-hour demand/renewable/frequency chart.
type SamplePoint {
    sampleHour: Int
    sampleDemand: Float
    sampleRenewable: Float
    sampleFreq: Float
}

# Live engineering state of the microgrid simulation.
type GridState {
    minuteOfDay: Int
    scenario: Scenario
    assets: List<GridAsset>
    feeders: List<Feeder>
    selectedAsset: String
    batterySoc: Float
    islandMode: Bool
    alarmAcked: Bool
    running: Bool
    history: List<SamplePoint>
    tickCount: Int
}

# Active soft-coded .screen markup, DTCG style sheet, and live edit and static-check state.
type MarkupState {
    layoutKey: String
    styleKey: String
    screenSource: String
    tokenSource: String
    draftScreen: String
    draftTokens: String
    inspectOpen: Bool
    baseDir: String
    statusNote: String
    lastError: String
    packBytes: Int
    templateCount: Int
    checksPassed: Bool
    opsPhase: String
    activePack: ScreenPack
    activeTokens: TokenSet
}

# Complete application store shared across all hosts and UI markup swaps.
type Store {
    grid: GridState
    markup: MarkupState
    dark: Bool
}

# Closed action union routed from soft-coded .screen controls back into the domain adapter.
union Act {
    Command { cmdName: String, cmdArg: String }
    Pick { cmdName: String }
    Switch { cmdName: String }
    Edit { cmdName: String }
    SceneTouch { sceneId: String }
    AsideResize
    NoAct
}
